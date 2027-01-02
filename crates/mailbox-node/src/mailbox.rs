//! The mailbox rules, independent of the network (`spec/05-mailbox-protocol.md`).
//!
//! [`Mailbox::handle`] turns one [`Request`] into one [`Response`]. Everything a
//! node accepts is checked here: signatures, Merkle proofs, limits and times.

use std::path::Path;
use std::sync::Arc;

use packet::sealed::{
    account_inbox, InboxKind, SealedQuery, CLAIM_MAGIC, SEALED_NOTICE_MAGIC, SEALED_QUERY_MAGIC,
};
use packet::{
    device_authorized, AnyReceipt, Attestation, AttestationKind, Challenge, Claim, Fragment,
    InboxEntry, InboxQuery, PacketInfo, PacketReceipt, PrekeyKind, RetentionProof, SignedPrekey,
};
use pq_crypto::DeviceCertificate;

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
    /// Longest lifetime of a published one-time key.
    pub max_prekey_ttl_secs: u64,
    /// One-time keys kept per device and kind.
    pub max_prekeys_per_kind: usize,
    /// Keys accepted in one publish request.
    pub max_prekeys_per_request: usize,
    /// Receipts kept in one account's inbox.
    pub max_inbox_entries: usize,
    /// `Notify` refuses receipts created longer ago than this (spec/05 §7.3), so
    /// that devices find every new entry by re-reading a short window.
    pub max_notify_age_secs: u64,
    /// Receipts returned by one inbox request.
    pub inbox_page: usize,
    /// Bytes of fragments kept. A full node refuses new ones, and senders go on
    /// to the next node.
    pub max_fragment_bytes: u64,
    /// Bytes kept of the directory (keys, certificates and inboxes). Apart from
    /// the fragments, so that filling one does not stop the other.
    pub max_directory_bytes: u64,
    /// Requests one peer may send per minute.
    pub max_requests_per_minute: u32,
    /// Devices and nodes connected from outside at the same time.
    pub max_connections: u32,
    /// Whether to take sealed packets. Nodes up to version 0.9.0 do not know
    /// them; tests use this to play one.
    pub sealed: bool,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_ttl_secs: packet::receipt::DEFAULT_TTL_SECS,
            max_fragment_len: 8 * 1024 * 1024,
            max_clock_skew_secs: 300,
            max_prekey_ttl_secs: 60 * 86400,
            max_prekeys_per_kind: 100,
            max_prekeys_per_request: 100,
            max_inbox_entries: 10_000,
            max_notify_age_secs: 15 * 60,
            inbox_page: 100,
            max_fragment_bytes: 4 << 30,
            max_directory_bytes: 1 << 30,
            max_requests_per_minute: 1200,
            max_connections: 512,
            sealed: true,
        }
    }
}

/// A mailbox: a store plus the rules.
pub struct Mailbox {
    store: Store,
    limits: Limits,
    clock: Clock,
}

/// The answer of a node that does not keep the test chain.
pub(crate) fn no_chain() -> Response {
    Response::error(ErrorCode::NotFound, "no test chain here")
}

