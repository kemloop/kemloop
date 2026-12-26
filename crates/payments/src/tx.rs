//! Transactions of the chain: Cosmos SDK transactions signed with ML-DSA-65
//! in the mode `SIGN_MODE_DIRECT`.

use pq_crypto::{Address, IdentityKey};
use sha2::{Digest, Sha256};

use crate::wire::{Message, Writer};
use crate::DENOM;

const SEND: &str = "/cosmos.bank.v1beta1.MsgSend";
const REPORT: &str = "/kemloop.rewards.v1.MsgReport";
const SET_WANTED: &str = "/kemloop.rewards.v1.MsgSetWanted";
const PUBLIC_KEY: &str = "/cosmos.crypto.mldsa65.PubKey";
/// Enough for one message with its signature, whose size also costs gas.
const GAS: u64 = 400_000;
/// The chain refuses a transaction that arrives later than this.
pub const VALID_SECS: u64 = 600;

/// What a transaction does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Pays `amount` base units to a wallet.
    Pay {
        /// Who receives.
        to: Address,
        /// Base units.
        amount: u64,
    },
    /// Says that a node is on during a reward period.
    Report {
        /// The current period.
        period: u64,
    },
    /// Says how many nodes the network needs (the test chain's operator only).
    SetWanted {
        /// Nodes.
        wanted: u64,
    },
}

/// What the chain knows of an account; each transaction names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AccountState {
    /// The account's number on this chain.
    pub number: u64,
    /// How many transactions it has sent.
    pub sequence: u64,
}

fn any(url: &str, value: Vec<u8>) -> Vec<u8> {
    Writer::default().bytes(1, url).bytes(2, value).0
}

/// Builds and signs a transaction, valid for [`VALID_SECS`] from `now` (Unix seconds).
pub fn sign(
    key: &IdentityKey,
    chain_id: &str,
    account: AccountState,
    action: &Action,
    now: u64,
) -> Result<Vec<u8>, pq_crypto::Error> {
    let public = key.verifying_key();
    let me = public.address().to_string();
    let message = match action {
        Action::Pay { to, amount } => {
            let coin = Writer::default()
                .bytes(1, DENOM)
                .bytes(2, amount.to_string());
            let send = Writer::default()
                .bytes(1, &me)
                .bytes(2, to.to_string())
                .message(3, coin.0);
            any(SEND, send.0)
        }
        Action::Report { period } => {
            any(REPORT, Writer::default().bytes(1, &me).number(2, *period).0)
        }
        Action::SetWanted { wanted } => any(
            SET_WANTED,
            Writer::default().bytes(1, &me).number(2, *wanted).0,
        ),
    };
    let until = Writer::default().number(1, now + VALID_SECS);
    let body = Writer::default().message(1, message).message(5, until.0).0;

    let key_any = any(PUBLIC_KEY, Writer::default().bytes(1, public.as_raw()).0);
    // ModeInfo { single { mode: SIGN_MODE_DIRECT } }
    let mode = Writer::default().message(1, Writer::default().number(1, 1).0);
    let signer = Writer::default()
        .message(1, key_any)
        .message(2, mode.0)
        .number(3, account.sequence);
    let fee = Writer::default().number(2, GAS);
    let auth = Writer::default().message(1, signer.0).message(2, fee.0).0;

    let doc = Writer::default()
        .bytes(1, &body)
        .bytes(2, &auth)
        .bytes(3, chain_id)
        .number(4, account.number);
    let signature = key.sign(&doc.0, b"")?;
    Ok(Writer::default()
        .bytes(1, body)
        .bytes(2, auth)
        .message(3, signature.as_bytes())
        .0)
}

/// The id of a transaction, as explorers show it.
pub fn hash(tx: &[u8]) -> String {
    hex::encode_upper(Sha256::digest(tx))
}

/// A payment inside a transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payment {
    /// Who pays.
    pub from: String,
    /// Who receives.
    pub to: String,
    /// Base units.
    pub amount: u64,
}

/// The payments of an encoded transaction, and when it says it was made (0 if it
/// does not say). Payments in other coins are left out.
pub fn read_payments(tx: &[u8]) -> Option<(Vec<Payment>, u64)> {
    let tx = Message::read(tx)?;
    let body = Message::read(tx.bytes(1))?;
    let until = Message::read(body.bytes(5))?.number(1);
    let mut out = Vec::new();
    for message in body.all(1) {
        let message = Message::read(message)?;
        if message.text(1) != SEND {
            continue;
        }
        let send = Message::read(message.bytes(2))?;
        for coin in send.all(3) {
            let coin = Message::read(coin)?;
            if let (DENOM, Ok(amount)) = (coin.text(1).as_str(), coin.text(2).parse()) {
                out.push(Payment {
                    from: send.text(1),
                    to: send.text(2),
                    amount,
                });
            }
        }
    }
    Some((out, until.saturating_sub(VALID_SECS)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signed_payment_reads_back() {
        let key = IdentityKey::from_seed(&[7; 32]);
        let to = IdentityKey::from_seed(&[8; 32]).verifying_key().address();
        let account = AccountState {
            number: 3,
            sequence: 9,
        };
        let action = Action::Pay { to, amount: 25 };
        let tx = sign(&key, "test-1", account, &action, 1_800_000_000).unwrap();
        let (payments, at) = read_payments(&tx).unwrap();
        assert_eq!(at, 1_800_000_000);
        assert_eq!(
            payments,
            [Payment {
                from: key.verifying_key().address().to_string(),
                to: to.to_string(),
                amount: 25
            }]
        );
        assert_eq!(hash(&tx).len(), 64);
        let report = sign(&key, "test-1", account, &Action::Report { period: 1 }, 1).unwrap();
        assert!(read_payments(&report).unwrap().0.is_empty());
        assert!(read_payments(b"nonsense").is_none());
    }
}
