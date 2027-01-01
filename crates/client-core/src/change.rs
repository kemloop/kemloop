//! Changes to a message already sent (spec/06 §3.2): its author edits or
//! deletes it, also on the devices of the others.

use crate::ack::MessageId;

const MAGIC: [u8; 5] = *b"KLED\x01";
const EDIT: u8 = 1;
const DELETE: u8 = 2;

/// What its author did to a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The message, named by [`crate::message_id`] of its first frame.
    pub target: MessageId,
    /// Increases with each change of the same message: one that arrives late
    /// does not undo a later one.
    pub revision: u32,
    /// The whole new text, or `None` if the message was deleted.
    pub text: Option<String>,
}

pub(crate) fn encode(change: &Change) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.push(if change.text.is_some() { EDIT } else { DELETE });
    out.extend_from_slice(&change.revision.to_be_bytes());
    out.extend_from_slice(&change.target);
    out.extend_from_slice(change.text.as_deref().unwrap_or_default().as_bytes());
    out
}

/// `None` if `body` is malformed or of a kind this version does not know.
pub(crate) fn decode(body: &[u8]) -> Option<Change> {
    let (op, rest) = body.strip_prefix(&MAGIC)?.split_first()?;
    let (revision, rest) = rest.split_first_chunk::<4>()?;
    let (target, text) = rest.split_first_chunk::<16>()?;
    let text = match *op {
        EDIT if !text.is_empty() => Some(String::from_utf8(text.to_vec()).ok()?),
        DELETE if text.is_empty() => None,
        _ => return None,
    };
    Some(Change {
        target: *target,
        revision: u32::from_be_bytes(*revision),
        text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding() {
        let edit = Change {
            target: [7; 16],
            revision: 258,
            text: Some("mañana".into()),
        };
        let delete = Change {
            text: None,
            ..edit.clone()
        };
        let body = encode(&edit);
        assert_eq!(body[..10], *b"KLED\x01\x01\x00\x00\x01\x02");
        assert_eq!(body[10..26], [7; 16]);
        assert_eq!(decode(&body), Some(edit));
        assert_eq!(decode(&body[..26]), None, "an edit without text");
        assert_eq!(decode(&body[..25]), None, "truncated");
        assert_eq!(decode(&encode(&delete)), Some(delete.clone()));
        let with = |i: usize, byte: u8| {
            let mut b = encode(&delete);
            b[i] = byte;
            b
        };
        assert_eq!(decode(&with(4, 2)), None, "another version");
        assert_eq!(decode(&with(5, 3)), None, "unknown operation");
        assert_eq!(decode(&with(5, 0)), None, "unknown operation");
        let mut more = encode(&delete);
        more.push(b'x');
        assert_eq!(decode(&more), None, "a deletion with text");
        more[5] = EDIT;
        more[26] = 0xff;
        assert_eq!(decode(&more), None, "not UTF-8");
    }
}
