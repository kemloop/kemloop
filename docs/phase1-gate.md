# Phase 1 gate

The gate of phase 1 ([milestones](milestones.md), issue #28) asks for one thing: a file travels from A to B through 5 nodes, survives 2 nodes going down, is deleted on collection, and the attestation lands on the chain; and the formal model finds no attacks on confidentiality or authenticity.

It is checked by one script, run in CI on every pull request (job **Phase 1 gate (end to end)**):

```sh
nix develop -c scripts/phase1-gate.sh            # everything, about 5 minutes
SKIP_MODELS=1 scripts/phase1-gate.sh             # without the formal models (CI runs them in their own job)
```

## What the script does

| Step | How | Check |
|---|---|---|
| 1. Start a chain | `chain/scripts/localnet.sh`: 4 `kemloopd` validators on one machine | Blocks are produced and signed with ML-DSA-65 (`cometbft/PubKeyMlDsa65`) |
| 2. Start 5 mailbox nodes | `scripts/local-demo.sh` with `NODES=5` | All five answer |
| 3. Send a 1 MiB random file from Alice to Bob | `kemloop send` | Code parameters for 5 nodes: `k = 12, n = 20`; the 20 fragments are spread over all 5 nodes (4 each) |
| 4. Stop 2 nodes | `DOWN=2`: nodes 4 and 5 stop (SIGTERM) | — |
| 5. Bob collects | `kemloop collect` through the 3 remaining nodes | The file is rebuilt from 12 fragments and is byte-for-byte identical; Bob's one-time receive key is deleted; the 3 live nodes confirm the deletion |
| 6. Look inside every store | `kemloop-mailbox --stats` on each data directory | Nodes 1–3: 0 fragments and 1 tombstone (the packet cannot be stored again). Nodes 4–5: still 4 fragments each (see below) |
| 7. Attestation on chain | Bob's Kemloop identity is imported into the chain keyring from the same seed (same `kem1…` address), registered in `x/identity`; node 0 relays Bob's `collected` attestation to `x/attestations` | The chain verifies and stores it; a second copy is refused |
| 8. Formal models | `formal/check.sh` | All 8 Tamarin lemmas verified (secrecy, forward secrecy, sender authenticity, no replay, attestation authenticity, and two attack lemmas showing each assumption is needed); Quint: no invariant violation in 10 000 random traces, witnesses reached |

The script prints `PHASE 1 GATE: PASSED` at the end, or stops at the first failure.

## Result

First passed on 2026-12-14 (local run and CI). Excerpt of the local run:

```text
sent: 20 fragments on 5 nodes
  size:          1049687 bytes, k = 12, n = 20
stopped 2 of 5 nodes (nodes 4..5)
collected 1048576 bytes from kem19rwetzfr8h5ln3kfj9rn3kgk8q2ktz4jh9ujyt; 3 nodes deleted their fragments
OK: the received file is identical to the original
node 1 (up):   {"packets":0,"fragments":0,"bytes":0,"tombstones":1}
node 2 (up):   {"packets":0,"fragments":0,"bytes":0,"tombstones":1}
node 3 (up):   {"packets":0,"fragments":0,"bytes":0,"tombstones":1}
node 4 (down): {"packets":1,"fragments":4,"bytes":353120,"tombstones":0}
node 5 (down): {"packets":1,"fragments":4,"bytes":352928,"tombstones":0}
chain address of Bob: kem160prr8869am8e567s2r6t6jyaah8aqaqjkkd3k; signer in his attestation: kem160prr8869am8e567s2r6t6jyaah8aqaqjkkd3k
attestation recorded: kind 1 (collected), subject = packet id 0099cdde…d721, signer = Bob
a second copy is refused: attestation already recorded
PHASE 1 GATE: PASSED
```

Writing the gate found one bug, fixed in the same change: with 3 nodes, Bob needed fragments from only 2 of them, and the third never heard of the collection. The client now looks up every holder after rebuilding the packet (`crates/mailbox-node/tests/network.rs`, `collection_reaches_nodes_not_fetched_from`). `scripts/local-demo.sh` checks every store for this reason.

## What the gate does not show yet

- **Nodes that were down at collection keep their fragments until the receipt expires** (at most 72 hours). They never receive Bob's confirmation. The fragments are useless to anyone: they are encrypted to a receive key that Bob deleted when he opened the file (forward secrecy, proven in Tamarin). The Quint model covers this case ("laggard" nodes, deletion at expiry). From phase 4, nodes will also learn collections from the chain (`x/attestations`) and delete earlier; see the open points of [spec/05](../spec/05-mailbox-protocol.md).
- Everything runs on one machine. Real networks (latency, NAT, many operators) are phase 2 (public testnet, Shadow simulations).
- The chain stores the attestation; nothing pays the nodes yet (phase 4, `x/mailbox`).
