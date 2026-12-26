# Documentation site (GitBook)

The public documentation is written in [`gitbook/`](../gitbook/README.md) and published at [kemloop.gitbook.io/kemloop-docs](https://kemloop.gitbook.io/kemloop-docs/) with [GitBook](https://gitbook.com), which reads that folder from GitHub. This page explains how to connect it and how to keep it in good shape.

## What goes where

| Content | Folder |
|---|---|
| Guides and explanations for users, node operators and new contributors | `gitbook/` |
| Protocol specification and test vectors | `spec/` |
| Decisions, plans, runbooks | `docs/`, with an [index](README.md) |

The site links to `spec/` and `docs/` instead of copying them, so each fact has one home.

## Connect the repository, once

1. Sign in to GitBook and create an organization and a documentation site named **Kemloop**.
2. Open the site's **Git Sync** settings, choose GitHub, and give the GitBook app access to `kemloop/kemloop` only.
3. Choose the repository, the branch `docs-site` and the folder `./gitbook`. [`gitbook-docs.yaml`](../gitbook/gitbook-docs.yaml) tells GitBook that the folder is one space.
4. For the first synchronization, choose **GitHub → GitBook**, so that the repository's content is used.
5. Publish the site as public, so that search engines can index it.

## The `docs-site` branch

GitBook must be able to push to the branch it reads, and `main` accepts changes only through pull requests. So GitBook uses its own branch, `docs-site`, and has no way around the rules of `main`.

Write in `gitbook/` through a pull request to `main`, never in the GitBook editor. After the merge, bring `main` into `docs-site`, and the site updates:

```sh
git fetch origin
git switch docs-site
git pull
git merge origin/main
git push
```

## Plan and address

GitBook's free plan includes GitHub synchronization ([plans](https://gitbook.com/docs/account-and-billing/plans)). A custom domain such as docs.kemloop.com needs a higher plan. GitBook offers a sponsored plan and a community plan for open-source projects at no cost ([open source](https://gitbook.com/solutions/open-source)); the sponsored plan may show ads.

## Look

The site follows the [brand guide](brand.md). GitBook keeps these settings itself (**Customize** in the site's menu), not in this repository, so write any change here too.

| Setting | Light | Dark |
|---|---|---|
| Logo in the header | Symbol and name, for light backgrounds | Symbol and name, for dark backgrounds |
| Icon | App icon: orange symbol on black | The same |
| Primary color (links, active page) | `#C23400` | `#FF4500` |
| Custom tint (background) | `#FFFFFF` | `#000000` |
| Info | `#006C8C` | `#4CC9F0` |
| Success | `#0B7A4F` | `#34D399` |
| Warning | `#8A5A00` | `#FBBF24` |
| Danger | `#C2214A` | `#FF6B8A` |

- Theme **Clean**, corners **Rounded**, depth **Flat**.
- The site follows the visitor's system, with a switch for light and dark.
- Fonts: Plus Jakarta Sans (uploaded, weights 400, 600 and 700) and IBM Plex Mono for code.
- Image for shared links: [`cover-kemloop.png`](../brand/images/cover-kemloop.png).
- Links are orange, although the guide uses light blue for links: GitBook has one color for links and for the active page.
- GitBook lists the custom logo, the uploaded font and the state colors as features of a paid plan ([customization](https://gitbook.com/docs/docs-site/customization)). If they go away when the trial ends, the icon, the title and the primary color remain.

## Rules for the pages

- Say what works today, and mark clearly what is planned.
- One topic per page, with one `#` title that says what the page is about.
- Every page starts with a unique `description` of 90 to 160 characters, in quotes. GitBook uses it as the description in search results.
- Every page is listed once in `gitbook/SUMMARY.md`, which defines the menu.
- Use relative links between pages, and full GitHub links to the rest of the repository: GitBook does not see files outside `gitbook/`.
- When a feature ships, update [project-status.md](../gitbook/get-started/project-status.md) and the pages that mention it in the same pull request.

## Search engines

GitBook creates the sitemap ([sitemap-pages.xml](https://kemloop.gitbook.io/kemloop-docs/sitemap-pages.xml)), the canonical addresses and the preview images by itself ([SEO](https://gitbook.com/docs/publish/seo)). After publishing:

1. Link to the site from the repository, the project's website and the GitHub organization.
2. Once the site has its own domain, add it to Google Search Console and submit the sitemap.
