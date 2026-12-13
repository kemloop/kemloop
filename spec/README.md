# spec/ — public protocol specification

The specification is published before the code so that independent implementations are possible. Planned chapters:

1. Identities and addresses (hash of the public key)
2. Packet format and algorithm-version header
3. Fragmentation, Merkle trees and receipts
4. Mailbox protocol: deposit, retention challenges, collection, expiry
5. Conversations (MLS with PQ suites)
6. Chain transactions
7. Anti-spam and Roots (only what is published: signed levels)
8. Recovery

`test-vectors/` holds vectors for every format and every algorithm.
