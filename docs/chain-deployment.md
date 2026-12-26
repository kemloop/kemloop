# Chain deployment runbook

Step-by-step deployment of the Kemloop chain, from a local network to mainnet. The chain is a Cosmos SDK v0.55 application (`kemloopd`) on CometBFT v0.40 with ML-DSA-65 keys ([ADR 0001](adr/0001-chain-cosmos-sdk.md)).

Conventions:
- **[V]** verified in the Cosmos SDK documentation on 2026-12-13 ([ML-DSA keys](https://docs.cosmos.network/sdk/latest/keys/enable-ml-dsa-keys), [post-quantum keys](https://docs.cosmos.network/sdk/latest/keys/post-quantum-keys)).
- **[A]** assumption, to be confirmed when the code exists.
- **[O]** open decision: token name, denomination and economic parameters are not decided. Placeholders: binary `kemloopd`, chain IDs `kemloop-local-1`, `kemloop-testnet-1`, `kemloop-1`, test denomination `utkem`, address prefix `kem`.

Every file produced by this runbook that is not secret (genesis, parameters, seed lists, checksums) is committed to `networks/<chain-id>/`.

---

## Stage 0 — Build the chain application (phase 1) — done

The application is in [`chain/`](../chain/README.md) (started from the SDK v0.55.2 `simapp` and trimmed):

1. Binary `kemloopd`; Bech32 prefix `kem`; denomination `utkem` **[O]** (`chain/app/config.go`).
2. Custom modules `x/identity` and `x/attestations` (phase 1); `antispam`, `credentials`, `roots` (phase 3) and `mailbox` (phase 4) are still placeholders.
3. ML-DSA-65 is the default key type of `kemloopd keys add`, `keys import-hex` and `testnet` **[V]**: the SDK's `hd.MlDsa65` key type, enabled in the default keyring.
4. Reproducible build: `nix build .#kemloopd`; CI builds it twice and fails if a byte differs, and publishes the SHA-256.
5. CI runs `go vet`, `go test ./...` (module tests and a 4-validator ML-DSA network) and `govulncheck ./...`.

Still open: `kemloopd version` prints an empty version until release tags exist (phase 2).

---

## Stage 1 — Local network (phase 1)

One command does it all on one machine:

```sh
nix develop -c chain/scripts/localnet.sh
```

What it does, step by step (to do by hand, follow the script):

1. Create 4 validators with ML-DSA consensus and account keys **[V]**:
   ```sh
   kemloopd testnet init-files --validator-count 4 --output-dir ./localnet \
     --chain-id kemloop-local-1 --keyring-backend test --single-host
   ```
   `--consensus-key-algo ml_dsa_65` and `--key-type ml_dsa_65` are the defaults of `kemloopd`.
2. Genesis has `consensus.params.validator.pub_key_types = ["ml_dsa_65"]` **[V]**.
3. Start each node: `kemloopd start --home ./localnet/node<i>/kemloopd`. With `--single-host`, node `i` serves RPC on port `26657 + i`.
4. Check the validators' key type **[V]**:
   ```sh
   curl -s localhost:26657/validators | jq -r '.result.validators[].pub_key.type'   # cometbft/PubKeyMlDsa65
   ```
5. End-to-end: send a file A → B through mailbox nodes (`scripts/local-demo.sh`), import B's identity seed into the chain keyring, register B in `x/identity`, submit B's "collected" attestation to `x/attestations`.

The same scenario with 5 mailbox nodes and 2 of them stopped is the [phase 1 gate](phase1-gate.md), done. Not made: a Docker Compose file (`testnet/localnet/`) for people who do not use Nix.

---

### The test chain of the app

The Windows app runs a chain of its own, with one validator and coins without value ([ADR 0017](adr/0017-test-chain-in-the-app.md)). To run the same one by hand:

```sh
kemloopd init-test-chain --home ./test-chain    # does nothing if it already exists
kemloopd start --home ./test-chain
```

Its data is in `%APPDATA%\Kemloop\Kemloop\chain`: `errors.json` has the errors, and `operator.seed` the key that gives test coins. Deleting the folder while the app is closed starts a new chain; the wallets ask before using it.

---

## Stage 2 — Public testnet

Not started. The project rents no servers; the first public test chain has one validator on a computer of the project ([milestones](milestones.md)). These steps are for a chain with several validators.

### 2.1 Prepare

1. Tag a release (`vX.Y.Z-testnet`), build reproducibly, get 3 of 5 SLH-DSA signatures, publish in GitHub Releases and `VERIFICATION.md`.
2. Provision servers with `infra/` (OpenTofu): 4 validators, 4 sentries, seeds, RPC, explorer, monitoring, relays, faucet ([infrastructure.md](infrastructure.md) §4).
3. Configure them with Ansible. Validators are not reachable from the internet; only their sentries are.

4. **Keep the RPC (26657), REST (1317) and gRPC (9090) ports closed to the internet.** `kemloopd testnet` turns REST on and listens on every address, which is only right for local tests: for a public node use `api.enable = false` and `laddr = "tcp://127.0.0.1:26657"`. The RPC gives the IP addresses of the peers. The explorer does not need them open ([ADR 0015](adr/0015-network-explorer.md)).
5. If REST ever has to be public, do not rely on a proxy that allows or blocks by HTTP method, and make it remove the `X-HTTP-Method-Override` header: `grpc-gateway` v1.16.0 lets that header change the method of a request (CVE-2026-37236, [GHSA-6gx8-r37x-4vw8](https://github.com/advisories/GHSA-6gx8-r37x-4vw8)). The v1 line, which the Cosmos SDK uses, has no fixed version **[V]** 2026-12-26. Check again on every SDK upgrade.

### 2.2 Create genesis

1. The genesis coordinator creates the base file:
   ```sh
   kemloopd init coordinator --chain-id kemloop-testnet-1 --consensus-key-algo ml_dsa_65
   ```
2. Set parameters in `genesis.json` and commit them to `networks/kemloop-testnet-1/params.md` with a rationale for each value:
   - `consensus.params.validator.pub_key_types = ["ml_dsa_65"]` **[V]**
   - Block size and gas limits sized for ~3.3 KB signatures
   - Staking: unbonding time, max validators (start with 4, room for 21–50)
   - Slashing: downtime window and penalties
   - Governance: deposit, voting period (short on testnet)
   - Custom modules: mailbox retention 72 h, anti-spam parameters (phase 3+)
3. Each validator operator, on their own validator machine:
   ```sh
   kemloopd init <moniker> --chain-id kemloop-testnet-1 --consensus-key-algo ml_dsa_65
   kemloopd keys add <operator-key>        # ML-DSA-65 by default [V]
   ```
4. The coordinator adds genesis accounts (test tokens) for validators, faucet and community testers, and publishes the draft genesis.
5. Each validator creates and submits a genesis transaction (`gentx`) by pull request to `networks/kemloop-testnet-1/gentx/`.
6. The coordinator collects them (`kemloopd genesis collect-gentxs`), validates (`kemloopd genesis validate`), and publishes the final `genesis.json` and its SHA-256 in the repository **before** the launch time.

### 2.3 Launch

1. Every operator downloads `genesis.json` and checks its SHA-256 against the repository.
2. Configure `config.toml`:
   - Sentries: `persistent_peers` = own validator; `private_peer_ids` = own validator; `pex = true`.
   - Validators: `persistent_peers` = own sentries only; `pex = false`; `addr_book_strict = false`.
   - Seeds: `seed_mode = true`.
3. Install Cosmovisor for future upgrades.
4. Start all nodes at the announced genesis time.
5. Check: blocks are produced, all 4 validators sign, explorer and RPC respond, status page is green.
6. Open the faucet and publish the network information (`networks/kemloop-testnet-1/README.md`: chain ID, genesis hash, seeds, RPC endpoints, explorer).

### 2.4 Operate

- Monitoring and alerts from [infrastructure.md](infrastructure.md) §6.
- Daily state snapshots published at snapshots.kemloop.com, with their hashes.
- State sync enabled on RPC nodes so new nodes can join quickly.
- Pruning on validators, sentries and RPC; full history only on archive nodes.

---

## Stage 3 — Upgrades (all phases)

1. Every upgrade is a pull request with a changelog entry and, for consensus changes, a PRP.
2. Test the upgrade on the local network, then on the testnet.
3. Submit a software-upgrade governance proposal with the target height and the binary digest.
4. Operators install the new signed binary in Cosmovisor; the switch happens at the target height.
5. Parameter changes (including consensus parameters) go through governance **[V]**:
   ```sh
   kemloopd query consensus params
   kemloopd tx consensus update-params-proposal ...   # replaces the whole params object
   kemloopd tx gov vote <proposal-id> yes --from <key>
   ```
6. Never remove a key type while validators still use it: it halts the chain **[V]**.

---

## Stage 4 — Mainnet (phase 5)

Preconditions (all must be true, recorded in the decision log):
- External audits completed with no open critical findings.
- Genesis distribution table published and reviewed publicly for at least 30 days **[A]**.
- At least 21 independent validators across two or more providers and three or more regions.
- Incident and key-rotation drills completed on the testnet.

Steps:
1. Same as Stage 2 with chain ID `kemloop-1` and the real denomination **[O]**.
2. Genesis ceremony in public (recorded call or transparent async process), every gentx reviewed in a pull request.
3. Publish genesis SHA-256 on the website, in the repository, and anchored with OpenTimestamps before launch.
4. Launch, monitor closely for 7 days, publish a launch report.
5. Write the release attestation of the mainnet binary to the chain at the first opportunity.

## Do not

- Do not enable IBC on a chain with ML-DSA consensus keys: relayers and light clients cannot verify them yet **[V]**.
- Do not run a validator without sentries on a public network.
- Do not keep a consensus key on more than one running machine (double signing gets slashed).
- Do not commit any private key, mnemonic or `priv_validator_key.json`.
