# kemloop-cli

Command-line tool. Binary name: `kemloop`.

Phase 0 ships the file-encryption commands, a port of the original encryption tool onto [`pq-crypto`](../pq-crypto/). Identity, send, collect and node commands come in phase 1 (see [PLAN.md](../../PLAN.md)).

> Pre-alpha and not audited. Do not protect real data with it yet.

```sh
cargo run -p kemloop-cli -- keygen alice          # writes alice.sk (mode 0600) and alice.pk, prints the fingerprint
cargo run -p kemloop-cli -- fingerprint alice.pk  # SHA3-256 of the public key, to compare out of band
cargo run -p kemloop-cli -- encrypt --to alice.pk photo.jpg photo.jpg.klpe
cargo run -p kemloop-cli -- decrypt --key alice.sk photo.jpg.klpe photo.jpg
```

Use `-` as the input or output path for standard input or output.

Formats: the `.pk`, `.sk` and envelope layouts are defined in [spec/02-envelope.md](../../spec/02-envelope.md). The `.sk` file holds the 64-byte ML-KEM seed **unencrypted**; passphrase protection arrives with the `recovery` crate.

Limits: the whole file is held in memory and must be smaller than 64 GiB (the AES-GCM limit for one message). A streaming, chunked suite is planned for large files.
