---
name: axvora-code-review
description: Review AXVORA changes against their specification, repository standards, security boundary, and evidence.
---

# AXVORA code review

Review architecture, clean code, Rust idioms, security, test quality, performance, and specification compliance. Findings must cite severity, file/line, observed evidence, violated requirement, concrete fix, and regression-test need. Drop speculative concerns. If the harness cannot supply independent reviewers, keep the perspectives separate in one review and say so.

## Scope

Read `docs/engineering/review-checklist.md`, the originating request, changed files, and applicable ADRs. Relevant implementation anchors include `crates/axvora-host/src/`, `crates/axvora-db/src/`, `apps/cli/src/main.rs`, `deny.toml`, and `.github/workflows/ci.yml`.

## Verification

Run the relevant `just` recipe and `just quality` for significant changes. Security-sensitive changes also require `just security`. Apply the Rust API Guidelines, Clippy, OWASP ASVS/API Top 10 where applicable, and [definition of done](../../../docs/engineering/definition-of-done.md).
