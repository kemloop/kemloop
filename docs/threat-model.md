# Threat model (draft)

Initial version. To be completed in phase 1, component by component.

## Assets

| Asset | Required property |
|---|---|
| Message and file content | Confidentiality and integrity, including against future quantum computers ("harvest now, decrypt later") |
| User private keys | Never leave the device unencrypted |
| Funds | Only the owner can move them |
| A contact's identity | Detect impersonation and key changes |
| Chain ledger | Integrity and finality |
| Published binaries | Match the source code exactly |

## Adversaries

| Adversary | Capability | Main defense |
|---|---|---|
| Network observer (today or with a future quantum computer) | Captures all traffic | End-to-end ML-KEM-768 + AES-256-GCM; QUIC channel with X25519MLKEM768 |
| Malicious mailbox node | Copies fragments, does not delete, does not respond | Encryption (not deletion) protects content; proofs of retention; bond with slashing |
| Malicious validators (fewer than 1/3) | Try to rewrite or censor | CometBFT BFT consensus |
| Spammer | Creates accounts and sends in bulk | First-contact deposit, limits for new accounts, Roots |
| Bot farm | Bots vouch for each other | Gravity over the graph: isolated islands barely count |
| Social engineering scammer | Deceives victims or guardians | Payment warnings, limits, cancellable delays in recovery |
| Phone theft or loss | Physical access | Keys protected by the device enclave and local biometrics; revocation from another device |
| Supply-chain attacker | Injects code into dependencies or binaries | Reproducible builds, 3-of-5 signatures, `cargo-deny`, two-person review |
| Faulty cryptographic implementation | Bugs or timing leaks | NIST vectors, cross-testing, crypto agility, audit |
| Address collision searcher (with a quantum computer) | Finds two key pairs with the same 20-byte address (about 2^80 work) | Cannot take over an existing account (needs a preimage, about 2^160 work for SHA-256 even with Grover); revisit when the chain allows longer addresses (ADR 0007) |
| False node on the same Wi-Fi | Answers local searches (spec/05 §8) so that devices use it | It sees only encrypted envelopes, as any node does, and the accounts that ask it for their inbox. It can refuse to deliver or drop messages; other nodes on the network limit that |
| Operator of a public bridge (ADR 0014, 0016) | Sees the IP addresses, peer ids, times and amounts of traffic of the nodes and devices that use it, which is everyone outside their own network; can cut the connection | It carries traffic encrypted between the two ends (X25519MLKEM768), with messages end-to-end encrypted inside, and sees no account addresses. The user reads it before creating the account and can turn it off. Bridges of several operators are open decision 17 |
| Stranger's node in the open network (ADR 0016) | Offers itself as an entry; carries fragments, keys and inboxes of people it does not know | Sees no contents or IP addresses. From the version after app 0.9.0 it does not store who writes to whom (ADR 0028), but it sees which accounts have keys on it, which got a first contact, and, while a device is connected, the inboxes that it asks for. With earlier versions it sees sender and recipient. Can drop messages, which copies on other nodes limit. A device never connects directly to an address that it tells |
| Member of a group | Derives the inboxes of the others in that group: sees when they collect, or deletes a message before they read it | Accepted: members already see each other's messages. They cannot do it in other conversations. Who is removed cannot follow the later inboxes (ADR 0028) |
| Node that pretends to be of an earlier version | Makes devices deliver with signed receipts, which name both people | Devices use other nodes first. The fallback ends when earlier versions are no longer in use (ADR 0028) |
| Someone who takes all the one-time keys of an account | Leaves it without keys, so that nobody can write to it | Nodes then give out a last-resort key, which is never used up (ADR 0022). Messages that use it have a weaker outer layer; MLS still protects their content |
| Flood of the open network | Fills the entry slots with false entries, or the disk of a node with messages | Slots change every hour, entries are signed by the node they name, and devices remember nodes. Nodes limit space, connections and requests. Many identities still get around it until the anti-spam deposit (phase 4) |
| Whoever keeps the test chain (ADR 0017) | Stops it, deletes it, or refuses payments; answers with a false one | Coins have no value. Cannot spend from the wallets of others. The app stays on the first chain it finds and asks before using another |
| Someone who reports many nodes on the test chain | Collects a reward for each wallet without having nodes | **Not prevented**, only limited: the fund releases at most 0.1 % per period. Proofs of retention are needed before coins have value (`x/mailbox`) |
| Observer of the chain | Reads all payments; relates wallets that pay each other, and learns which wallets collect rewards | Wallets are separate from chat accounts and carry no IP address. The app warns about moving coins between one's own wallets |
| A contact, or someone with a node's peer id | Learns when that node is on, and which bridge it uses, which hints at its region | IP addresses are not shown (ADR 0016) |
| Active attacker impersonating a mailbox node (with a future quantum computer) | Forges the classical Ed25519 transport identity of a node | Gains nothing stored: fragments, receipts and attestations are end-to-end encrypted or ML-DSA-signed; worst case is denial of service. Binding node ids to ML-DSA keys is planned (spec/05 §6) |
| Payer who sends money to locate someone (planned payments) | Watches how the device of the receiver reacts; may run the node it asks | The receiver's device takes no part in a payment and never answers by itself; it asks for its balance only through the bridge, at its own times ([PRP-0003](proposals/PRP-0003-metadata-privacy.md) §5) |
| Signature replay across object types | Reuses a valid signature from one kind of object as another | One FIPS 204 context string per object type (spec/01 §4) |

## Checked by the formal models

[formal/](../formal/README.md) proves, for send and collect against an attacker who controls the network, the mailbox nodes and the chain's inputs: the file stays secret unless the recipient's receive key is stolen before collection (stealing the device afterwards reveals nothing); a file accepted as coming from Alice was sent by Alice, unless her identity key was stolen; a packet is accepted once; a collected attestation on chain means the recipient really collected, unless the recipient's identity key was stolen. For sealed delivery it proves that only the people in a conversation can deliver into it, that only the recipient can delete a packet, and that someone who sees everything the nodes get cannot tell who writes to whom; connections, times and sizes are not modelled. The primitives are taken as ideal. The Quint model checks that nodes delete data at expiry and on collection and that packets stay available with the promised number of failed nodes.

## Out of scope (declared limits)

- Metadata, in part. The bridge sees IP addresses. Nodes see when and how much is sent, and the limits listed in [ADR 0028](adr/0028-sealed-delivery.md); up to app 0.9.0 they also see who sends to whom. What comes next, and what will stay visible, is in [PRP-0003](proposals/PRP-0003-metadata-privacy.md).
- Whatever the recipient stores in plaintext on their device.
- A device compromised by malware.
- Simultaneous loss of every device, the recovery passphrase and the guardians.
