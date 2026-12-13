# Reproducible builds

Anyone must be able to check that a published binary was built from the published source, without trusting the maintainers (see [architecture.md](architecture.md)). Phase 0 sets this up for the command-line tool; the mailbox node, the chain and the app follow the same pattern in later phases.

## What pins what

| Pinned item | Where | How to change it |
|---|---|---|
| Rust compiler (exact release) | `rust-toolchain.toml` | Pull request that also updates `CHANGELOG.md` |
| Rust dependencies (exact versions and checksums) | `Cargo.lock` | `cargo update` in a pull request; Dependabot opens these weekly |
| Nix packages and the Rust overlay (exact commits and content hashes) | `flake.lock` | `nix flake update` in a pull request |
| GitHub Actions (exact commit SHAs) | `.github/workflows/*.yml` | Dependabot |

`rust-overlay` reads `rust-toolchain.toml`, so Nix, rustup and CI all use the same compiler.

The release profile in `Cargo.toml` (`codegen-units = 1`, symbols stripped) and Nix's sandbox (fixed paths, fixed timestamps, no network) remove the usual sources of nondeterminism.

## Build it yourself

```sh
nix build .#kemloop-cli      # result/bin/kemloop
sha256sum result/bin/kemloop
nix build .#kemloopd -o result-kemloopd   # the chain node
sha256sum result-kemloopd/bin/kemloopd
```

`kemloopd` is a Go program built with `buildGoModule` (`-trimpath`, stripped). Its Go dependencies are fetched once and pinned by `vendorHash` in `flake.nix`; when `chain/go.sum` changes, set `vendorHash = pkgs.lib.fakeHash`, run `nix build .#kemloopd`, and copy the hash it prints.

## Check that the build is deterministic

```sh
nix build .#kemloop-cli
nix build .#kemloop-cli --rebuild   # builds again and fails if any byte differs
nix build .#kemloopd --rebuild
```

CI runs exactly this in the `nix` job on every pull request and prints the binary's SHA-256 in the job summary. Two independent people rebuilding and comparing digests is a phase 5 gate.

Verified on 2026-12-13: `nix build --rebuild` of `kemloop-cli` and of `kemloopd` on x86_64-linux produced bit-identical binaries.

## Without Nix

`cargo build --release --locked -p kemloop-cli` with the toolchain from `rust-toolchain.toml` gives a working binary, but its digest may differ from the Nix build (different linker and system libraries). Only Nix builds are compared for verification.
