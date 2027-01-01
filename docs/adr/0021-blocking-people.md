# ADR 0021: Blocking happens on the user's device, and nobody is told

Status: **accepted** (2027-01-01, project lead). The number 0019 belongs to the work on notifications (#101).

## Context

Anyone with a contact link can write to its owner, and links travel in invitations. There was no way to stop someone (#105). The network cannot filter for the user either: nodes see only encrypted packets, and a list of blocked accounts on a node would reveal who avoids whom.

## Decision

1. **The list of blocked accounts is in `contacts.json`**, on the device. It holds addresses, of contacts or of strangers.
2. **Messages from a blocked account are opened and discarded.** They have to be opened, because the keys of the chat (MLS) move on with each one; otherwise the chat would be broken after unblocking. They are not stored, counted or announced.
3. **Nothing is sent to them**: no messages, no acknowledgements, and no notice after a recovery. Their messages stay at one check, as with a device that is off.
4. **The chat leaves the list** and comes back with its earlier messages when they are unblocked. What they wrote while blocked does not.
5. **The warnings of the chat are kept.** If a blocked person moves to a new device, the chat goes on in the background, and the notice is there after unblocking.
6. **The app does not use their node.** Contact links can name nodes, and a node sees when a device is online.
7. **The block goes in the account backup**, in an optional field (`blocked`, spec/09 §5). Without it, recovering the account would let them back in.
8. **Where it is**: a button above the chat of someone who is not a contact, one in the contact's details, and Settings › Blocked people to undo it. Adding someone blocked asks to unblock them first.

## Alternatives considered

- **Refusing their packets at the node.** It would save traffic, but the node would learn who is blocked, and with sealed delivery (PRP-0003) it will not know who sends.
- **Keeping what they write, hidden.** Nothing would be lost by mistake, but the user asked not to receive it.
- **Leaving the chat in the list, marked as blocked.** Easier to find, but it keeps in sight the person whom the user does not want to see.
- **Counting blocks in the network** against spam. It needs a way that does not reveal who blocked whom (phase 3, [open decision 5](../open-decisions.md)).

## Consequences

- A blocked person is not told, but can suspect it: the marks stop at one check.
- **Blocking is per account.** The same person can make another one and write again. Limits against that are phase 3.
- Their packets still use the user's traffic, and their first messages of a chat still use one-time keys.
- It does not stop payments to the user's wallets, which are separate from the chat account.
- A message already waiting to leave stays on the device, and goes out after unblocking.
- In a group (command line only for now), the messages of a blocked member are discarded and the rest of the group goes on.
- Settings does not ask for a new backup because of a block: one made before it does not have it.
- **Reporting a person, the other half of #105, is not done.** It waits for the content policy, which says where reports go (#52).
