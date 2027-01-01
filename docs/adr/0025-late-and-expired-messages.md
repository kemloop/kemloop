# ADR 0025: A late message does not hold back the others, and an expired one can be sent again

Status: **accepted** (2027-01-01). The project lead asked to go on with the delivery of messages after app 0.9.0 and approved the change; the design is the maintainers'.

## Context

Nodes are home computers: they are turned off and come back. Two things went wrong because of that:

1. **A device read its inbox strictly in order.** If the nodes that held a packet were off, it stopped there and tried again until they came back or the packet expired, up to 72 hours later. Everything that arrived after it waited too, also from other people.
2. **An expired message looked like any other.** Nodes delete a packet after 72 hours. Its sender went on seeing one check, as in ADR 0018, and could only guess. If it was the first message of a chat, what starts the chat expired with it, and the contact could not read anything written there afterwards.

## Decision

**Late packets**

1. When too few pieces of a packet can be fetched and the device is connected, its receipt is set aside in `missing/`, in the account folder, and the inbox goes on.
2. Each run looks again for up to 8 of those packets, after the new ones. The time between tries grows from 10 seconds to 15 minutes. They are forgotten when they expire, and 500 are kept at most.
3. A message frame for a conversation that the device has not joined yet, or for a change of members that it has not seen, waits in `incoming/` as long as the nodes would have kept it: what it needs may be in a late packet.
4. MLS deletes the key of a skipped message after 5 later ones from the same sender. Now it waits for 200, so that a late message can still be read.

**Expired messages**

5. A sent message that nobody confirmed in 72 hours shows a warning in place of the check. Below the last one, the app says so and offers to send them again. It does not do it by itself, because they may have arrived: the confirmation can be lost too, and people who do not know the sender do not confirm (ADR 0018).
6. Sending again encrypts again. If a confirmation of the first one comes before that, the message shows its checks as always.
7. What starts a chat is kept until something comes back from the contact. If it expired, it goes out again before the next message. A contact who already had it ignores it.

## Alternatives considered

- **Waiting only some minutes for a late packet, and then dropping it.** Simpler, but it loses messages when a computer sleeps for an hour.
- **Sending expired messages again without asking.** Nobody would have to look at the chat. But contacts with earlier versions, and strangers, never confirm: they would get everything twice, every three days.
- **Sending the same encrypted frame again**, which a contact who has it would ignore. It can no longer be read after many later messages, which is what happens when someone is away for days, and every frame would have to be kept.
- **Keeping packets for longer on the nodes.** It costs their owners space, and the limit would still exist.

## Consequences

- A late message shows after others that were written later.
- **The key of a message that never arrives stays on the device for longer**: until 200 later ones from the same person, instead of 5. Whoever steals the device and had recorded that packet, and has its one-time key too, could read it.
- The sender of an expired message cannot know whether it arrived. The app says that nobody confirmed it, not that it was lost.
- Someone who was blocked (ADR 0021) sees the same warning as if the device were off.
- Messages sent before this version show the warning too, if they were never confirmed. Chats that started before it do not keep what starts them.
- Nothing changes in the protocol, and it works with earlier versions. The fix for late packets needs the new version only on the device that receives.

## How it is checked

- `crates/client-core/tests/missing.rs`: with two packets that no node has, the nine messages after them arrive, and a late one is read when it turns up; messages wait for the start of their chat, also if the app is closed meanwhile.
- `app/rust/tests/expired.rs`: the network drops a whole chat before the contact comes back; sent again, it arrives complete, and sending to someone who already had it breaks nothing.
