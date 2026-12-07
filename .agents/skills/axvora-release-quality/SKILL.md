---
name: axvora-release-quality
description: Check AXVORA package contents, API compatibility, documentation, features, security, and release evidence.
---

# AXVORA release quality

## Release review

1. Confirm the intended version/MSRV and compare public Rust, CLI, configuration, manifest, and feature contracts.
2. Require migration notes and an ADR for a deliberate breaking contract change.
3. Verify package contents, docs, all-targets build, feature combinations, tests, advisories, licenses, and unused dependencies.
4. Check unresolved exceptions for owner, reason, expiry, and remediation.
5. Update `docs/implementation-status.md` without promoting compile evidence to integration or production evidence.

## Repository anchors

Inspect `Cargo.toml`, `Cargo.lock`, `deny.toml`, `crates/axvora/src/`, `apps/cli/src/main.rs`, and `docs/implementation-status.md`. Review [API compatibility](../../../docs/engineering/api-compatibility.md), [quality gates](../../../docs/engineering/quality-gates.md), and ADRs 0001–0003.

Run `just release-check`. Standards: Cargo packaging, Rust API Guidelines, semantic versioning, and the [definition of done](../../../docs/engineering/definition-of-done.md).
