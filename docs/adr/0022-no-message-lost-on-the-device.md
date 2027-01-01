# ADR 0022: Messages are stored before they are forgotten, and last-resort keys

Status: **proposed** (2027-01-01). The project lead asked to fix both problems in app 0.9.0; the design is the maintainers'.

## Context

A review of the whole project tried two situations that are normal on a phone, and both went wrong:

1. **The app closes while it reads.** Collecting a packet deletes it from the nodes, together with the one-time key that opens it. The message was stored on the device only after every packet had been collected and decrypted. If Android closed the app in between, those messages were gone, without notice on either side: in the test, 5 messages collected and none after opening the app again. With checks in the background (ADR 0019) this would happen more often.
2. **The other person is off for a while.** Every message uses one of the recipient's one-time keys, and a device leaves 10 on each of its directory nodes. In a network with one node, as today, a contact who is off could receive 9 messages after the one that starts the chat; the next one failed with "has not opened Kemloop yet", which was not true. Only 3 new people could start a chat with them. spec/05 had this as an open point.

## Decision

**Store first, forget later**

1. What a packet held is written to `incoming/` in the account folder, and to the disk, before its key is deleted and the nodes are told. It is the MLS frame, still encrypted for the conversation.
2. Reading is split in two. `Account::receive` applies what is in `incoming/` and returns the events, each with the id of its packet, without saving the new state of the conversations. The app stores the messages. `Account::received` then saves the state and empties `incoming/`.
3. If the app stops at any point, the next run starts from the old state and the same packets, and brings the same events. `history.json` keeps the ids of the last packets it stored, so none of them shows twice.
4. If the network fails halfway through, what was already collected is shown at once.

**Last-resort keys**

5. Two new kinds of published key ([spec/05 §7.2](../../spec/05-mailbox-protocol.md)): a receive key and a key package that a node gives out again and again, only when the device has no one-time key of that sort left. Signal solves it in the same way. A node keeps one of each per device: the one that expires last.
6. A device publishes the same two on all its directory nodes and makes new ones every 7 days. The secrets of earlier ones are deleted 34 days after they were made, when nodes no longer give them out and no message to them can still be waiting.
7. Senders prefer one-time keys: they ask the other directory nodes before using a last-resort key.
8. The app's text now says what is known: that the contact cannot receive messages right now, perhaps because they have not opened the app yet or not for a month.

## Alternatives considered

- **Only more one-time keys.** 100 per node, the most a node keeps, are about 650 KB to upload for each node, and still run out. Anyone who knows an address can also take them all.
- **Keep the packet on the nodes until it is stored**, and delete its key then. The state of the conversation would still be saved before the message, so the same loss would be left in a smaller window.
- **Write the decrypted messages to a second file first.** It needs a format for every event, and leaves the texts in one more place.

## Consequences

- **Forward secrecy is a little weaker for what uses a last-resort key.** Whoever recorded those packets and then steals the device can open their outer layer for up to 34 days, instead of until they are collected. A chat message is still encrypted inside by MLS, whose keys are deleted after use, so what this shows is the frame. Two cases have less protection: a file sent from the command line to such a key, which has no MLS inside, and the start of a chat made with a last-resort key package, until its members change their keys.
- Taking all the one-time keys of an account no longer leaves it unreachable. It still costs nothing, so the limits of phase 4 remain necessary.
- **Both ends and the node need the new version** for last-resort keys. A node of 0.8 or earlier does not accept them and an app of 0.8 or earlier ignores them, as if there were no keys left. Everything else works between versions. The fix for lost messages needs only the new version on the device that receives.
- After a recovery (ADR 0020), the new device's last-resort keys take the place of the lost one's on every node that it reaches.
- Not solved here: a message that nobody collects in 72 hours is still deleted from the nodes, and its sender sees one check. And a packet whose fragments are missing holds back the ones after it until it can be collected or expires.
