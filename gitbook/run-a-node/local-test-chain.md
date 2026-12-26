---
description: "Run the Kemloop chain (kemloopd) on one computer with four ML-DSA-65 validators and record a real delivery on it, for developers."
---

# Run a local Kemloop test chain

The Kemloop [chain](../how-it-works/chain.md) is a prototype that runs only as a local network. This page is for developers who want to try it. The app does not need it.

{% hint style="info" %}
The tokens on a local chain are test placeholders without any value.
{% endhint %}

## Requirements

[Nix](https://nixos.org/download) with flakes enabled, on Linux or macOS. It provides the exact versions of every tool.

## Start four validators

From the root of the repository:

```sh
nix develop -c chain/scripts/localnet.sh
```

The script:

1. builds the node program, `kemloopd`;
2. starts four validators that sign with ML-DSA-65;
3. sends a file from Alice to Bob through three mailbox nodes;
4. registers Bob's identity on the chain;
5. records Bob's proof of collection, and checks that a second copy is refused.

| Setting | Effect |
|---|---|
| `KEEP=1` | Leaves the chain running, with its RPC at `localhost:26657` |
| `SKIP_DEMO=1` | Skips the file delivery |

For example: `KEEP=1 nix develop -c chain/scripts/localnet.sh`.

## Learn more

The [chain README](https://github.com/kemloop/kemloop/blob/main/chain/README.md) lists the modules, commands and tests. The [deployment runbook](https://github.com/kemloop/kemloop/blob/main/docs/chain-deployment.md) covers public networks.
