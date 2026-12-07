---
name: axvora-clean-code
description: Review and change AXVORA code for clarity, cohesion, duplication, and maintainable boundaries.
---

# AXVORA clean code

Prefer clear domain names, cohesive ownership, explicit errors, and behavior-preserving changes. Treat code-smell lists as diagnostic prompts; do not enforce arbitrary line counts or extract one-use helpers without a concrete gain.

## Inspect

- Start at the owning code: `crates/axvora-core/src/`, `crates/axvora-host/src/`, `crates/axvora-db/src/`, or `apps/cli/src/main.rs`.
- Check existing public contracts and `docs/adr/0001-framework-foundation.md` through `0003-application-configuration.md` before moving responsibilities.
- Search for a duplicated invariant before introducing a shared helper. Remove only dead code and dependencies within scope.

## Verify

Use the [clean-code rules](../../../docs/engineering/clean-code.md) and [review checklist](../../../docs/engineering/review-checklist.md). Run focused tests and `just lint`; run `just quality` before completion. Relevant standards: Rust API Guidelines, Clippy, and the repository's ADRs.
