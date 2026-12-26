# Website: kemloop.com

How the website is built, which rules it follows and what it still lacks.

The first plan, of 2026-12-13, was a larger site made with Google AI Studio in a separate repository. The decision of 2026-12-26 replaced it. Its pages and prompts are in the [last version of that plan](https://github.com/kemloop/kemloop/blob/c2af3b6/docs/website-plan.md).

## The site today

[kemloop.com](https://kemloop.com) is a small static site in this repository, [`site/`](../site/): plain HTML, CSS and JavaScript with no build step, published on GitHub Pages by [`pages.yml`](../.github/workflows/pages.yml) on every merge to `main` that changes it (decision log, 2026-12-26). It follows the [brand guide](brand.md) and uses one name for people, Kemloop.

The path of a new user: **download → install → create the account in the app → chat**. Accounts are not created on the web.

- **`/` ([`index.html`](../site/index.html))** has the downloads.
- **`/how` ([`how.html`](../site/how.html))** explains the whole system with one diagram for people without technical knowledge: what works today (app, bridge, nodes) apart from what is planned (chain, payments, mini node). Move a part to "Works today" only when people can use it. The front page links to it from the foot.
- **`/scan` ([`scan.html`](../site/scan.html))** is the network explorer ([ADR 0015](adr/0015-network-explorer.md)): the chain, from `scan-data.json`, and the downloads and bug reports of the app, from GitHub. Without that file it says that the chain is not public. To see it with data, start a local chain (`KEEP=1 SKIP_DEMO=1 chain/scripts/localnet.sh`), run `chain/scripts/scan.py site/scan-data.json --every 10`, serve the site as below and open `/scan.html`. The file is in `.gitignore`: never publish the one of a local test.
- **`/add` ([`add.html`](../site/add.html))** receives contact links (`https://kemloop.com/add#kem1…`), which the app's invitations carry, when the app does not open them. It has the downloads, for who does not have the app yet, and helps copy the link into the app. The address goes after the `#`, so browsers never send it to the server.
- **`/pay` ([`pay.html`](../site/pay.html))** does the same for the address of a test-coin wallet (`https://kemloop.com/pay#kem1…`, ADR 0017).
- **[`.well-known/assetlinks.json`](../site/.well-known/assetlinks.json)** lets Android open contact links directly in the app. It lists the certificate that signs the app: add the new one there before the signing key changes, such as for Google Play.
- **Texts** are in [`locales/`](../site/locales/), and the English ones also in the pages, so that they work without JavaScript. `python3 site/tools/check.py` checks that they match; CI runs it.
- To try it: `python3 -m http.server -d site`.
- **kooment.com is a separate product** of the project lead, with its own accounts and app connections. It is not part of this site.
- **Two buttons, Android and Windows**, with the one for the visitor's device highlighted.
- **Which files they offer:** the newest published release of this repository whose tag starts with `app-v`, read from `https://api.github.com/repos/kemloop/kemloop/releases` (`releases/latest` skips pre-releases). Android is the asset ending in `.apk`; Windows, the one ending in `-windows.exe`. Without a file to offer, a button opens the list of releases.
- **Entering the web with a code** (planned): the browser becomes a linked device of the account ([ADR 0009](adr/0009-device-keys.md)). It needs a scanner in the app, the Rust core compiled for browsers, and nodes that browsers can reach (they only speak QUIC today).

## Rules

| Rule | Consequence |
|---|---|
| Static and verifiable | Published from this repository by public GitHub Actions |
| No tracking | No analytics, cookies, third-party scripts, external fonts or CDNs |
| Accessible | WCAG 2.2 AA: large text, high contrast, keyboard navigation, alt text |
| Bilingual | English and Spanish |
| Fast | Works on old phones and slow connections |
| Honest | It says that this is a test version, and shows as working only what people can use |

The website has no user accounts, wallet or chat.

## Domains, in GoDaddy

- **kemloop.com:** `A` records for `@` to `185.199.108.153`, `185.199.109.153`, `185.199.110.153` and `185.199.111.153` (GitHub Pages); `CNAME` `www` to `kemloop.github.io`. In use, with HTTPS.
- **kemloo.com:** permanent forwarding (301) to `https://kemloop.com`, with and without `www`. In use since 2026-12-26.

## Missing

- [ ] Privacy policy and terms of use, which Google Play requires
- [ ] A guide to verify a reproducible build, linked from the downloads (#45)
