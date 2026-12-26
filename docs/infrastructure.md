# Infrastructure: nodes and services

The complete catalog of what has to run for Kemloop, who runs it, how big it is and how it is monitored. Every service is defined as code in `infra/` (OpenTofu for servers and DNS, Ansible for configuration), without secrets, so anyone can audit it and reproduce it.

Costs and sizes marked **[A]** are reference estimates (December 2026) to be confirmed with real quotes.

---

## 1. Node types

| Node | Purpose | Who runs it | Testnet spec **[A]** | Mainnet spec **[A]** | Public endpoint |
|---|---|---|---|---|---|
| **Validator** | Proposes and signs blocks (ML-DSA-65 consensus key) | Staked validators | 4 vCPU, 16 GB RAM, 500 GB NVMe | 8 vCPU, 32 GB RAM, 2 TB NVMe | None (private, behind sentries) |
| **Sentry** | Shields a validator: only sentries talk to the validator | Each validator operator | 2 vCPU, 4 GB, 100 GB | 4 vCPU, 8 GB, 500 GB | P2P port 26656 |
| **Seed node** | Gives new nodes a list of peers | Maintainers + community | 2 vCPU, 4 GB, 50 GB | Same | P2P (seed mode) |
| **Full node** | Verifies and stores current state | Anyone | 4 vCPU, 16 GB, 500 GB | 8 vCPU, 32 GB, 2 TB | Optional |
| **Archive node** | Stores the full history for explorers and audits | Maintainers + community | 4 vCPU, 16 GB, 1 TB | 8 vCPU, 32 GB, 8 TB+ (grows ~2 TB/year with ML-DSA) | Internal to explorer |
| **Public RPC / API node** | Serves CometBFT RPC, gRPC and REST to apps and explorer | Maintainers + community | 4 vCPU, 16 GB, 1 TB | Several, load-balanced | rpc.kemloop.com, api.kemloop.com |
| **Mailbox node** | Holds encrypted fragments ≤ 72 h, answers retention challenges | Anyone with a bond | 4 vCPU, 8 GB, 1–2 TB | Same, more disk | libp2p QUIC (UDP 4001) |
| **libp2p relay** | Lets phones behind NAT connect (circuit relay v2, DCUtR) | Maintainers + community | 2 vCPU, 4 GB | Several regions | relay-N.kemloop.com |
| **Bootstrap peers** | First libp2p peers known by the app | Maintainers | Same machines as mailbox seeds | Same | Hard-coded list + DNS |
| **Light node** | The app itself: verifies headers and proofs | Each user | — | — | — |

## 2. Supporting services

| Service | Purpose | Software | Host | Public |
|---|---|---|---|---|
| Block explorer | Browse blocks, transactions, validators | Page of the website that reads a summary file ([ADR 0015](adr/0015-network-explorer.md)) | GitHub Pages | kemloop.com/scan |
| Status page | Uptime and incident history | Upptime (runs on GitHub Actions, static) | GitHub Pages | status.kemloop.com |
| Metrics | Node and network metrics | Prometheus + Grafana (public read-only dashboards) | Monitoring server | metrics.kemloop.com |
| Logs | Operational logs (no personal data) | Loki | Monitoring server | No |
| Alerts | Paging operators | Alertmanager → e-mail / chat | Monitoring server | No |
| Testnet faucet | Gives test tokens | Small Go/Rust service with rate limits | Small VPS | faucet.kemloop.com (testnet only) |
| Push relay | Wakes phones without revealing content or sender | UnifiedPush distributor (Android), APNs gateway (iOS, later) | Small VPS | push.kemloop.com |
| Website | Project site and app download | Static site in [`site/`](../site/) | GitHub Pages | kemloop.com |
| Documentation | Guides and project overview, from `gitbook/` ([documentation-site.md](documentation-site.md)) | GitBook | GitBook | [kemloop.gitbook.io/kemloop-docs](https://kemloop.gitbook.io/kemloop-docs/) at first; docs.kemloop.com later |
| DNS | All records, DNSSEC | GoDaddy (registrar) → DNS managed as code | — | — |
| Backups | Chain snapshots, configs | Object storage (S3-compatible) | Two providers | Snapshots public (snapshots.kemloop.com) |

## 3. DNS plan

| Name | Points to |
|---|---|
| kemloop.com, www.kemloop.com | Website (GitHub Pages) |
| kemloo.com, www.kemloo.com | 301 redirect to https://kemloop.com (registrar forwarding) |
| docs.kemloop.com | Documentation (GitBook), once the site has a plan with custom domains |
| status.kemloop.com | Upptime status page |
| rpc.kemloop.com, api.kemloop.com, grpc.kemloop.com | Public RPC load balancer |
| seed-1..n.kemloop.com | Seed nodes |
| relay-1..n.kemloop.com | libp2p relays |
| faucet.kemloop.com | Testnet faucet |
| metrics.kemloop.com | Grafana (read-only) |
| snapshots.kemloop.com | Chain snapshots |
| push.kemloop.com | Push relay |

Also: CAA records limiting certificate issuers, DNSSEC enabled, SPF/DMARC set to "no mail" on domains that do not send e-mail.

## 4. Server layout per phase

| Phase | What runs | Servers **[A]** | Monthly cost **[A]** |
|---|---|---|---|
| Phase 1 (local prototype) | Everything on developer machines with Docker Compose | 0 | 0 |
| Phase 2 (now) | Nodes on volunteers' computers, public bridges, static pages; no rented servers ([deployment-and-gaps.md](deployment-and-gaps.md) §2.0) | 0 | 0 |
| Full testnet, only if use justifies it | 4 validators, 4 sentries, 2 seeds (on sentries), 3–5 mailbox nodes, 1–2 RPC + explorer, 1 monitoring, 2 relays, faucet + push on one small VPS | ~15 | USD 400–900 |
| Phases 3–4 (testnet growth) | Add community validators and mailbox nodes; maintainers keep seeds, RPC, relays, monitoring | ~10 run by maintainers | USD 300–700 |
| Phase 5 (mainnet) | 21–50 independent validators; maintainers run seeds, archive, RPC pool, relays, monitoring; testnet stays up | ~20 run by maintainers | USD 1,500–3,000 |

Rules for decentralization:
- At least **two cloud providers and three regions** as soon as the project rents servers.
- No single provider may host more than **one third** of validators on mainnet.
- Maintainers' validators together stay below one third of voting power.

## 5. Security baseline for every server

- Configuration only through Ansible from this repository; no manual changes.
- SSH with hardware-backed keys only, no passwords, no root login.
- Firewall: only the ports listed in this document.
- Automatic security updates, weekly review.
- Validators: consensus key never on a public-facing machine; remote signer evaluated for ML-DSA support (see [deployment-and-gaps.md](deployment-and-gaps.md) §3.3).
- Secrets in a password manager or vault, never in Git; the list of secret *names* is in `infra/secrets.md`.

## 6. Monitoring and alerts

| Signal | Alert when |
|---|---|
| Block height not increasing | > 60 s |
| Validator missed blocks | > 5% over 1 h |
| Peer count on sentries | < 5 |
| Mailbox node disk | > 80% |
| Delivery success rate | < 99% over 1 h |
| Retention proof failures | Any failure on a seed mailbox node |
| RPC latency | p95 > 1 s |
| TLS certificate expiry | < 14 days |
| Website or status page down | > 2 min |
