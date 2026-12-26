//! What the app does after the user taps the send button.

use kemloop_bridge::api::chats::{queue_text, send_next, SendStep};

/// Sends everything that waits. Returns the last step: `Idle`, or `Waiting` if
/// the network does not answer.
pub fn deliver(dir: &str) -> SendStep {
    loop {
        let step = send_next(dir.into()).unwrap();
        if matches!(step, SendStep::Idle | SendStep::Waiting) {
            return step;
        }
    }
}

/// Writes `text` to `address` and sends it. Returns the id of the chat.
#[allow(dead_code)]
pub fn write(dir: &str, address: &str, text: &str) -> String {
    let queue = |t: &str| queue_text(dir.into(), address.into(), None, t.into()).unwrap();
    let chat = queue(text);
    assert_eq!(deliver(dir), SendStep::Idle);
    if !chat.starts_with("to:") {
        return chat;
    }
    // The chat has started and has its own id now.
    let chats = kemloop_bridge::api::chats::list_chats(dir.into()).unwrap();
    let found = chats.into_iter().find(|c| c.members == [address]);
    found.unwrap().id
}
