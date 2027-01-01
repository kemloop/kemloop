# ADR 0018: Messages wait in a queue, and the other side acknowledges them

Status: **accepted** (2026-12-26, project lead). The number 0017 belongs to the pull request with the test payments (#97).

## Context

In the first chats of the project lead on mobile data, messages from the phone took much longer to leave than those from the computer. The app waited with the text still in the box and gave no sign of what happened to it. The project lead asked for what other messengers do: the message shows as soon as the button is tapped and goes out through a queue, one check when it is sent, another when it arrives, both blue when it is read, and, if it fails, an error with a small button to try again.

Two causes for the wait. A message travels in 16 fragments, and the client looked up and stored them one after another, each waiting for the answer to the one before. Next to the node that takes no time; through a bridge or on mobile data it adds up. And the app did everything (start the chat, encrypt, send) before showing the message. There were silent losses too: a message to someone without receive keys left, or whose inbox no node accepted, was shown as sent.

## Decision

1. **Fragments travel at the same time**, up to 16 at once and fewer when they are large. Collecting works the same way, and the nodes of a directory are remembered for a minute. Nothing changes in the protocol.
2. **A queue in `history.json`.** Writing only stores the message, which shows at once with a clock, also without a connection. `send_next` sends one thing per call: it starts the chat if needed, encrypts, saves the frame, and sends it. Every further try sends the **same frame**, so a message whose answer got lost never shows twice: MLS refuses the second copy.
3. **Failures.** A message that the network does not take is tried again for a minute and then marked "Not sent", with a button. It is also queued again when the connection comes back and when the user writes another one. The messages of a chat fail and leave together, in the order they were written. If the contact has no keys, it is said at once.
4. **Order.** Frames get strictly increasing times, one second apart if needed, because inboxes order by the second.
5. **Acknowledgements** are a new frame kind, `0x04` ([spec/06 §3.1](../../spec/06-conversations.md)), encrypted like any message. They name messages by the hash of the frame, so messages do not change. Versions up to 0.7.0 refuse the unknown kind and show nothing: the versions can chat with each other, and the marks stay at one check.
6. **Who gets them.** Only people the user has added or written to. A stranger learns nothing, not even that the account is in use. A message counts as read when its chat is open and the app is the active window.
7. With a chat open the app reads every 5 seconds instead of 15.

## Alternatives considered

- **A message id inside the text body.** Simple, but versions up to 0.7.0 would show it as part of the text.
- **"Delivered" from the nodes**, which already get a signed confirmation of collection. The sender would have to ask them about each packet, and it says nothing about reading.
- **Encrypting again for each try.** No need to keep the frame, but a message could arrive twice.
- **Never giving up.** The user asked to be told, and a clock that stays for hours says less than an error.

## Consequences

- With a simulated delay of 150 ms each way and one node, sending a message went from 22.5 to 3.3 seconds, and collecting one from 9.3 to 3.3. The message itself shows at once in every case.
- **More traffic**: each batch of received messages costs one or two packets back, and each uses one of the sender's one-time keys. Nodes see those packets like any other: they learn that the other account is active, as they already do when it reads its inbox.
- **Contacts learn when a message was read.** There is no switch to turn that off yet.
- A message that was sent may still expire after 72 hours without being collected. It stays at one check. (Since [ADR 0025](0025-late-and-expired-messages.md), it shows a warning and can be sent again.)
- A sent frame stays in `history.json` until it leaves, next to the text it carries.
- With several devices, one of them is enough for "delivered" or "read". Groups will need a state per member.
