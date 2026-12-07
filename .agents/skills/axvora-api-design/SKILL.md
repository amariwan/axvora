---
name: axvora-api-design
description: Design AXVORA's Rust facade, service contracts, configuration, manifest, and CLI APIs.
---

# AXVORA API design

Keep public surfaces small, explicit, documented, and compatible with the declared MSRV. Parse input into validated types, model meaningful state exhaustively, preserve error causes without leaking secrets, and make optional features additive. Document ordering, cancellation, failure, and security invariants.

## Repository anchors

Service contracts: `crates/axvora-core/src/lib.rs`. Host/configuration contracts: `crates/axvora-host/src/`. Public exports: `crates/axvora/src/`. CLI/config commands: `apps/cli/src/main.rs`.

Review [API compatibility](../../../docs/engineering/api-compatibility.md), [ADR 0001](../../../docs/adr/0001-framework-foundation.md), and [ADR 0003](../../../docs/adr/0003-application-configuration.md). Run `cargo doc --workspace --no-deps` with warnings denied, focused contract tests, `just features`, and `just quality`. Standards: Rust API Guidelines, Cargo feature conventions, and semantic versioning.
