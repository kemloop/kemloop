# packet

What a Kemloop delivery is made of, independent of how it travels.

| Module | What it does | Spec |
|---|---|---|
| `fragment` | Splits an envelope into `n` Reed-Solomon fragments (any `k` rebuild it), encodes fragments (`KLFR`), rebuilds and checks the envelope | [spec/03 §2](../../spec/03-packets-and-receipts.md) |
| `merkle` | BLAKE3 Merkle trees over 1 KiB blocks, with proofs | [spec/03 §2](../../spec/03-packets-and-receipts.md) |
| `receipt` | The sender's ML-DSA-65-signed receipt (`KLRC`) | [spec/03 §3](../../spec/03-packets-and-receipts.md) |
| `attestation` | Signed collected / expired / release attestations (`KLAT`) | [spec/04](../../spec/04-attestations.md) |
| `challenge` | Proofs of retention: a challenger who only knows the receipt checks that a node still holds a fragment | [spec/05 §4](../../spec/05-mailbox-protocol.md) |
| `directory` | One-time keys a device publishes for others to take (`KLPR`), signed inbox queries (`KLIQ`), and the check that a device speaks for its account | [spec/05 §7](../../spec/05-mailbox-protocol.md) |
| `sealed` | Sealed delivery: receipts, notices, queries and claims that name nobody, what the secret of a conversation derives, and padding | [spec/05 §12](../../spec/05-mailbox-protocol.md#12-sealed-delivery) |

```rust
use packet::{fragment, reassemble, FragmentParams};

let envelope = vec![42u8; 10_000];
let f = fragment(&envelope, FragmentParams::default())?; // k = 10, n = 16
// Any 10 of the 16 fragments are enough.
let back = reassemble(&f.fragments[6..], &f.packet_id, &f.fragment_root)?;
assert_eq!(back, envelope);
# Ok::<(), packet::Error>(())
```

Tests: unit tests in each module, and known-answer vectors in `spec/test-vectors/kemloop/packet-v1.json` (also checked from the spec alone by `spec/test-vectors/tools/check_packet.py`).

> **Not independently audited.**
