# release-keys/ — public release-signing keys

Public SLH-DSA keys of the release managers. A release is valid when it carries at least 3 of 5 valid signatures. Key additions, rotations and revocations are recorded in [docs/decision-log.md](../docs/decision-log.md). Test versions of the app are signed by one release manager, with the key in `app/rust/keys/update.klvk` ([ADR 0023](../docs/adr/0023-release-signing-outside-ci.md)). Private keys are generated and kept offline and are never committed.
