# infra/ — infrastructure as code

Every public Kemloop service is defined here, so anyone can audit how it is configured and reproduce it. See [docs/infrastructure.md](../docs/infrastructure.md).

- `opentofu/`: servers, firewalls and DNS records (OpenTofu).
- `ansible/`: node configuration (validators, sentries, seeds, RPC, mailbox nodes, relays, monitoring).
- `secrets.md`: the *names* of the secrets each service needs. Secret values are never committed.

Created in phase 2.
