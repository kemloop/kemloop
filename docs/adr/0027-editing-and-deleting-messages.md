# ADR 0027: The author of a message can edit or delete it on both sides

Status: **accepted** (2027-01-01). The project lead asked for it (#106) and approved the change; the design is the maintainers'. The number 0026 belongs to the photos (#103).

## Context

A message with a mistake, or sent to the wrong person, could not be corrected. Messages have no number that both sides know, except the hash of their frame, which acknowledgements already use (ADR 0018). Two things make a change harder than it looks: the network can deliver it before the message it changes (ADR 0025), and nothing can force another person's device to forget.

## Decision

1. **A change is a frame of its own**, kind `0x06` ([spec/06 §3.2](../../spec/06-conversations.md)), encrypted like any message. It names the message by the hash of its first frame, and carries the whole new text or nothing if it was deleted. Versions up to 0.9.0 refuse the unknown kind and go on showing the message as it was.
2. **It uses the queue and the marks of messages.** The line goes back to the clock, and its checks then tell how far the change got: two checks mean that the other device has it, two blue ones that the chat was opened with it. A change that fails or expires shows the same button as a message. So whoever deletes something can see whether that happened on the other side.
3. **Only the author.** The receiving device checks that the sender of the change, known from its signature key, wrote the message.
4. **Both sides see that it happened.** An edited message says "Edited"; a deleted one leaves the line "Message deleted". The earlier text is not kept on either device.
5. **Changes are numbered**, so that one that arrives late does not undo a later one. Nothing follows a deletion.
6. **A change whose message is not there takes its place**, and the message is discarded if it turns up later. Otherwise a late text could appear after having been deleted.
7. **A message that never left the device** is corrected or removed there, and nobody is told. If a try to send it may have arrived, it counts as sent.
8. **The app says what it cannot do.** Before deleting it warns that copies the other person already made cannot be removed.
9. A long press on a message, or a right click, opens a menu: copy, edit, delete. It replaces selecting part of the text.

## Alternatives considered

- **A time limit**, as other messengers have. The receiving device cannot check when a message was really sent, so the limit would only bind honest apps. The "Edited" mark tells that the text is not the first one. It can be added later in the app, without touching the protocol.
- **Showing the earlier versions of an edited message.** More honest with the reader, but it defeats correcting something that should not have been said.
- **Deleting without leaving a line.** The other person would see messages vanish without knowing why.
- **A new message that refers to the earlier one.** Earlier versions would show it as a strange text.
- **Deleting only on the own device**, also messages of others. Useful, but another function; it was not asked for.

## Consequences

- **Deleting is a request, not a guarantee.** A modified app can ignore it, and an earlier version does. Photos of the screen and copied text stay.
- Nodes see one more packet per change, like that of any message.
- Each side needs the new version. With an earlier one on the other side the mark stays at one check, and after 72 hours it says that nobody confirmed the change.
- What someone edits does not raise the count of unread messages or notify again. What they delete leaves the count.
- Messages sent before version 0.8.0 have no id and cannot be changed.
- After someone recovers their account on a new device, an edit of an old message, which they no longer have, shows there as a new line.
- Changes by a person who is blocked are discarded like their messages (ADR 0021).
- In groups the same frame works for every member; a state per member is still missing (ADR 0018).

## How it is checked

- `app/rust/tests/changes.rs`: two devices and a node. An edit and two deletions arrive, one of them together with its message; each gets its marks; the deleted text is in neither history file; the other person cannot edit it.
- `app/rust/src/history.rs`: late, repeated and early changes, changes by others, and messages that never left.
- `crates/client-core/src/change.rs`: the format and what it refuses. `app/test/app_test.dart`: the menu, the edit bar and the question.
