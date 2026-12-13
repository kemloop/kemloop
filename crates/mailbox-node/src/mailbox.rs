//! The mailbox rules, independent of the network (`spec/05-mailbox-protocol.md`).
//!
//! [`Mailbox::handle`] turns one [`Request`] into one [`Response`]. Everything a
//! node accepts is checked here: signatures, Merkle proofs, limits and times.

use std::path::Path;
use std::sync::Arc;

use packet::{Attestation, AttestationKind, Challenge, Fragment, RetentionProof, SignedReceipt};

use crate::protocol::{ErrorCode, Request, Response};
use crate::store::{Store, StoreError};

/// Unix seconds now. Injected so tests can move time.
pub type Clock = Arc<dyn Fn() -> u64 + Send + Sync>;

/// The system clock.
pub fn system_clock() -> Clock {
    Arc::new(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    })
}

/// Limits a node enforces.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Longest retention a receipt may ask for (`expires_at − created_at`).
    pub max_ttl_secs: u64,
    /// Largest fragment data accepted.
    pub max_fragment_len: usize,
    /// Tolerated clock difference for `created_at` in the future.
    pub max_clock_skew_secs: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_ttl_secs: packet::receipt::DEFAULT_TTL_SECS,
            max_fragment_len: 8 * 1024 * 1024,
            max_clock_skew_secs: 300,
        }
    }
}

/// A mailbox: a store plus the rules.
pub struct Mailbox {
    store: Store,
    limits: Limits,
    clock: Clock,
}

fn internal(e: StoreError) -> Response {
    Response::error(ErrorCode::Internal, e.to_string())
}

impl Mailbox {
    /// Opens the mailbox database at `path`.
    pub fn open(path: &Path, limits: Limits, clock: Clock) -> Result<Self, StoreError> {
        Ok(Self {
            store: Store::open(path)?,
            limits,
            clock,
        })
    }

    /// The underlying store (read access for metrics and tests).
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// Deletes expired packets. Returns how many were swept.
    pub fn sweep(&self) -> Result<u64, StoreError> {
        self.store.sweep((self.clock)())
    }

    /// Handles one request.
    pub fn handle(&self, req: Request) -> Response {
        match req {
            Request::Store { receipt, fragment } => self.store_fragment(&receipt, &fragment),
            Request::Fetch { packet_id, index } => match self.store.fragment(&packet_id, index) {
                Ok(Some(f)) => Response::Fragment(f.to_bytes()),
                Ok(None) => Response::error(ErrorCode::NotFound, "fragment not held"),
                Err(e) => internal(e),
            },
            Request::List { packet_id } => match self.store.indices(&packet_id) {
                Ok(v) => Response::Indices(v),
                Err(e) => internal(e),
            },
            Request::Challenge { challenge } => self.challenge(&challenge),
            Request::Collected { attestation } => self.collected(&attestation),
        }
    }

    fn store_fragment(&self, receipt: &[u8], fragment: &[u8]) -> Response {
        let now = (self.clock)();
        let Ok(receipt) = SignedReceipt::from_bytes(receipt) else {
            return Response::error(ErrorCode::Invalid, "receipt does not parse or verify");
        };
        let Ok(fragment) = Fragment::from_bytes(fragment) else {
            return Response::error(ErrorCode::Malformed, "fragment does not parse");
        };
        let r = &receipt.receipt;
        if r.expires_at <= now {
            return Response::error(ErrorCode::Gone, "receipt expired");
        }
        if r.expires_at - r.created_at > self.limits.max_ttl_secs
            || r.created_at > now + self.limits.max_clock_skew_secs
        {
            return Response::error(ErrorCode::Limit, "retention time out of range");
        }
        if fragment.data.len() > self.limits.max_fragment_len {
            return Response::error(ErrorCode::Limit, "fragment too large");
        }
        if fragment.packet_id != r.packet_id
            || fragment.params != r.params
            || fragment.envelope_len != r.envelope_len
            || fragment.verify(&r.fragment_root).is_err()
        {
            return Response::error(ErrorCode::Invalid, "fragment does not match the receipt");
        }
        match self.store.is_tombstoned(&r.packet_id) {
            Ok(true) => return Response::error(ErrorCode::Gone, "packet already collected"),
            Ok(false) => {}
            Err(e) => return internal(e),
        }
        match self.store.put(&receipt, &fragment) {
            Ok(()) => Response::Ok,
            Err(e) => internal(e),
        }
    }

    fn challenge(&self, challenge: &[u8]) -> Response {
        let Ok(c) = Challenge::from_bytes(challenge) else {
            return Response::error(ErrorCode::Malformed, "challenge does not parse");
        };
        match self.store.fragment(&c.packet_id, c.fragment_index) {
            Ok(Some(f)) => match RetentionProof::answer(&c, &f) {
                Ok(p) => Response::Proof(p.to_bytes()),
                Err(e) => Response::error(ErrorCode::Internal, e.to_string()),
            },
            Ok(None) => Response::error(ErrorCode::NotFound, "fragment not held"),
            Err(e) => internal(e),
        }
    }

