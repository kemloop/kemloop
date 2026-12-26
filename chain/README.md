# chain/ — the Kemloop chain (`kemloopd`)

A **Cosmos SDK v0.55.2** application on **CometBFT v0.40** ([ADR 0001](../docs/adr/0001-chain-cosmos-sdk.md)). Accounts and validators use **ML-DSA-65** keys, and account addresses are the same `kem1…` addresses as in the Kemloop app ([ADR 0007](../docs/adr/0007-addresses.md)). The chain holds identities, attestations and, later, payments. It never holds messages or files: those go through the mailbox nodes ([spec/05](../spec/05-mailbox-protocol.md)).

Status: **phase 1 prototype**. It runs as a local network only. Nothing here is a token with value.

## Layout

| Path | What it is |
|---|---|
| `app/` | The application: which modules exist, in which order they run, genesis and export. Started from the SDK's `simapp` v0.55.2 and trimmed |
| `app/config.go` | Address prefixes (`kem`, `kemvaloper`, `kemvalcons`) and the staking denomination (`utkem`) |
| `cmd/kemloopd/` | The `kemloopd` command (node, keys, transactions, queries, local testnets) |
| `x/identity/` | Module: address → ML-DSA-65 key and published ML-KEM-768 receive keys ([README](x/identity/README.md)) |
| `x/attestations/` | Module: verified KLAT attestations and Merkle roots of attestation batches ([README](x/attestations/README.md)) |
| `x/rewards/` | Module: pays nodes from a fixed fund; only on the test chain of the app ([README](x/rewards/README.md)) |
| `x/antispam`, `x/credentials`, `x/roots`, `x/mailbox` | Placeholders for phases 3 and 4 |
| `proto/kemloop/…` | Protobuf definitions of the modules' messages, state and queries |
| `internal/vectors/` | Loads `spec/test-vectors` so Go tests check the same bytes as the Rust crates |
| `scripts/protocgen.sh` | Regenerates the `*.pb.go` files from `proto/` |
| `scripts/localnet.sh` | Starts 4 validators and runs the end-to-end check |
| `scripts/scan.py` | Writes the public summary that kemloop.com/scan shows ([ADR 0015](../docs/adr/0015-network-explorer.md)) |

## Modules

| Module | What it stores | Phase |
|---|---|---|
| auth, bank, staking, slashing, distribution, mint, gov, consensus, evidence, upgrade, genutil | Standard SDK modules: accounts, balances, proof of stake, governance, upgrades | 1 |
| `x/identity` | Address, ML-DSA-65 verifying key, published receive keys, revocation | 1 (rotation and devices in 3) |
| `x/attestations` | Verified attestations (collected, expired, release) and batch roots | 1 |
| `x/rewards` | Fund, price, nodes that reported in the period, what each wallet received | Test chain (ADR 0017) |
| `x/mailbox` | Payment locked per delivery, node bonds, payouts against proofs of retention, slashing | 4 |
| `x/antispam` | First-contact deposit, green/yellow/red levels | 3 |
| `x/credentials` | Digests and revocation of W3C VC 2.0 credentials | 3 |
| `x/roots` | Signed account level, vouches, recovery guardians | 3 |

Left out on purpose in phase 1: authz, feegrant, vesting, epochs, IBC (relayers cannot carry ML-DSA signatures yet), and a fee market (decided with the economics in phase 4). Each can be added later through a chain upgrade.

## Keys

