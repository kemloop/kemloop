# Glossary

| Term | Meaning |
|---|---|
| **Attestation** | Signed record that a delivery or collection happened: digest, sender, recipient and date. Never content |
| **Control gate** | A criterion that must be met to move from one phase to the next |
| **Crypto agility** | Every message declares its algorithm version so algorithms can be replaced without rebuilding the network |
| **Digest** | Hash of some data (SHA3-256 in the protocol) |
| **First-contact deposit** | Amount locked when messaging someone new; returned if not blocked, lost if blocked |
| **Full node** | Stores and verifies the whole chain |
| **Gravity** | Roots signal that gives more weight to links with well-reputed accounts (personalized PageRank) |
| **Light node** | The client on a phone: verifies without storing the full chain |
| **Mailbox** | Temporary place where nodes hold the encrypted fragments of a packet until the recipient collects it or it expires (72 h by default) |
| **Mailbox node** | Holds encrypted fragments and is paid for holding them |
| **Mini node** | Proposed: a phone that keeps extra encrypted copies of vault files while charging on Wi-Fi (PRP-0002) |
| **Metadata** | Data about a message or payment that is not its content: who, with whom, when, how much and from where (PRP-0003) |
| **ML-DSA-65** | Post-quantum digital signature, NIST standard FIPS 204 |
| **ML-KEM-768** | Post-quantum key encapsulation, NIST standard FIPS 203 |
| **MLS** | Messaging Layer Security (RFC 9420): encrypted conversation protocol for 1:1 chats and groups |
| **Proof of retention** | Answer to a random challenge proving that a node still holds a fragment |
| **PRP** | Protocol improvement proposal (like Bitcoin BIPs), in `docs/proposals/` |
| **Receive-key batch** | One-time ML-KEM keys published by the recipient; each delivery uses one, which is deleted once opened |
| **Reed-Solomon** | Erasure code: a packet can be rebuilt even if some fragments are missing |
| **Roots** | Reputation system computed on the phone from vouches, conversations and blocks; only the level is published |
| **Secure zone** | Closed group of an organization that only accounts with its credential can join |
| **SLH-DSA** | Hash-based post-quantum signature, NIST standard FIPS 205; used for long-lived items (releases, genesis) |
| **Vouch** | ML-DSA signature by one person over another's identity, made face to face with a QR code |
| **Wallet** | Planned: a key that holds money, apart from the chat account. A person can have several (PRP-0003 §5) |
| **X25519MLKEM768** | Hybrid (classical + post-quantum) key exchange for the node-to-node channel |