    fn collected(&self, attestation: &[u8]) -> Response {
        let Ok(a) = Attestation::from_bytes(attestation) else {
            return Response::error(ErrorCode::Invalid, "attestation does not parse or verify");
        };
        if a.kind != AttestationKind::Collected {
            return Response::error(ErrorCode::Invalid, "not a collected attestation");
        }
        let receipt = match self.store.receipt(&a.subject) {
            Ok(Some(r)) => r,
            Ok(None) => return Response::error(ErrorCode::NotFound, "packet not held"),
            Err(e) => return internal(e),
        };
        if a.receipt != receipt.digest() || a.signer() != receipt.receipt.recipient {
            return Response::error(
                ErrorCode::Invalid,
                "attestation is not from the recipient of this receipt",
            );
        }
        match self.store.collect(&a.subject, receipt.receipt.expires_at) {
            Ok(_) => Response::Ok,
            Err(e) => internal(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use packet::{fragment, FragmentParams, Receipt};
    use pq_crypto::IdentityKey;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Fixture {
        mb: Mailbox,
        now: Arc<AtomicU64>,
        receipt: SignedReceipt,
        frags: Vec<Fragment>,
        bob: IdentityKey,
        _dir: tempfile::TempDir,
    }

    fn fixture() -> Fixture {
        let dir = tempfile::tempdir().unwrap();
        let now = Arc::new(AtomicU64::new(1_800_000_000));
        let n2 = now.clone();
        let mb = Mailbox::open(
            &dir.path().join("db"),
            Limits::default(),
            Arc::new(move || n2.load(Ordering::SeqCst)),
        )
        .unwrap();
        let alice = IdentityKey::from_seed(&[1; 32]);
        let bob = IdentityKey::from_seed(&[2; 32]);
        let env = vec![9u8; 5000];
        let p = FragmentParams { k: 2, n: 4 };
        let f = fragment(&env, p).unwrap();
        let receipt = Receipt::for_packet(
            alice.verifying_key(),
            bob.verifying_key().address(),
            [0; 32],
            &f,
            p,
            env.len() as u64,
            1_800_000_000,
        )
        .sign(&alice)
        .unwrap();
        Fixture {
            mb,
            now,
            receipt,
            frags: f.fragments,
            bob,
            _dir: dir,
        }
    }

    fn store(fx: &Fixture, i: usize) -> Response {
        fx.mb.handle(Request::Store {
            receipt: fx.receipt.to_bytes(),
            fragment: fx.frags[i].to_bytes(),
        })
    }

    #[test]
    fn store_fetch_challenge_collect() {
        let fx = fixture();
        let pid = fx.receipt.receipt.packet_id;
        assert_eq!(store(&fx, 0), Response::Ok);
        assert_eq!(store(&fx, 3), Response::Ok);
        assert_eq!(
            fx.mb.handle(Request::List { packet_id: pid }),
            Response::Indices(vec![0, 3])
        );
        assert_eq!(
            fx.mb.handle(Request::Fetch {
                packet_id: pid,
                index: 3
            }),
            Response::Fragment(fx.frags[3].to_bytes())
        );

        let c = Challenge {
            packet_id: pid,
            fragment_index: 0,
            nonce: [4; 32],
        };
        let Response::Proof(p) = fx.mb.handle(Request::Challenge {
            challenge: c.to_bytes(),
        }) else {
            panic!("no proof")
        };
        let r = &fx.receipt.receipt;
        RetentionProof::from_bytes(&p)
            .unwrap()
            .verify(&c, &r.fragment_root, r.params, r.envelope_len)
            .unwrap();

        // Only the recipient can confirm collection.
        let alice = IdentityKey::from_seed(&[1; 32]);
        let wrong = Attestation::sign(
            &alice,
            AttestationKind::Collected,
            pid,
            fx.receipt.digest(),
            1,
        )
        .unwrap();
        assert!(matches!(
            fx.mb.handle(Request::Collected {
                attestation: wrong.to_bytes()
            }),
            Response::Error {
                code: ErrorCode::Invalid,
                ..
            }
        ));
        let good = Attestation::sign(
            &fx.bob,
            AttestationKind::Collected,
            pid,
            fx.receipt.digest(),
            1,
        )
        .unwrap();
        assert_eq!(
            fx.mb.handle(Request::Collected {
                attestation: good.to_bytes()
            }),
            Response::Ok
        );
        assert_eq!(
            fx.mb.handle(Request::List { packet_id: pid }),
            Response::Indices(vec![])
        );
        // A collected packet cannot be stored again.
        assert!(matches!(
            store(&fx, 1),
            Response::Error {
                code: ErrorCode::Gone,
                ..
            }
        ));
    }

    #[test]
    fn rejects_bad_fragments_and_expires() {
        let fx = fixture();
        let pid = fx.receipt.receipt.packet_id;
        let mut bad = fx.frags[1].clone();
        bad.data[0] ^= 1;
        assert!(matches!(
            fx.mb.handle(Request::Store {
                receipt: fx.receipt.to_bytes(),
                fragment: bad.to_bytes()
            }),
            Response::Error {
                code: ErrorCode::Invalid,
                ..
            }
        ));
        assert_eq!(store(&fx, 1), Response::Ok);
        assert_eq!(fx.mb.sweep().unwrap(), 0);
        fx.now.fetch_add(72 * 3600, Ordering::SeqCst);
        assert_eq!(fx.mb.sweep().unwrap(), 1);
        assert_eq!(
            fx.mb.handle(Request::List { packet_id: pid }),
            Response::Indices(vec![])
        );
        assert_eq!(fx.mb.store().stats().unwrap(), Default::default());
        assert!(matches!(
            store(&fx, 1),
            Response::Error {
                code: ErrorCode::Gone,
                ..
            }
        ));
    }
}
