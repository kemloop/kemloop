# Verifying Kemloop releases

Only test versions of the app have been published. The SHA-256 of each file and the Android certificate are in its [release](https://github.com/kemloop/kemloop/releases), and [Verify a download](gitbook/security/verify-downloads.md) explains how to check them. They are not signed with the release keys below.

For the first stable release and every later one, this file will list:

| Version | Artifact | SHA-256 | Signatures (3 of 5 required) | On-chain attestation |
|---|---|---|---|---|
| — | — | — | — | — |

## How to verify

1. Download the artifact from GitHub Releases or kemloop.com.
2. Compute its digest: `sha256sum <file>` and compare it with the table above.
3. Verify the SLH-DSA signatures with the public keys in [release-keys/](release-keys/) (tool to be provided in `crates/cli`).
4. Android only: check the signing certificate with `apksigner verify --print-certs <file>.apk` against the fingerprint published here.
5. Advanced: rebuild from the tagged commit with `nix build .#kemloop-cli` and compare digests. See [docs/reproducible-builds.md](docs/reproducible-builds.md).
