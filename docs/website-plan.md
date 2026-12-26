# Website plan: kemloop.com

The plan for the Kemloop website, built with **Google AI Studio (Build mode)** and published as a transparent, static site. It includes the specification, the page-by-page content, the deployment steps and ready-to-paste prompts for AI Studio.

Facts marked **[V]** were verified on 2026-12-13 in the AI Studio documentation ([Build mode](https://ai.google.dev/gemini-api/docs/aistudio-build-mode), [deploying](https://ai.google.dev/gemini-api/docs/aistudio-deploying)).

---

## 0. The site today

[kemloop.com](https://kemloop.com) is a small static site in this repository, [`site/`](../site/): plain HTML, CSS and JavaScript with no build step, published on GitHub Pages by [`pages.yml`](../.github/workflows/pages.yml) on every merge to `main` that changes it (decision log, 2026-12-26). It follows the [brand guide](brand.md) and uses one name for people, Kemloop. The rest of this document is the earlier plan for a larger site in its own repository.

The path of a new user: **download → install → create the account in the app → chat**. Accounts are not created on the web.

- **`/` ([`index.html`](../site/index.html))** has the downloads.
- **`/how` ([`how.html`](../site/how.html))** explains the whole system with one diagram for people without technical knowledge: what works today (app, bridge, nodes) apart from what is planned (chain, payments, mini node). Move a part to "Works today" only when people can use it. The front page links to it from the foot.
- **`/scan` ([`scan.html`](../site/scan.html))** is the network explorer ([ADR 0015](adr/0015-network-explorer.md)): the chain, from `scan-data.json`, and the downloads and bug reports of the app, from GitHub. Without that file it says that the chain is not public. To see it with data, start a local chain (`KEEP=1 SKIP_DEMO=1 chain/scripts/localnet.sh`), run `chain/scripts/scan.py site/scan-data.json --every 10`, serve the site as below and open `/scan.html`. The file is in `.gitignore`: never publish the one of a local test.
- **`/add` ([`add.html`](../site/add.html))** receives contact links (`https://kemloop.com/add#kem1…`) when the app does not open them, and helps copy the link into the app. The address goes after the `#`, so browsers never send it to the server.
- **`/pay` ([`pay.html`](../site/pay.html))** does the same for the address of a test-coin wallet (`https://kemloop.com/pay#kem1…`, ADR 0017).
- **[`.well-known/assetlinks.json`](../site/.well-known/assetlinks.json)** lets Android open contact links directly in the app. It lists the certificate that signs the app: add the new one there before the signing key changes, such as for Google Play.
- **Texts** are in [`locales/`](../site/locales/), and the English ones also in the pages, so that they work without JavaScript. `python3 site/tools/check.py` checks that they match; CI runs it.
- To try it: `python3 -m http.server -d site`.
- **kooment.com is a separate product** of the project lead, with its own accounts and app connections. It is not part of this site.
- **Two buttons, Android and Windows**, with the one for the visitor's device highlighted.
- **Which files they offer:** the newest published release of this repository whose tag starts with `app-v`, read from `https://api.github.com/repos/kemloop/kemloop/releases` (`releases/latest` skips pre-releases). Android is the asset ending in `.apk`; Windows, the one ending in `-windows.exe`. Without a file to offer, a button opens the list of releases.
- **Entering the web with a code** (planned): the browser becomes a linked device of the account ([ADR 0009](adr/0009-device-keys.md)). It needs a scanner in the app, the Rust core compiled for browsers, and nodes that browsers can reach (they only speak QUIC today).

---

## 1. Goals

1. Explain Kemloop in plain language to non-technical people (families, older adults).
2. Let people **download the Android app** safely (Google Play, F-Droid, direct APK with verification).
3. Invite **contributors and node operators**, and point them to the repository.
4. Show **transparency**: source code, decisions, audits, network status, release digests.

Non-goals: no user accounts, no data collection, no wallet or chat in the browser.

## 2. Principles

| Principle | Consequence |
|---|---|
| Static and verifiable | The site is a static build from the public `kemloop/website` repository, built by public GitHub Actions |
| No tracking | No analytics, no cookies, no third-party scripts, no external fonts or CDNs |
| No AI at runtime | The site never calls the Gemini API; AI Studio is only the editor |
| Accessible | WCAG 2.2 AA: large text, high contrast, keyboard navigation, alt text |
| Bilingual | English and Spanish, with a language switch; texts in locale files (`/locales/en.json`, `/locales/es.json`) |
| Fast | Under 200 KB of JavaScript, works on old phones and slow connections |
| Honest | The status banner says "testnet, do not use real money" until mainnet |

## 3. Technology and hosting

| Item | Choice |
|---|---|
| Editor | Google AI Studio, Build mode. It generates a React web app and can sync two-way with a GitHub repository **[V]** |
| Framework | React + TypeScript + Vite, built as a static single-page app (`npm run build` → `dist/`) |
| Styling | Tailwind CSS, bundled locally |
| Repository | `github.com/kemloop/website` (separate from the protocol repository) |
| Hosting | GitHub Pages, deployed by GitHub Actions from `main` |
| Domain | kemloop.com (primary); kemloo.com and www redirect to it |
| Alternative hosting | Cloud Run directly from AI Studio **[V]**, only if a server ever becomes necessary |

Why not deploy from AI Studio directly: AI Studio deployments run on Cloud Run under an `ai.studio` subdomain or a Google Cloud project **[V]**. GitHub Pages builds the site from public source in public CI, which anyone can audit, and costs nothing.

## 4. Sitemap

| Path | Page | Purpose |
|---|---|---|
| `/` | Home | What Kemloop is, in one screen; main download button |
| `/download` | Download | Google Play, F-Droid, direct APK with SHA-256 and certificate fingerprint, how to verify |
| `/how-it-works` | How it works | Mailboxes, encryption, the chain, in simple words and one diagram |
| `/security` | Security | Post-quantum cryptography, threat model summary, audits, bug reporting |
| `/transparency` | Transparency | Source, releases, decision log, audits, genesis, status, metrics, treasury (later) |
| `/run-a-node` | Run a node | Node types, requirements, guides linked to the docs |
| `/roadmap` | Roadmap | Phases and current status, read from the repository |
| `/community` | Community | GitHub Discussions, contributing guide, code of conduct |
| `/faq` | FAQ | Common questions |
| `/privacy` | Privacy policy | Required by Google Play |
| `/terms` | Terms of use | Required by Google Play |
| `/brand` | Brand assets | Logo, colors, usage |

## 5. Page specifications

### Home
- Hero: "Private conversations and payments, protected against quantum computers. No company in the middle."
- Three benefits: *Simple like the chat apps you know* · *Encrypted end to end, post-quantum* · *Open and owned by nobody*.
- Main button: "Download for Android". Secondary: "See how it works".
- Status banner: "Kemloop is in public testing. Do not use it for real money yet."
- Footer: links to GitHub, docs, status, privacy, terms, language switch.

### Download
- Three cards: Google Play, F-Droid, Direct APK.
- The direct APK card loads the latest release from the GitHub Releases API at build time (or client-side, from `api.github.com`) and shows: version, date, size, SHA-256, signing certificate fingerprint, link to `VERIFICATION.md`.
- "How to verify" section with the four steps from [android-release-plan.md](android-release-plan.md) §6.
- iOS and desktop: "coming later".

### How it works
- Five-step visual story: write → encrypt on your phone → travel in pieces through mailbox nodes → your contact collects and decrypts → the pieces are deleted.
- "What the network never sees": the content of your messages.
- "What is public": public keys, delivery attestations (digests), payments.

### Security
- Algorithms: ML-KEM-768, ML-DSA-65, SLH-DSA (NIST FIPS 203, 204, 205), explained in one sentence each.
- Current status: "not yet audited", replaced by audit links when they exist.
- How to report a vulnerability (links to SECURITY.md).

### Transparency
- A table, each row with a link: source code, releases and digests, decision log, ADRs, audits, genesis files, status page, metrics, infrastructure as code, treasury reports (later).

### Run a node
- Table of node types from [infrastructure.md](infrastructure.md) with requirements and links to the runbooks.

## 6. Design system

The colors, typography, shapes, logo and voice are in [brand.md](brand.md). They replace the teal and amber palette of the first version of this plan.

## 7. Step by step with Google AI Studio

### Step 1 — Repository and domain (once)
1. Create the repository `kemloop/website` on GitHub (public, empty, with a README).
2. In AI Studio → Build → new app, then **Settings → GitHub**, connect `kemloop/website` for two-way sync **[V]**.
3. In the repository, add the GitHub Pages workflow (`.github/workflows/pages.yml`) that runs `npm ci && npm run build` and deploys `dist/`.
4. In GitHub → Organization settings → Pages, **verify the domain** `kemloop.com` (prevents domain takeover).
5. In the repository → Settings → Pages: source "GitHub Actions", custom domain `kemloop.com`, enforce HTTPS.
6. In GoDaddy DNS for kemloop.com:
   - `A` records for `@` → `185.199.108.153`, `185.199.109.153`, `185.199.110.153`, `185.199.111.153` (GitHub Pages)
   - `CNAME` `www` → `kemloop.github.io`
7. In GoDaddy for kemloo.com: domain forwarding (301, permanent) to `https://kemloop.com`, with and without `www`.

### Step 2 — Generate the site (prompts below)
Paste the **master prompt** first, then each page prompt, reviewing the result after each one.

### Step 3 — Review before every sync
- Check that commit messages are in English and contain no tool attribution (project rule, [GUIDELINES.md](../GUIDELINES.md)).
- Run the review prompt (prompt 8) and fix what it finds.
- Open the deployed preview on a phone.

### Step 4 — Publish
- Merge to `main`; the GitHub Action publishes to kemloop.com in about a minute.
- Record notable website changes in the website repository's `CHANGELOG.md`.

## 8. Prompts for AI Studio

### Prompt 1 — Master prompt (paste first)

```
Build the public website for Kemloop, an open, ownerless network for private chat, files and payments between people, protected with NIST post-quantum cryptography (ML-KEM-768, ML-DSA-65, SLH-DSA). The audience is non-technical people, including older adults, plus open-source contributors.

Hard technical rules:
- React + TypeScript + Vite, built as a fully static single-page app (output in dist/). No server code, no Node runtime in production.
- Do NOT call the Gemini API or any AI service. No API keys anywhere.
- No analytics, cookies, trackers, third-party scripts, CDNs or external fonts. Serve Plus Jakarta Sans from the site itself and use inline SVG icons.
- Tailwind CSS bundled locally.
- Client-side routing with these routes: /, /download, /how-it-works, /security, /transparency, /run-a-node, /roadmap, /community, /faq, /privacy, /terms, /brand. Add a 404.html fallback for GitHub Pages.
- Internationalization: English (default) and Spanish. All visible text lives in src/locales/en.json and src/locales/es.json. Language switch in the header; remember the choice in localStorage only.
- Accessibility: WCAG 2.2 AA, 18px base font, high contrast, visible focus, keyboard navigation, alt text, reduced-motion support.
- Light and dark mode following the system setting.
- All code, comments, file names and commit messages in English.

Design: calm and trustworthy. Dark mode: background #000000, cards #0E0E10, text #FFFFFF, muted text #9A9AA0. Light mode: background #FFFFFF, cards #F6F6F7, text #0E0E10, muted text #5C5C62. Accent #FF4500 in both (orange text on white is #C23400), font Plus Jakarta Sans, 16px card radius, 12px button radius, generous spacing, large tap targets.

Global elements: header with logo text "Kemloop", navigation, language switch and a "Download" button; a thin banner on every page: "Kemloop is in public testing. Do not use it for real money yet."; footer with links to GitHub (https://github.com/kemloop/kemloop), Docs, Status (https://status.kemloop.com), Privacy, Terms.

Start with the layout, routing, locales and the Home page only.
```

### Prompt 2 — Home

```
Build the Home page. Hero title: "Private conversations and payments, protected against quantum computers." Subtitle: "No company in the middle. Open source, owned by nobody." Primary button "Download for Android" linking to /download, secondary button "See how it works" linking to /how-it-works. Below, three benefit cards: "Simple like the chat apps you know", "Encrypted end to end, post-quantum", "Open and owned by nobody", each with one plain sentence. Then a short section "Built in the open" with links to the source code, the transparency page and the roadmap. Provide the Spanish translation in es.json.
```

### Prompt 3 — Download

```
Build the Download page with three cards: Google Play (placeholder link, label "Coming soon" until set), F-Droid (placeholder link, "Coming soon"), and Direct APK. For the Direct APK card, fetch the latest release from https://api.github.com/repos/kemloop/kemloop/releases/latest on the client, find the asset ending in ".apk", and show version, release date, file size, and a download button. Also parse the release body for lines "SHA-256: <hex>" and "Certificate SHA-256: <hex>" and show both values in a monospace box with a copy button. If the request fails or there is no release, show "No public release yet" and a link to the releases page. Add a "How to verify your download" section with four numbered steps: 1) download, 2) compare the SHA-256 with the value shown here and in VERIFICATION.md on GitHub, 3) check the signing certificate with "apksigner verify --print-certs", 4) advanced: rebuild from source. Add a note that iOS and desktop versions will come later. Translate to Spanish.
```

### Prompt 4 — How it works

```
Build the How it works page as a five-step visual story with simple inline SVG illustrations: 1) You write a message or choose a file. 2) Your phone encrypts it with post-quantum cryptography; it never leaves your phone unencrypted. 3) It travels in pieces through independent mailbox nodes; no node has the whole message and none can read it. 4) Your contact collects the pieces and decrypts them on their phone. 5) The pieces are deleted from the nodes (at the latest after 72 hours). Then two boxes side by side: "What the network never sees: the content of your messages and files." and "What is public: public keys, proofs that a delivery happened, and payments." End with a link to the technical documentation. Translate to Spanish.
```

### Prompt 5 — Security and Transparency

```
Build two pages.
Security: explain ML-KEM-768 (encryption), ML-DSA-65 (signatures) and SLH-DSA (long-term signatures for releases) in one plain sentence each, mention they are NIST standards FIPS 203, 204 and 205. Add a clearly visible status box: "Not yet independently audited. Audits are planned before real money is used." Add "Report a vulnerability" linking to https://github.com/kemloop/kemloop/security.
Transparency: a table where each row has a name, a one-line description and a link: Source code (github.com/kemloop/kemloop), Releases and checksums (GitHub Releases), Verification guide (VERIFICATION.md), Decision log (docs/decision-log.md), Architecture decisions (docs/adr), Architecture (docs/architecture.md), Audits (audits/), Genesis files (networks/), Infrastructure as code (infra/), Network status (status.kemloop.com), Metrics (metrics.kemloop.com), Treasury reports ("after mainnet"). Translate to Spanish.
```

### Prompt 6 — Run a node, Roadmap, Community, FAQ

```
Build four pages.
Run a node: a table of node types (Validator, Sentry, Seed, Full node, Archive node, RPC node, Mailbox node, Relay) with purpose, who can run it, and minimum hardware, followed by a link to the guides at https://github.com/kemloop/kemloop/blob/main/docs/infrastructure.md.
Roadmap: a vertical timeline with Phase 0 Foundations, Phase 1 Specification and local prototype, Phase 2 Public testnet and family chat, Phase 3 Identity, verification and Roots, Phase 4 Payments and incentives, Phase 5 Audit and mainnet. Mark Phase 0 as "in progress" and the rest as "planned". Store the data in src/data/roadmap.json so it is easy to update.
Community: links to GitHub Discussions, CONTRIBUTING.md, GUIDELINES.md and the good-first-issue label.
FAQ: accordion with questions: Is Kemloop free? Who owns Kemloop? Can Kemloop read my messages? What happens if I lose my phone? What is post-quantum cryptography? Is there a token? Can I run a node? Write short honest answers; for the token say it is in design and not for sale. Translate everything to Spanish.
```

### Prompt 7 — Privacy, Terms, Brand

```
Build three pages with clear headings and short paragraphs.
Privacy: this website collects no data, uses no cookies and no analytics. The Kemloop app keeps messages end-to-end encrypted on users' devices; mailbox nodes hold only encrypted pieces for at most 72 hours; the public chain contains public keys, delivery proofs and payments, which are public by design. Contact: privacy@kemloop.com. Add "Last updated" with a date.
Terms: open-source software provided as is, test network without real-money value, users are responsible for their keys, no warranty. Mark the page with a visible note "Draft".
Brand: show the logo files from the repository's brand/ folder on light and dark backgrounds, the color palette with hex values, and simple usage rules.
Translate to Spanish.
```

### Prompt 8 — Review (run before every publish)

```
Review the whole project and fix anything that breaks these rules: no calls to Gemini or any external API except api.github.com on the Download page; no cookies, analytics, trackers, CDNs or external fonts; every visible string exists in both en.json and es.json; all routes work as a static site on GitHub Pages including direct links (404.html fallback); WCAG 2.2 AA contrast and keyboard navigation; images have alt text; total JavaScript under 200 KB gzipped; code, comments and commit messages in English. List what you changed.
```

## 9. Launch checklist

- [ ] `kemloop/website` repository created and synced with AI Studio
- [ ] Pages workflow green; custom domain verified; HTTPS enforced
- [ ] kemloo.com redirects to kemloop.com (301)
- [ ] Privacy policy and terms published
- [ ] Download page shows a real release with digests
- [ ] Lighthouse: performance, accessibility, best practices ≥ 95
- [ ] No third-party requests (check the browser network tab)
- [ ] Decision log entry for the launch
