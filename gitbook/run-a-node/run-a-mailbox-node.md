---
description: "Build and run a Kemloop mailbox node from source, join several nodes into one network, open the firewall port and connect the app to it."
---

# Run a Kemloop mailbox node

This guide starts a node on your own computer and connects the app to it. You need to be comfortable with a terminal.

{% hint style="info" %}
**On Windows there is an easier way:** the app has a node inside. [Turn it on with one button](turn-on-my-node.md).
{% endhint %}

{% hint style="warning" %}
The node is a prototype without an independent audit. Start on your home network instead of exposing it to the internet.
{% endhint %}

## Requirements

* Linux, macOS or Windows. The node is tested most on Linux.
* [Git](https://git-scm.com/downloads) and [Rust](https://rustup.rs). The repository pins the compiler version, which `rustup` installs by itself.
* A C compiler: `build-essential` on Debian and Ubuntu, the Xcode command-line tools on macOS, or the Visual Studio Build Tools on Windows.

## 1. Build the node

```sh
git clone https://github.com/kemloop/kemloop.git
cd kemloop
cargo build --release -p mailbox-node
```

The program is `target/release/kemloop-mailbox` (`kemloop-mailbox.exe` on Windows).

## 2. Start it

Find your computer's address on the local network, for example `192.168.1.20`, and use it to listen:

```sh
./target/release/kemloop-mailbox --data-dir ./node1 \
    --listen /ip4/192.168.1.20/udp/4100/quic-v1 --lan
```

With `--lan`, the devices on the same network find the node by themselves.

The node prints its complete address:

```text
/ip4/192.168.1.20/udp/4100/quic-v1/p2p/12D3Koo…
```

The first node may also warn "No known peers". That is normal: it has nobody to join yet.

Keep the window open while you use the node. Press Ctrl+C to stop it.

{% hint style="info" %}
Listen on the real network address so that the printed address is one that phones can use.
{% endhint %}

## 3. Open the port

If the computer has a firewall, allow incoming **UDP** traffic on ports 4100 (the node) and 24100 (the search for nodes). On a home network, allow it for the local network only.

## 4. Connect the app

Open Kemloop on a device on the same network. It finds the node by itself. If it does not, copy the printed address into **Settings › Network**. See [Add a node by hand](../using-the-app/connect-to-a-network.md#add-a-node-by-hand).

## Add more nodes

Give each new node its own data folder and port, and the address of an existing node:

```sh
./target/release/kemloop-mailbox --data-dir ./node2 \
    --listen /ip4/192.168.1.20/udp/4101/quic-v1 \
    --bootstrap /ip4/192.168.1.20/udp/4100/quic-v1/p2p/12D3Koo…
```

With three or more nodes, one can stop without losing messages, as long as each runs on a different computer.

## Options

| Option | Meaning | Default |
|---|---|---|
| `--data-dir` | Folder with the node's key and database | `./kemloop-mailbox` |
| `--listen` | Address to listen on; can be repeated | `/ip4/0.0.0.0/udp/4100/quic-v1` |
| `--bootstrap` | Address of a node to join; can be repeated | none |
| `--lan` | Let devices on the same local network find this node, and join other nodes there | off |
| `--outside` | Let nodes and devices in other homes reach this node through a public bridge. The bridge sees your IP address; they do not | off |
| `--public` | With `--outside`: offer the node to the global Kemloop network, for anyone to use | off |
| `--max-gb` | Disk space for messages, in GB; a quarter more is kept for keys and inboxes | 4 |
| `--relay` | Bridge to use instead of the public ones; can be repeated | public bridges of iroh |
| `--directory` | Service where nodes publish which bridge they use | the one of iroh |
| `--stats` | Print what the stopped node's store holds, and exit | |

Set the environment variable `RUST_LOG` to `debug` to see more detail.

## Files to keep

| File | What it is |
|---|---|
| `node.key` | The node's identity. If you delete it, the node's address changes |
| `mailbox.redb` | The encrypted pieces, one-time keys and inboxes |

## Watch several nodes on Windows

A test package starts three nodes and shows what each one does as it happens. Downloading it requires a GitHub account. Follow the [local test guide](https://github.com/kemloop/kemloop/blob/main/docs/local-test.md).

## Try everything on one computer

This script starts three nodes, creates two accounts and sends a file between them. It works on Linux and macOS:

```sh
scripts/local-demo.sh
```
