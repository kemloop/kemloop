# Chain deployment runbook

Step-by-step deployment of the Kemloop chain, from a local network to mainnet. The chain is a Cosmos SDK v0.55 application (`kemloopd`) on CometBFT v0.40 with ML-DSA-65 keys ([ADR 0001](adr/0001-chain-cosmos-sdk.md)).

Conventions:
- **[V]** verified in the Cosmos SDK documentation on 2026-12-13 ([ML-DSA keys](https://docs.cosmos.network/sdk/latest/keys/enable-ml-dsa-keys), [post-quantum keys](https://docs.cosmos.network/sdk/latest/keys/post-quantum-keys)).
- **[A]** assumption, to be confirmed when the code exists.
- **[O]** open decision: token name, denomination and economic parameters are not decided. Placeholders: binary `kemloopd`, chain IDs `kemloop-local-1`, `kemloop-testnet-1`, `kemloop-1`, test denomination `utkem`, address prefix `kem`.

Every file produced by this runbook that is not secret (genesis, parameters, seed lists, checksums) is committed to `networks/<chain-id>/`.

---

## Stage 0 — Build the chain application (phase 1)

1. Scaffold a Cosmos SDK v0.55 application in `chain/` with the official tooling; name the binary `kemloopd`.
2. Set the Bech32 address prefix (`kem`) and the default denomination (`utkem` for testnets) **[O]**.
3. Add the custom modules in `chain/x/`: `identity`, `attestations` (phase 1); `antispam`, `credentials`, `roots` (phase 3); `mailbox` (phase 4).
4. Make ML-DSA-65 the default account key type in the client and CLI **[A]**: the SDK supports ML-DSA accounts; confirm the exact keyring option in v0.55.
5. Build reproducibly: `nix build .#kemloopd`. Record the SHA-256 of the binary.
6. Write tests for every module and run them in CI (`go test ./...`, `govulncheck ./...`).

Exit check: `kemloopd version` prints the tagged version and commit; two machines produce the same binary digest.

---

## Stage 1 — Local network (phase 1)

1. Start a 4-validator local network with ML-DSA consensus keys **[V]**:
   ```sh
   kemloopd testnet init-files --v 4 --output-dir ./localnet --consensus-key-algo ml_dsa_65
   ```
2. Check the key types in genesis: `consensus.params.validator.pub_key_types` must be `["ml_dsa_65"]`. The flag replaces the list with only the chosen algorithm **[V]**.
3. Start the nodes with Docker Compose (`testnet/localnet/docker-compose.yml`) together with 5 mailbox nodes.
4. Verify the validators' key type **[V]**:
   ```sh
   curl -s localhost:26657/validators | jq -r '.result.validators[].pub_key.type'
   ```
5. Run the end-to-end scenario from the phase 1 gate: send a file A → B through 5 mailbox nodes, stop 2, collect, check the attestation on chain.

---

## Stage 2 — Public testnet (phase 2)

### 2.1 Prepare

1. Tag a release (`vX.Y.Z-testnet`), build reproducibly, get 3 of 5 SLH-DSA signatures, publish in GitHub Releases and `VERIFICATION.md`.
2. Provision servers with `infra/` (OpenTofu): 4 validators, 4 sentries, seeds, RPC, explorer, monitoring, relays, faucet ([infrastructure.md](infrastructure.md) §4).
3. Configure them with Ansible. Validators are not reachable from the internet; only their sentries are.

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
   kemloopd keys add <operator-key>        # ML-DSA account key [A]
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
- Legal opinion on the token, distribution and exchange.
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
