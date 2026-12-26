---
description: "Create encrypted one-to-one and group chats from the terminal with kemloop chat: key packages, adding and removing members, and messages."
---

# Chat from the terminal

`kemloop chat` handles one-to-one and group conversations. Each command reads or writes a small encrypted file, called a **frame**, that you deliver to the other members.

{% hint style="info" %}
These commands are meant for testing the protocol. For everyday chats, use [the app](../using-the-app/messages.md), which delivers everything by itself.
{% endhint %}

## Start a group

```sh
# Bob and Carol, each on their own computer: a file that lets others add them
kemloop chat key-package --out bob.kp

# Alice: create the conversation and add them
kemloop chat create                       # prints the conversation id
kemloop chat add <id> bob.kp carol.kp --commit add.commit --welcome add.welcome

# Bob and Carol: join with the welcome
kemloop chat join add.welcome
```

A key package works once. `add.commit` is for members who were already in the conversation; a new one has none.

## Send and receive

```sh
kemloop chat send <id> "hello" --out m1   # give m1 to every other member
kemloop chat receive m1                   # prints who wrote, and the text
```

Messages are not saved: `receive` prints them once.

## Remove someone

```sh
kemloop chat remove <id> kem1… --out rm   # give rm to every member
```

The removed person cannot read anything sent afterwards.

## See your conversations

```sh
kemloop chat list
```

## Deliver the frames

Frames are ordinary files. Send them with [`kemloop send` and `kemloop collect`](send-files.md), and the nodes see only encrypted packets.

To watch a full example with three people, run `scripts/chat-demo.sh` in the repository.
