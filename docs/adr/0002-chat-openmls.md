# ADR 0002: Conversations with OpenMLS and post-quantum cipher suites

Status: **accepted** (2026-12-13, project lead)

## Context
Chat needs per-message key renewal (a ratchet), groups, and member removal that prevents reading later messages (secure zones). Signal published SPQR, but libsignal is distributed under AGPL-3.0 (to be verified), which is incompatible with a permissive license.

## Decision
Use OpenMLS (MIT) with hybrid ML-KEM / X-Wing cipher suites (IETF draft draft-mahy-mls-pq). Use SPQR as a design reference, not as a dependency.

## Consequences
- MLS covers 1:1 chats and groups with one mechanism.
- MLS PQ suites are still a draft: pin a version and follow the standard.
- MLS messages travel as small packets through the mailboxes.
