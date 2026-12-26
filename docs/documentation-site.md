# Documentation site (GitBook)

The public documentation is written in [`gitbook/`](../gitbook/README.md) and published with [GitBook](https://gitbook.com), which reads that folder from GitHub. This page explains how to connect it and how to keep it in good shape.

## What goes where

| Content | Folder |
|---|---|
| Guides and explanations for users, node operators and new contributors | `gitbook/` |
| Protocol specification and test vectors | `spec/` |
| Decisions, plans, runbooks | `docs/` |

The site links to `spec/` and `docs/` instead of copying them, so each fact has one home.

## Connect the repository, once

1. Sign in to GitBook and create an organization and a documentation site named **Kemloop**.
2. Open the site's **Git Sync** settings, choose GitHub, and give the GitBook app access to `kemloop/kemloop` only.
3. Choose the repository, the branch `main` and the project directory `gitbook`.
4. For the first synchronization, choose **GitHub → GitBook**, so that the repository's content is used.
5. Publish the site as public, so that search engines can index it.

GitBook can also write to the repository. The rules of `main` require a pull request, so edits made in the GitBook editor cannot be pushed there. Edit the files in the repository instead.

## Plan and address

GitBook's free plan includes GitHub synchronization ([plans](https://gitbook.com/docs/account-and-billing/plans)). A custom domain such as docs.kemloop.com needs a higher plan. GitBook offers a sponsored plan and a community plan for open-source projects at no cost ([open source](https://gitbook.com/solutions/open-source)); the sponsored plan may show ads.

## Rules for the pages

- Say what works today, and mark clearly what is planned.
- One topic per page, with one `#` title that says what the page is about.
- Every page starts with a unique `description` of 90 to 160 characters, in quotes. GitBook uses it as the description in search results.
- Every page is listed once in `gitbook/SUMMARY.md`, which defines the menu.
- Use relative links between pages, and full GitHub links to the rest of the repository: GitBook does not see files outside `gitbook/`.
- When a feature ships, update [project-status.md](../gitbook/get-started/project-status.md) and the pages that mention it in the same pull request.

## Search engines

GitBook creates the sitemap (`/sitemap-pages.xml`), the canonical addresses and the preview images by itself ([SEO](https://gitbook.com/docs/publish/seo)). After publishing:

1. Link to the site from the repository, the project's website and the GitHub organization.
2. Once the site has its own domain, add it to Google Search Console and submit the sitemap.
