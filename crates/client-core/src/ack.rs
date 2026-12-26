//! Acknowledgements (spec/06 §3.1): a device tells the sender which messages
//! arrived and which were read.

use sha3::{Digest, Sha3_256};

/// Names a message for both sides, without a field in the message itself.
pub type MessageId = [u8; 16];
/// Acknowledgements in one frame, at most.
pub const MAX_ACKS: usize = 100;

const MAGIC: [u8; 5] = *b"KLAK\x01";

/// What happened to a message on the other side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum AckStatus {
    /// A device collected and decrypted it.
    Delivered = 1,
    /// The chat was opened with the message in it.
    Read = 2,
}

/// The id of the message that `frame` (`KLCM`) carries: `SHA3-256(frame)[0..16]`.
pub fn message_id(frame: &[u8]) -> MessageId {
    let digest = Sha3_256::digest(frame);
    digest[..16].try_into().expect("16 of 32 bytes")
}

pub(crate) fn encode(acks: &[(MessageId, AckStatus)]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    for (id, status) in acks {
        out.push(*status as u8);
        out.extend_from_slice(id);
    }
    out
}

/// `None` if `body` is malformed. A status this version does not know is skipped.
pub(crate) fn decode(body: &[u8]) -> Option<Vec<(MessageId, AckStatus)>> {
    let rest = body.strip_prefix(&MAGIC)?;
    if rest.len() % 17 != 0 || rest.len() / 17 > MAX_ACKS {
        return None;
    }
    let one = |c: &[u8]| {
        let status = match c[0] {
            1 => AckStatus::Delivered,
            2 => AckStatus::Read,
            _ => return None,
        };
        Some((c[1..].try_into().ok()?, status))
    };
    Some(rest.chunks_exact(17).filter_map(one).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding() {
        let acks = vec![
            ([7; 16], AckStatus::Delivered),
            (message_id(b"frame"), AckStatus::Read),
        ];
        let body = encode(&acks);
        assert_eq!(decode(&body), Some(acks));
        assert_eq!(decode(&body[..body.len() - 1]), None, "truncated");
        assert_eq!(decode(b"KLAK\x02"), None, "another version");
        assert_eq!(decode(b"KLAK\x01"), Some(vec![]));
        let mut later = MAGIC.to_vec();
        later.extend([9; 17]);
        assert_eq!(decode(&later), Some(vec![]), "unknown status");
        assert_eq!(
            decode(&encode(&[([0; 16], AckStatus::Read); MAX_ACKS + 1])),
            None
        );
    }
}
