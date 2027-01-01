# formal/ — formal models

Machine-checked models of the protocol. They catch design mistakes that tests cannot, because they consider every possible behaviour of an attacker (Tamarin) or every interleaving of events (Quint).

Run everything (needs the Nix dev shell, which has `tamarin-prover` and `quint`):

```sh
nix develop -c formal/check.sh
```

CI runs the same script in the `models` job and fails if a lemma is not proven or an invariant breaks.

## `tamarin/send_collect.spthy` — send and collect (Tamarin 1.12)

Models identities and addresses (spec/01), one-time receive keys, the envelope (spec/02), the receipt (spec/03), collection, the collected attestation (spec/04) and its acceptance by `x/attestations`. The adversary controls the whole network, including the mailbox nodes and the chain's inputs, and may steal any identity key at any time and any receive key before it is used.

| Lemma | What it proves | Result |
|---|---|---|
| `executable` | Alice can send, Bob can collect, and the attestation lands on chain, with no key stolen (the model is not empty) | verified |
| `file_secrecy` | The file stays secret unless Bob's receive key is stolen. Alice's and Bob's identity keys, the mailbox nodes and the chain cannot reveal it | verified |
| `forward_secrecy` | Stealing Bob's device after he collected (identity key and all remaining keys) reveals nothing: only a theft of that receive key before collection does | verified |
| `sender_authenticity` | If Bob accepts a file as coming from Alice, Alice sent exactly that file to Bob, unless Alice's identity key was stolen | verified |
| `no_replay` | Bob accepts a packet at most once | verified |
| `attestation_authenticity` | A collected attestation on chain means Bob really collected that packet with that receipt, unless Bob's identity key was stolen | verified |
| `attack_with_stolen_receive_key` | With a stolen receive key the adversary does read the file (the secrecy condition is needed) | attack found, as expected |
| `attack_with_stolen_identity_key` | With Bob's stolen identity key the adversary can put a false attestation on chain (the condition is needed) | attack found, as expected |

All lemmas are proven automatically in a few seconds.

Abstractions (what the model does **not** prove):
- ML-KEM-768 is modelled as public-key encryption of a fresh secret, AES-256-GCM as perfect authenticated encryption, ML-DSA-65 as an unforgeable signature. The model trusts the primitives and checks how they are combined.
- Reed-Solomon fragments are left out: they only split the envelope, which the adversary sees whole anyway. Availability is the Quint model's job.
- Receive keys are learned authentically from `x/identity`; how the chain itself reaches agreement is CometBFT's job.
- Deleting a used receive key is modelled by two restrictions (single use, no theft after use); `crates/client-core` implements it by deleting the key file after a successful collection.
- Who talks to whom is in the next models. When, how much and from which connection is not modelled; see the threat model.

## `tamarin/sealed_delivery.spthy` — sealed delivery

Models the notices, envelopes and claims of spec/05 §12, for messages of a conversation and for first contacts. Nothing in them is signed, so these lemmas say what protects them. The adversary controls the network and the nodes, and may steal the secret of a conversation or a receive key.

| Lemma | What it proves | Result |
|---|---|---|
| `executable`, `executable_first` | A message and a first contact can be sent, collected and deleted | verified |
| `message_secrecy`, `first_contact_secrecy` | The content stays secret unless that secret, or that receive key, is stolen | verified |
| `only_members_deliver` | What is collected from the inbox of a conversation was sent by someone with its secret, and its notice was not changed | verified |
| `only_the_recipient_deletes`, `…_a_first_contact` | An honest node deletes a packet only after the recipient collected it, unless the secret or the receive key is stolen | verified |
| `attack_with_a_stolen_secret` | With the secret, the adversary can delete a packet (the condition is needed) | attack found, as expected |

`claims_shown` only helps the prover. MLS is not modelled: that only members have the secret is taken from it, and the content of a message has the further protection of MLS.

## `tamarin/sealed_who.spthy` — who writes to whom

Two worlds: in one Alice writes to Bob, in the other Carol writes to Dave. The adversary sees everything that the nodes get, and has the identity keys of the four. Tamarin checks whether it can tell the worlds apart (observational equivalence).

| Part | Result |
|---|---|
| Messages of a conversation, any number and on any day | The worlds cannot be told apart |
| First contacts, with the same recipient | The worlds cannot be told apart: the sender is hidden |
| The same messages with the signed receipts of app 0.9.0 and earlier | They can, as expected |

What it does **not** prove: nothing about connections, IP addresses, times, sizes, the one-time keys published under an address, or the signed query of an account. Someone who sees those may still find out (spec/05 §12.7).

## `quint/mailbox.qnt` — mailbox life cycle (Quint 0.33)

A state machine of five mailbox nodes and two packets: send (fragments stored on the nodes that are up, with the code parameters for that many nodes), collect, late deletion by a node that was down, an attempt to store a collected packet again, nodes going down and coming back, and time passing.

| Invariant | Meaning |
|---|---|
| `noDataAfterExpiry` | No node holds a fragment at or after `expires_at` |
| `retentionBounded` | Retention never exceeds 72 h and `expires_at > created_at` |
| `tombstoneMeansDeleted` | A node that saw the collection holds no fragment of the packet |
| `collectedOnlyOnLaggards` | After collection, fragments remain only on nodes that missed it (they were down), until they catch up or the packet expires |
| `availability` | A packet that is neither collected nor expired can be rebuilt as long as no more of its nodes are down than its parameters allow |

`safety` is all five. Tests: the code parameters survive the promised failures for 1 to 32 nodes; on five nodes they are 12 of 20, four per node, two failures (the phase 1 gate); the gate scenario (send, two nodes down, collect, deletion, refused re-store, expiry); expiry; and the acceptance rules. The simulator runs 10 000 random traces of 40 steps and also checks that it reaches collections, laggard nodes and failures, so the invariants are not checked only on trivial traces.

The simulator samples traces; it does not explore every state. Exhaustive checking with Apalache (`quint verify`) is planned once the model includes payments (phase 4).
