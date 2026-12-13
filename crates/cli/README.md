# kemloop-cli

Command-line tool. Binary name: `kemloop`.

> Pre-alpha and not audited. Do not protect real data with it yet.

## File encryption (phase 0)

A port of the original encryption tool onto [`pq-crypto`](../pq-crypto/).

```sh
kemloop keygen alice          # writes alice.sk (mode 0600) and alice.pk, prints the fingerprint
kemloop fingerprint alice.pk  # SHA3-256 of the public key, to compare out of band
kemloop encrypt --to alice.pk photo.jpg photo.jpg.klpe
kemloop decrypt --key alice.sk photo.jpg.klpe photo.jpg
```

Use `-` as the input or output path for standard input or output. Formats: [spec/02-envelope.md](../../spec/02-envelope.md).

## Accounts, sending and collecting (phase 1)

An account lives in a directory: `--home DIR`, or `$KEMLOOP_HOME`, or `~/.kemloop` (layout in [`client-core`](../client-core/)).

```sh
kemloop identity new                       # creates the ML-DSA-65 identity, prints the address (kem1…)
kemloop identity show                      # address and fingerprint, to compare in person
kemloop identity export me.klvk            # identity public key

# The recipient creates a one-time receive key and gives the .pk file to the sender:
kemloop receive-key bob-receive.pk

# The sender encrypts, fragments and stores the file on mailbox nodes:
kemloop send --to kem1… --key bob-receive.pk --node /ip4/…/udp/4100/quic-v1/p2p/12D3Koo… \
             --receipt packet.klrc photo.jpg

# The recipient collects it with the receipt; nodes delete the fragments afterwards:
kemloop collect packet.klrc --node /ip4/…/p2p/12D3Koo… --out photo.jpg

# Check any Kemloop object (receipt, attestation, fragment, key):
kemloop verify packet.klrc
```

In phase 1 the receipt goes from sender to recipient by hand (any channel; it holds no content). With the chain it will be published there.

[`scripts/local-demo.sh`](../../scripts/local-demo.sh) runs the whole flow on one machine: three mailbox nodes, two accounts, one file.

## Limits

- Secret keys are stored **unencrypted** (file mode 0600). Passphrase protection arrives with the `recovery` crate.
- Whole files are held in memory; single packets are limited to 64 MiB (streaming suite planned).
