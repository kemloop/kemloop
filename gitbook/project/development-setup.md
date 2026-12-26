---
description: "Set up a Kemloop development environment with Nix or by hand, build the Rust, Go and Flutter parts, and run the same tests as CI."
---

# Kemloop development setup

## Get the code

```sh
git clone https://github.com/kemloop/kemloop.git
cd kemloop
```

## Tools

The simplest way is [Nix](https://nixos.org/download) with flakes enabled. It installs the exact version of each tool except Flutter:

```sh
nix develop
```

Without Nix, install [Rust](https://rustup.rs) for the core, Go 1.26.12 or later for the chain, and Flutter 3.50.3 for the app.

## Where things are

| Folder | Contents | Language |
|---|---|---|
| `crates/` | Cryptography, packets, node, client, chats, recovery, command line | Rust |
| `app/` | Android and Windows app | Flutter |
| `chain/` | The chain, `kemloopd` | Go |
| `spec/` | Protocol specification and test vectors | Markdown, JSON |
| `formal/`, `sim/` | Formal models and simulations | Tamarin, Quint, Python |
| `docs/` | Decisions, plans and runbooks | Markdown |
| `gitbook/` | This documentation site | Markdown |

## Build and test

{% tabs %}
{% tab title="Rust core" %}
```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test
```
{% endtab %}

{% tab title="App" %}
```sh
cd app
flutter pub get
flutter analyze
flutter test
```
{% endtab %}

{% tab title="Chain" %}
```sh
cd chain
go test ./...
go vet ./...
```
{% endtab %}
{% endtabs %}

## See it working

| Script | What it shows |
|---|---|
| `scripts/local-demo.sh` | A file sent through three nodes |
| `scripts/chat-demo.sh` | A group chat, a removed member and a linked device |
| `scripts/recovery-demo.sh` | The three recovery methods |
| `scripts/phase1-gate.sh` | The complete flow with the chain (needs Nix) |

## More detail

Each component has its own README: [app](https://github.com/kemloop/kemloop/blob/main/app/README.md), [chain](https://github.com/kemloop/kemloop/blob/main/chain/README.md), [node](https://github.com/kemloop/kemloop/blob/main/crates/mailbox-node/README.md), [client](https://github.com/kemloop/kemloop/blob/main/crates/client-core/README.md) and [command line](https://github.com/kemloop/kemloop/blob/main/crates/cli/README.md).
