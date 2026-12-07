---
name: axvora-engineering-standards
description: Apply AXVORA's engineering policies and quality gates to Rust workspace changes.
---

# AXVORA engineering standards

## Workflow

1. Read `AGENTS.md`, [the quality system](../../../docs/engineering/quality-system.md), and the narrowest applicable specialist skill.
2. Trace the behavior through the owning crate and applicable ADR before editing.
3. Keep the change cohesive, test observable behavior, and document verified status.
4. Run `just quality` for Rust changes. Add `just security` for trust-boundary or dependency changes.
5. Report each check as PASS, FAIL, BLOCKED, UNVERIFIED, or NOT_APPLICABLE.

## Repository anchors

- Workspace rules: `Cargo.toml`, `rust-toolchain.toml`, `justfile`, `.github/workflows/ci.yml`.
- Core/host/facade boundary: `crates/axvora-core/src/`, `crates/axvora-host/src/`, `crates/axvora/src/`.
- CLI: `apps/cli/src/main.rs`.
- ADRs: `docs/adr/0001-framework-foundation.md`, `0002-database-provider-foundation.md`, `0003-application-configuration.md`.

## Standards and checks

Follow [engineering principles](../../../docs/engineering/principles.md), [Rust guidelines](../../../docs/engineering/rust-guidelines.md), and [definition of done](../../../docs/engineering/definition-of-done.md). Required gate: `just quality`; trust-boundary gate: `just security`.