- **Validators**: consensus keys are ML-DSA-65. Genesis sets `consensus.params.validator.pub_key_types = ["ml_dsa_65"]`, so no other key type can join.
- **Accounts**: `kemloopd keys add`, `kemloopd keys import-hex` and `kemloopd testnet` make ML-DSA-65 keys by default (the SDK's own default is secp256k1; `--key-type secp256k1` still works, for tests).
- **Your Kemloop identity is also your chain account.** The identity file `identity.klik` made by `kemloop identity new` is `"KLIK" ‖ 0x01 ‖ 0x0101 ‖ seed`, and the SDK's ML-DSA-65 key type builds the same key from the same 32-byte seed. So the chain account has the same `kem1…` address:

  ```sh
  SEED=$(tail -c 32 ~/.kemloop/identity.klik | od -An -v -tx1 | tr -d ' \n')
  kemloopd keys import-hex me "$SEED" --key-type ml_dsa_65
  kemloopd keys show me -a      # same address as `kemloop identity show`
  ```

  The seed is unencrypted in this command line and in the test keyring. Use this only on test networks until the recovery work of phase 3 adds a safe path.

## Build and test

Everything is in the Nix dev shell (`nix develop`), or install Go 1.26.12 or newer.

```sh
cd chain
go build -o build/kemloopd ./cmd/kemloopd    # or: nix build .#kemloopd (reproducible)
go test ./...                                # module tests + a 4-validator ML-DSA network
go vet ./...
scripts/govulncheck.sh                       # needs govulncheck; known exceptions in govulncheck-ignore.txt
```

The tests check, among other things, that:
- Go (`cloudflare/circl`) and Rust (`libcrux`) derive the same ML-DSA-65 key from the same seed, and the same address;
- the attestation in `spec/test-vectors/kemloop/packet-v1.json`, signed by the Rust code, verifies in Go, and any changed byte is refused;
- the receive keys in `envelope-v1.json` pass the FIPS 203 checks;
- identity and attestation rules hold (wrong key, duplicates, revocation, future time, governance-only parameters, genesis export and import).

## Run a local network

```sh
nix develop -c chain/scripts/localnet.sh
```

It builds `kemloopd`, creates 4 validators with ML-DSA-65 keys on one machine, waits for blocks, and then:
1. runs `scripts/local-demo.sh`: Alice sends a file to Bob through 3 mailbox nodes and Bob collects it;
2. imports Bob's Kemloop identity into the chain keyring and checks that its address is the signer in his attestation;
3. registers Bob's identity and receive key in `x/identity`;
4. submits Bob's "collected" attestation to `x/attestations` (relayed by another account), and checks that a second copy is refused.

`SKIP_DEMO=1` skips the Rust part (no cargo needed). `KEEP=1` leaves the chain running; its RPC is at `localhost:26657`. The runbook for testnets and mainnet is [docs/chain-deployment.md](../docs/chain-deployment.md).

Useful commands against the local network (add `--home <node>/kemloopd --keyring-backend test --chain-id kemloop-local-1`):

```sh
kemloopd tx identity register <verifying-key-hex> <receive-key-file>... --from <key>
kemloopd tx identity set-receive-keys <receive-key-file>... --from <key>
kemloopd tx identity revoke --from <key>
kemloopd q identity identity <kem1...>
kemloopd tx attestations submit <file.klat> --from <key>
kemloopd tx attestations submit-batch <root-hex> <count> --from <key>
kemloopd q attestations record <digest-hex>
kemloopd q attestations by-receipt <receipt-digest-hex>
kemloopd q attestations verify-inclusion <batch-id> <leaf-hex> <index> <sibling-hex>...
```

Byte arguments accept a file path, hex or base64.

## Run the test chain of the app

`kemloopd init-test-chain --home <dir>` makes a chain with one validator, 1,000,000,000 TKEM, 15 % of them in the reward fund, and no inflation. `kemloopd start --home <dir>` runs it. The Windows app does both by itself ([ADR 0017](../docs/adr/0017-test-chain-in-the-app.md)); `crates/payments` is the program that asks it things.

## Changing the protobuf files

Edit `proto/kemloop/<module>/v1/*.proto`, then:

```sh
go install github.com/cosmos/gogoproto/protoc-gen-gocosmos@v1.7.2
nix develop -c chain/scripts/protocgen.sh
```

The script uses `protoc` and takes the imported `.proto` files (`gogoproto`, `cosmos_proto`, `cosmos/msg`) from the Go module cache at the versions pinned in `go.mod`, so no extra registry is needed. Commit the regenerated `*.pb.go` files with the change.

## Placeholders

The chain ID `kemloop-local-1`, the denomination `utkem` (1 TKEM = 10^6 utkem) and all economic parameters are placeholders until the economics are decided ([open decisions](../docs/open-decisions.md)).
