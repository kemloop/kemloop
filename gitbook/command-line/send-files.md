---
description: "Send a file through Kemloop mailbox nodes from the terminal: create a receive key, send, collect and verify the signed receipt."
---

# Send and collect a file through Kemloop

This guide sends a file from one account to another through [mailbox nodes](../run-a-node/mailbox-nodes.md). The recipient does not need to be online at the same time.

## Before you start

* Both people have the [command-line tool](install-the-cli.md) and an account.
* At least one [node is running](../run-a-node/run-a-mailbox-node.md), and both know its address.

## 1. The recipient prepares a one-time key

```sh
kemloop identity show            # Bob's address
kemloop receive-key bob.pk       # a key for one delivery
```

Bob gives the address and `bob.pk` to Alice. Each receive key works for one file.

## 2. The sender sends the file

```sh
kemloop send --to kem1… --key bob.pk \
    --node /ip4/192.168.1.20/udp/4100/quic-v1/p2p/12D3Koo… \
    --receipt photo.klrc photo.jpg
```

Repeat `--node` for each node you know. Alice gives the receipt, `photo.klrc`, to Bob by any channel. It holds no content.

## 3. The recipient collects it

```sh
kemloop collect photo.klrc \
    --node /ip4/192.168.1.20/udp/4100/quic-v1/p2p/12D3Koo… \
    --out photo.jpg
```

The nodes delete their pieces afterwards. Bob's tool also deletes the one-time key, so the same packet cannot be opened again, even by someone who later steals the device.

## 4. Check a receipt

```sh
kemloop verify photo.klrc
```

This checks the signature and prints what the receipt says. It works for receipts, delivery records, fragments and keys.

## Limits

* Up to 64 MiB per file.
* The file expires after 72 hours if nobody collects it.
* The receive key and the receipt are exchanged by hand. The app does this step by itself for messages.

To see the whole flow on one computer, run `scripts/local-demo.sh` in the repository.
