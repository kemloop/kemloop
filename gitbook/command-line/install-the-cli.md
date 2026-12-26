---
description: "Build the kemloop command-line tool from source on Linux, macOS or Windows, create an account and learn where its files are kept."
---

# Install the kemloop command-line tool

`kemloop` is the command-line version of Kemloop. It has features that the app does not have yet: file encryption, file delivery, group chats, linked devices and account recovery.

{% hint style="warning" %}
The tool is a test version without an independent audit. It stores secret keys **unencrypted** in files that only your user can read.
{% endhint %}

## Build it

You need [Git](https://git-scm.com/downloads), [Rust](https://rustup.rs) and a C compiler.

```sh
git clone https://github.com/kemloop/kemloop.git
cd kemloop
cargo install --path crates/cli --locked
kemloop --version
```

With [Nix](https://nixos.org/download), `nix build .#kemloop-cli` makes a [reproducible build](../security/verify-downloads.md) at `result/bin/kemloop`.

## Create an account

```sh
kemloop identity new     # creates the account and prints its kem1… address
kemloop identity show    # address and fingerprint
```

File encryption alone does not need an account.

## Where the account is kept

The account is a folder: `~/.kemloop` by default. Choose another with `--home <folder>` or the `KEMLOOP_HOME` variable. This also lets you try several accounts on one computer:

```sh
kemloop --home ./alice identity new
kemloop --home ./bob identity new
```

## Commands

| Command | What it does | Guide |
|---|---|---|
| `keygen`, `encrypt`, `decrypt`, `fingerprint` | Encrypt files | [Encrypt a file](encrypt-files.md) |
| `identity`, `receive-key`, `send`, `collect`, `verify` | Deliver files through nodes | [Send and collect a file](send-files.md) |
| `chat` | Encrypted conversations | [Chat from the terminal](chat.md) |
| `device` | Several devices, one account | [Link several devices](link-devices.md) |
| `recovery` | Backups and recovery | [Back up and recover](account-recovery.md) |

Add `--help` to any command to see its options.