/// Whether a request carries one of the objects of spec/05 §12.
fn is_sealed(req: &Request) -> bool {
    match req {
        Request::Store { receipt, .. } => AnyReceipt::is_sealed(receipt),
        Request::Notify { receipt } => receipt.starts_with(&SEALED_NOTICE_MAGIC),
        Request::Collected { attestation } => attestation.starts_with(&CLAIM_MAGIC),
        Request::Inbox { query, .. } => query.starts_with(&SEALED_QUERY_MAGIC),
        _ => false,
    }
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

    /// Deletes expired one-time keys and what was kept with them.
    pub fn sweep_directory(&self) -> Result<(), StoreError> {
        self.store.sweep_directory((self.clock)())
    }

    pub(crate) fn clock(&self) -> Clock {
        self.clock.clone()
    }

    /// The limits this mailbox enforces.
    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    fn directory_full(&self, more: usize) -> bool {
        self.store.held().directory_bytes + more as u64 > self.limits.max_directory_bytes
    }

    /// Handles one request.
    pub fn handle(&self, req: Request) -> Response {
        if !self.limits.sealed && is_sealed(&req) {
            return Response::error(ErrorCode::Invalid, "does not parse or verify");
        }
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
            Request::PublishPrekeys {
                certificate,
                prekeys,
            } => self.publish_prekeys(&certificate, &prekeys),
            Request::TakePrekeys { account, kind } => self.take_prekeys(&account, kind),
            Request::Notify { receipt } => self.notify(&receipt),
            // For the node, which has the connections; nothing to keep here.
            Request::Meet { .. } => Response::Ok,
            Request::Chain { .. } => no_chain(),
            Request::Inbox { certificate, query } => self.inbox(&certificate, &query),
        }
    }

    /// Parses an optional certificate (empty means the identity key).
    fn certificate(bytes: &[u8]) -> Result<Option<DeviceCertificate>, Response> {
        if bytes.is_empty() {
            return Ok(None);
        }
        DeviceCertificate::from_bytes(bytes)
            .map(Some)
            .map_err(|_| Response::error(ErrorCode::Invalid, "certificate does not verify"))
    }

    fn publish_prekeys(&self, certificate: &[u8], prekeys: &[Vec<u8>]) -> Response {
        let now = (self.clock)();
        let cert = match Self::certificate(certificate) {
            Ok(c) => c,
            Err(e) => return e,
        };
        if prekeys.is_empty() || prekeys.len() > self.limits.max_prekeys_per_request {
            return Response::error(ErrorCode::Limit, "wrong number of keys");
        }
        let mut parsed = Vec::with_capacity(prekeys.len());
        for bytes in prekeys {
            let Ok(k) = SignedPrekey::from_bytes(bytes) else {
                return Response::error(ErrorCode::Invalid, "key does not parse or verify");
            };
            parsed.push(k);
        }
        let size = certificate.len() + prekeys.iter().map(Vec::len).sum::<usize>();
        if self.directory_full(size) {
            return Response::error(ErrorCode::Limit, "node full");
        }
        let first = &parsed[0].prekey;
        let (account, device_key) = (first.account, first.device_key.clone());
        if parsed
            .iter()
            .any(|k| k.prekey.account != account || k.prekey.device_key != device_key)
        {
            return Response::error(ErrorCode::Invalid, "keys of several devices");
        }
        if !device_authorized(&account, &device_key, cert.as_ref()) {
            return Response::error(
                ErrorCode::Invalid,
                "the device does not speak for the account",
            );
        }
        let mut rows = Vec::with_capacity(parsed.len());
        for k in &parsed {
            let p = &k.prekey;
            if p.expires_at <= now
                || p.expires_at - p.created_at > self.limits.max_prekey_ttl_secs
                || p.created_at > now + self.limits.max_clock_skew_secs
            {
                return Response::error(ErrorCode::Limit, "key lifetime out of range");
            }
            rows.push((p.kind as u8, k.id(), p.expires_at, k.to_bytes()));
        }
        let cert_bytes = cert.map(|_| certificate);
        match self.store.put_prekeys(
            account.as_bytes(),
            &device_key.fingerprint(),
            cert_bytes,
            &rows,
            now,
            self.limits.max_prekeys_per_kind,
        ) {
            Ok(_) => Response::Ok,
            Err(e) => internal(e),
        }
    }

    fn take_prekeys(&self, account: &[u8; 20], kind: u8) -> Response {
        let Some(last) = PrekeyKind::from_u8(kind).ok().and_then(|k| k.last_resort()) else {
            return Response::error(ErrorCode::Malformed, "no such key kind to take");
        };
        match self
            .store
            .take_prekeys(account, kind, last as u8, (self.clock)())
        {
            Ok(v) if v.is_empty() => Response::error(ErrorCode::NotFound, "no keys left"),
            Ok(v) => Response::Prekeys(v),
            Err(e) => internal(e),
        }
    }

    fn notify(&self, receipt: &[u8]) -> Response {
        let now = (self.clock)();
        if self.directory_full(receipt.len()) {
            return Response::error(ErrorCode::Limit, "node full");
        }
        let Ok(entry) = InboxEntry::from_bytes(receipt) else {
            return Response::error(ErrorCode::Invalid, "receipt does not parse or verify");
        };
        let info = entry.info();
        if let Err(refusal) = self.check_times(&info, now) {
            return refusal;
        }
        if info.created_at + self.limits.max_notify_age_secs < now {
            return Response::error(ErrorCode::Limit, "receipt too old to notify");
        }
        let max = self.limits.max_inbox_entries;
        let put = match &entry {
            InboxEntry::Signed(receipt) => self.store.put_inbox(receipt, max),
            InboxEntry::Sealed(notice) => self.store.put_sealed(notice, max),
        };
        match put {
            Ok(true) => Response::Ok,
            Ok(false) => Response::error(ErrorCode::Limit, "inbox full"),
            Err(e) => internal(e),
        }
    }

    /// Whether a receipt is in force and asks for no more than this node gives.
    fn check_times(&self, r: &PacketInfo, now: u64) -> Result<(), Response> {
        if r.expires_at <= now {
            return Err(Response::error(ErrorCode::Gone, "receipt expired"));
        }
        if r.expires_at - r.created_at > self.limits.max_ttl_secs
            || r.created_at > now + self.limits.max_clock_skew_secs
        {
            return Err(Response::error(
                ErrorCode::Limit,
                "retention time out of range",
            ));
        }
        Ok(())
    }

    /// The entries of several inboxes of conversations. Whoever knows their ids
    /// may read them.
    fn sealed_inboxes(&self, query: &[u8]) -> Response {
        let Ok(q) = SealedQuery::from_bytes(query) else {
            return Response::error(ErrorCode::Invalid, "query does not parse");
        };
        let mut receipts = Vec::new();
        for (inbox, after) in &q.inboxes {
            let room = self.limits.inbox_page - receipts.len();
            let page = self
                .store
                .sealed_inbox(InboxKind::Conversation, inbox, *after, room);
            match page {
                Ok((found, more)) => {
                    receipts.extend(found);
                    if more {
                        return Response::Inbox {
                            receipts,
                            more,
                            prekeys_left: Vec::new(),
                        };
                    }
                }
                Err(e) => return internal(e),
            }
        }
        Response::Inbox {
            receipts,
            more: false,
            prekeys_left: Vec::new(),
        }
    }

    /// Both kinds of entries of an account's inbox, in order.
    fn account_entries(
        &self,
        account: &pq_crypto::Address,
        after: (u64, packet::Digest32),
    ) -> Result<(Vec<Vec<u8>>, bool), StoreError> {
        let limit = self.limits.inbox_page;
        let (signed, more) = self.store.inbox(account.as_bytes(), after, limit)?;
        let inbox = account_inbox(account);
        let (sealed, more_sealed) =
            self.store
                .sealed_inbox(InboxKind::Account, &inbox, after, limit)?;
        if sealed.is_empty() {
            return Ok((signed, more));
        }
        let mut all: Vec<_> = signed
            .into_iter()
            .chain(sealed)
            .filter_map(|b| Some((InboxEntry::from_bytes(&b).ok()?.position(), b)))
            .collect();
        all.sort();
        let more = more || more_sealed || all.len() > limit;
        all.truncate(limit);
        Ok((all.into_iter().map(|(_, b)| b).collect(), more))
    }

    fn inbox(&self, certificate: &[u8], query: &[u8]) -> Response {
        if query.starts_with(&SEALED_QUERY_MAGIC) {
            return self.sealed_inboxes(query);
        }
        let now = (self.clock)();
        let cert = match Self::certificate(certificate) {
            Ok(c) => c,
            Err(e) => return e,
        };
        let Ok(q) = InboxQuery::from_bytes(query) else {
            return Response::error(ErrorCode::Invalid, "query does not parse or verify");
        };
        if q.time.abs_diff(now) > self.limits.max_clock_skew_secs {
            return Response::error(ErrorCode::Invalid, "query too old or from the future");
        }
        if !device_authorized(&q.account, &q.device_key, cert.as_ref()) {
            return Response::error(
                ErrorCode::Invalid,
                "the device does not speak for the account",
            );
        }
        let account = q.account.as_bytes();
        let kinds: Vec<u8> = PrekeyKind::ALL.iter().map(|k| *k as u8).collect();
        let left = match self
            .store
            .prekey_counts(account, &q.device_key.fingerprint(), &kinds, now)
        {
            Ok(v) => v,
            Err(e) => return internal(e),
        };
        match self.account_entries(&q.account, q.after) {
            Ok((receipts, more)) => Response::Inbox {
                receipts,
                more,
                prekeys_left: left,
            },
            Err(e) => internal(e),
        }
    }

    fn store_fragment(&self, receipt: &[u8], fragment: &[u8]) -> Response {
        let now = (self.clock)();
        let Ok(receipt) = AnyReceipt::from_bytes(receipt) else {
            return Response::error(ErrorCode::Invalid, "receipt does not parse or verify");
        };
        let Ok(fragment) = Fragment::from_bytes(fragment) else {
            return Response::error(ErrorCode::Malformed, "fragment does not parse");
        };
        let r = receipt.info();
        if let Err(refusal) = self.check_times(&r, now) {
            return refusal;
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
        let held = self.store.held().fragment_bytes;
        if held + fragment.data.len() as u64 > self.limits.max_fragment_bytes {
            return Response::error(ErrorCode::Limit, "node full");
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
        if attestation.starts_with(&CLAIM_MAGIC) {
            let Ok(claim) = Claim::from_bytes(attestation) else {
                return Response::error(ErrorCode::Invalid, "claim does not parse");
            };
            return match self.store.collect_sealed(&claim) {
                Ok(true) => Response::Ok,
                Ok(false) => Response::error(ErrorCode::NotFound, "no such packet here"),
                Err(e) => internal(e),
            };
        }
        let Ok(a) = Attestation::from_bytes(attestation) else {
            return Response::error(ErrorCode::Invalid, "attestation does not parse or verify");
        };
        if a.kind != AttestationKind::Collected {
            return Response::error(ErrorCode::Invalid, "not a collected attestation");
        }
        let receipt = match self.store.receipt(&a.subject) {
            Ok(Some(AnyReceipt::Signed(r))) => r,
            Ok(_) => return Response::error(ErrorCode::NotFound, "packet not held"),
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
    use crate::store::Held;
    use packet::sealed::{claim_hash, SealedReceipt};
    use packet::{fragment, FragmentParams, Receipt, SealedNotice, SignedReceipt};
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

    /// Puts a sealed packet in a fixture: its notice and the claim that deletes it.
    fn sealed(fx: &Fixture, kind: InboxKind, inbox: [u8; 32]) -> (SealedNotice, Claim) {
        let info = fx.receipt.info();
        let claim = Claim {
            packet_id: info.packet_id,
            claim: [5; 32],
        };
        let notice = SealedNotice {
            kind,
            inbox,
            receive_key: [0; 32],
            receipt: SealedReceipt {
                claim_hash: claim_hash(&claim.claim),
                info,
            },
        };
        let stored = fx.mb.handle(Request::Store {
            receipt: notice.receipt.to_bytes(),
            fragment: fx.frags[0].to_bytes(),
        });
        assert_eq!(stored, Response::Ok);
        let notified = fx.mb.handle(Request::Notify {
            receipt: notice.to_bytes(),
        });
        assert_eq!(notified, Response::Ok);
        (notice, claim)
    }

    fn read(fx: &Fixture, query: Vec<u8>) -> (Vec<Vec<u8>>, bool) {
        let certificate = Vec::new();
        match fx.mb.handle(Request::Inbox { certificate, query }) {
            Response::Inbox { receipts, more, .. } => (receipts, more),
            other => panic!("{other:?}"),
        }
    }

    fn ask(inboxes: &[[u8; 32]]) -> Vec<u8> {
        let from_start = |i: &[u8; 32]| (*i, (0, [0; 32]));
        SealedQuery {
            inboxes: inboxes.iter().map(from_start).collect(),
        }
        .to_bytes()
    }

    #[test]
    fn a_sealed_packet_is_kept_read_and_collected() {
        let fx = fixture();
        let inbox = [7; 32];
        let (notice, claim) = sealed(&fx, InboxKind::Conversation, inbox);
        let held = fx.mb.store().held();
        assert_eq!(held.directory_bytes, notice.to_bytes().len() as u64);
        let (found, more) = read(&fx, ask(&[[1; 32], inbox]));
        assert_eq!((found, more), (vec![notice.to_bytes()], false));

        let collect = |claim: &Claim| {
            fx.mb.handle(Request::Collected {
                attestation: claim.to_bytes(),
            })
        };
        let refused =
            |r: Response, why: ErrorCode| matches!(r, Response::Error { code, .. } if code == why);
        let wrong = Claim {
            claim: [6; 32],
            ..claim
        };
        assert!(refused(collect(&wrong), ErrorCode::NotFound));
        assert_eq!(fx.mb.store().held().fragments, 1);
        // Nor is it deleted with a signature, which would say whose it was.
        let signed = Attestation::sign(
            &fx.bob,
            AttestationKind::Collected,
            claim.packet_id,
            [0; 32],
            1,
        );
        let attestation = signed.unwrap().to_bytes();
        let answer = fx.mb.handle(Request::Collected { attestation });
        assert!(refused(answer, ErrorCode::NotFound));

        assert_eq!(collect(&claim), Response::Ok);
        assert_eq!(fx.mb.store().held(), Held::default());
        assert!(read(&fx, ask(&[inbox])).0.is_empty());
        assert!(refused(collect(&claim), ErrorCode::NotFound));
        let again = fx.mb.handle(Request::Store {
            receipt: notice.receipt.to_bytes(),
            fragment: fx.frags[1].to_bytes(),
        });
        assert!(refused(again, ErrorCode::Gone));
    }

    #[test]
    fn only_its_devices_read_the_inbox_of_an_account() {
        let fx = fixture();
        let bob = fx.bob.verifying_key().address();
        let inbox = account_inbox(&bob);
        let (notice, _) = sealed(&fx, InboxKind::Account, inbox);
        // Anyone can compute the id of this inbox.
        assert!(read(&fx, ask(&[inbox])).0.is_empty());
        // A signed receipt of an earlier version is in the same list, in order.
        let mut earlier = fx.receipt.receipt.clone();
        earlier.created_at -= 1;
        earlier.expires_at -= 1;
        let earlier = earlier.sign(&IdentityKey::from_seed(&[1; 32])).unwrap();
        let receipt = earlier.to_bytes();
        assert_eq!(fx.mb.handle(Request::Notify { receipt }), Response::Ok);
        let query = |after| {
            let now = fx.now.load(Ordering::SeqCst);
            InboxQuery::sign(&fx.bob, bob, after, now)
                .unwrap()
                .to_bytes()
        };
        let both = vec![earlier.to_bytes(), notice.to_bytes()];
        assert_eq!(read(&fx, query((0, [0; 32]))), (both, false));
        let r = &earlier.receipt;
        let rest = read(&fx, query((r.created_at, r.packet_id)));
        assert_eq!(rest, (vec![notice.to_bytes()], false));
    }

    #[test]
    fn sealed_notices_have_pages_limits_and_an_end() {
        let fx = fixture();
        let (notice, _) = sealed(&fx, InboxKind::Conversation, [7; 32]);
        for n in 1..=150u8 {
            let mut other = notice;
            other.inbox = [n % 2; 32];
            other.receipt.info.packet_id = [n; 32];
            let receipt = other.to_bytes();
            assert_eq!(fx.mb.handle(Request::Notify { receipt }), Response::Ok);
        }
        let (first, more) = read(&fx, ask(&[[0; 32], [1; 32]]));
        assert_eq!((first.len(), more), (100, true));
        let last = SealedNotice::from_bytes(&first[99]).unwrap();
        assert_eq!(last.inbox, [1; 32], "75 of the first inbox come before");
        let after = (last.receipt.info.created_at, last.receipt.info.packet_id);
        let query = SealedQuery {
            inboxes: vec![([1; 32], after)],
        };
        let (rest, more) = read(&fx, query.to_bytes());
        assert_eq!((rest.len(), more), (50, false));

        let old = |secs| {
            let mut n = notice;
            n.receipt.info.created_at -= secs;
            n.receipt.info.expires_at -= secs;
            let receipt = n.to_bytes();
            fx.mb.handle(Request::Notify { receipt })
        };
        assert_eq!(old(899), Response::Ok);
        assert!(matches!(old(901), Response::Error { .. }));
        fx.now.fetch_add(72 * 3600, Ordering::SeqCst);
        fx.mb.sweep().unwrap();
        assert_eq!(fx.mb.store().held(), Held::default());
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

    fn prekeys(
        key: &IdentityKey,
        account: pq_crypto::Address,
        kind: PrekeyKind,
        n: usize,
        now: u64,
    ) -> Vec<Vec<u8>> {
        (0..n)
            .map(|i| {
                let payload = match kind {
                    PrekeyKind::ReceiveKey | PrekeyKind::LastReceiveKey => {
                        pq_crypto::SecretKey::generate()
                            .unwrap()
                            .public_key()
                            .to_bytes()
                    }
                    PrekeyKind::KeyPackage | PrekeyKind::LastKeyPackage => vec![i as u8 + 1; 100],
                };
                packet::Prekey {
                    kind,
                    account,
                    device_key: key.verifying_key(),
                    created_at: now,
                    expires_at: now + 7 * 86400,
                    payload,
                }
                .sign(key)
                .unwrap()
                .to_bytes()
            })
            .collect()
    }

    fn publish(fx: &Fixture, cert: Vec<u8>, keys: Vec<Vec<u8>>) -> Response {
        fx.mb.handle(Request::PublishPrekeys {
            certificate: cert,
            prekeys: keys,
        })
    }

    fn take(fx: &Fixture, account: &pq_crypto::Address, kind: PrekeyKind) -> Response {
        fx.mb.handle(Request::TakePrekeys {
            account: *account.as_bytes(),
            kind: kind as u8,
        })
    }

    #[test]
    fn prekeys_are_taken_once_per_device() {
        let fx = fixture();
        let now = fx.now.load(Ordering::SeqCst);
        let account = fx.bob.verifying_key().address();
        let laptop = IdentityKey::from_seed(&[3; 32]);
        let cert = pq_crypto::DeviceCertificate::issue(&fx.bob, &laptop.verifying_key(), now)
            .unwrap()
            .to_bytes();

        let phone_keys = prekeys(&fx.bob, account, PrekeyKind::ReceiveKey, 2, now);
        assert_eq!(publish(&fx, vec![], phone_keys.clone()), Response::Ok);
        // A linked device needs its certificate.
        let laptop_keys = prekeys(&laptop, account, PrekeyKind::ReceiveKey, 1, now);
        assert!(matches!(
            publish(&fx, vec![], laptop_keys.clone()),
            Response::Error {
                code: ErrorCode::Invalid,
                ..
            }
        ));
        assert_eq!(
            publish(&fx, cert.clone(), laptop_keys.clone()),
            Response::Ok
        );
        // Someone else's keys cannot be published for Bob.
        let mallory = IdentityKey::from_seed(&[4; 32]);
        assert!(matches!(
            publish(
                &fx,
                vec![],
                prekeys(&mallory, account, PrekeyKind::ReceiveKey, 1, now)
            ),
            Response::Error {
                code: ErrorCode::Invalid,
                ..
            }
        ));

        // One key per device, each given once.
        let Response::Prekeys(first) = take(&fx, &account, PrekeyKind::ReceiveKey) else {
            panic!("no keys")
        };
        assert_eq!(first.len(), 2);
        assert!(first.contains(&(cert.clone(), laptop_keys[0].clone())));
        assert!(first
            .iter()
            .any(|(c, k)| c.is_empty() && phone_keys.contains(k)));
        let Response::Prekeys(second) = take(&fx, &account, PrekeyKind::ReceiveKey) else {
            panic!("no keys")
        };
        assert_eq!(second.len(), 1);
        assert!(phone_keys.contains(&second[0].1) && second[0].1 != first[0].1);
        assert!(matches!(
            take(&fx, &account, PrekeyKind::ReceiveKey),
            Response::Error {
                code: ErrorCode::NotFound,
                ..
            }
        ));

        // Key packages are separate, and expire.
        assert_eq!(
            publish(
                &fx,
                vec![],
                prekeys(&fx.bob, account, PrekeyKind::KeyPackage, 3, now)
            ),
            Response::Ok
        );
        fx.now.fetch_add(8 * 86400, Ordering::SeqCst);
        assert!(matches!(
            take(&fx, &account, PrekeyKind::KeyPackage),
            Response::Error {
                code: ErrorCode::NotFound,
                ..
            }
        ));

        // The certificate stayed; without keys it goes, and nothing is left.
        assert!(fx.mb.store().held().directory_bytes > 0);
        fx.mb.sweep_directory().unwrap();
        assert_eq!(fx.mb.store().held(), crate::store::Held::default());
    }

    #[test]
    fn the_last_resort_key_is_never_used_up() {
        let fx = fixture();
        let now = fx.now.load(Ordering::SeqCst);
        let account = fx.bob.verifying_key().address();
        let key = |kind, at| prekeys(&fx.bob, account, kind, 1, at).remove(0);
        let once = key(PrekeyKind::ReceiveKey, now);
        let last = key(PrekeyKind::LastReceiveKey, now);
        let both = vec![last.clone(), once.clone()];
        assert_eq!(publish(&fx, vec![], both), Response::Ok);
        let given = || match take(&fx, &account, PrekeyKind::ReceiveKey) {
            Response::Prekeys(keys) => keys.into_iter().map(|(_, k)| k).collect::<Vec<_>>(),
            other => panic!("no keys: {other:?}"),
        };
        assert_eq!(given(), vec![once]);
        for _ in 0..3 {
            assert_eq!(given(), vec![last.clone()]);
        }
        // It stands in only for its own kind, and nobody asks for it directly.
        for (kind, code) in [
            (PrekeyKind::KeyPackage, ErrorCode::NotFound),
            (PrekeyKind::LastReceiveKey, ErrorCode::Malformed),
        ] {
            assert!(
                matches!(take(&fx, &account, kind), Response::Error { code: c, .. } if c == code)
            );
        }

        // A device has one: a newer one takes its place, and an older one that
        // somebody sends again does not.
        let newer = key(PrekeyKind::LastReceiveKey, now + 1);
        let one = fx.mb.store().held();
        for k in [&newer, &last] {
            assert_eq!(publish(&fx, vec![], vec![k.clone()]), Response::Ok);
            assert_eq!(given(), vec![newer.clone()]);
        }
        assert_eq!(fx.mb.store().held(), one);
        fx.now.fetch_add(8 * 86400, Ordering::SeqCst);
        fx.mb.sweep_directory().unwrap();
        assert_eq!(fx.mb.store().held(), crate::store::Held::default());
    }

    #[test]
    fn inbox_needs_the_account_and_pages() {
        let fx = fixture();
        let now = fx.now.load(Ordering::SeqCst);
        let account = fx.bob.verifying_key().address();
        assert_eq!(
            fx.mb.handle(Request::Notify {
                receipt: fx.receipt.to_bytes()
            }),
            Response::Ok
        );
        // Notifying twice keeps one entry.
        assert_eq!(
            fx.mb.handle(Request::Notify {
                receipt: fx.receipt.to_bytes()
            }),
            Response::Ok
        );
        assert_eq!(
            publish(
                &fx,
                vec![],
                prekeys(&fx.bob, account, PrekeyKind::ReceiveKey, 3, now)
            ),
            Response::Ok
        );

        let ask = |key: &IdentityKey, after, time| {
            fx.mb.handle(Request::Inbox {
                certificate: vec![],
                query: packet::InboxQuery::sign(key, account, after, time)
                    .unwrap()
                    .to_bytes(),
            })
        };
        assert_eq!(
            ask(&fx.bob, (0, [0; 32]), now),
            Response::Inbox {
                receipts: vec![fx.receipt.to_bytes()],
                more: false,
                prekeys_left: vec![3, 0, 0, 0],
            }
        );
        // After the last entry, nothing.
        let r = &fx.receipt.receipt;
        assert_eq!(
            ask(&fx.bob, (r.created_at, r.packet_id), now),
            Response::Inbox {
                receipts: vec![],
                more: false,
                prekeys_left: vec![3, 0, 0, 0],
            }
        );
        // Only the account reads its inbox, and only with a fresh query.
        let alice = IdentityKey::from_seed(&[1; 32]);
        assert!(matches!(
            ask(&alice, (0, [0; 32]), now),
            Response::Error {
                code: ErrorCode::Invalid,
                ..
            }
        ));
        assert!(matches!(
            ask(&fx.bob, (0, [0; 32]), now - 3600),
            Response::Error {
                code: ErrorCode::Invalid,
                ..
            }
        ));
        // Entries leave with their receipt.
        fx.now.fetch_add(72 * 3600, Ordering::SeqCst);
        fx.mb.sweep().unwrap();
        let Response::Inbox { receipts, .. } = ask(&fx.bob, (0, [0; 32]), now + 72 * 3600) else {
            panic!("no inbox")
        };
        assert!(receipts.is_empty());
    }

    #[test]
    fn notify_refuses_old_receipts() {
        let fx = fixture();
        // 16 minutes after the receipt was made: too late to put it in an inbox.
        fx.now.fetch_add(16 * 60, Ordering::SeqCst);
        assert!(matches!(
            fx.mb.handle(Request::Notify {
                receipt: fx.receipt.to_bytes()
            }),
            Response::Error {
                code: ErrorCode::Limit,
                ..
            }
        ));
    }

    #[test]
    fn a_full_node_refuses_and_frees_space() {
        let fx = fixture();
        assert_eq!(store(&fx, 0), Response::Ok);
        let one = fx.mb.store().held();
        assert_eq!(one.fragments, 1);
        // The same fragment again takes no more space.
        assert_eq!(store(&fx, 0), Response::Ok);
        assert_eq!(fx.mb.store().held(), one);

        let mut mb = fx.mb;
        mb.limits.max_fragment_bytes = one.fragment_bytes + 1;
        mb.limits.max_directory_bytes = 0;
        let fx = Fixture { mb, ..fx };
        let full = |r| matches!(r, Response::Error { code: ErrorCode::Limit, message } if message == "node full");
        assert!(full(store(&fx, 1)));
        assert!(full(fx.mb.handle(Request::Notify {
            receipt: fx.receipt.to_bytes()
        })));

        fx.now.fetch_add(73 * 3600, Ordering::SeqCst);
        assert_eq!(fx.mb.sweep().unwrap(), 1);
        assert_eq!(fx.mb.store().held(), crate::store::Held::default());
    }
}
