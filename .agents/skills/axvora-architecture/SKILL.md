---
name: axvora-architecture
description: Design or review AXVORA crate boundaries, dependency flow, composition, and provider extension points.
---

# AXVORA architecture

## Workflow

1. Identify the caller, invariant, owning crate, and dependency direction.
2. Check whether existing contracts or adapters already provide the seam.
3. Keep infrastructure optional and composition at the host/application edge.
4. Record significant boundary changes in an ADR; do not create an ADR for routine implementation detail.

## Repository anchors

- `axvora-core`: `crates/axvora-core/src/lib.rs`.
- `axvora-host`: `crates/axvora-host/src/lib.rs` and `configuration.rs`.
- Database provider seam: `crates/axvora-db/src/` and `docs/adr/0002-database-provider-foundation.md`.
- Facade and CLI: `crates/axvora/src/`, `apps/cli/src/main.rs`.
- Existing decisions: `docs/adr/0001-framework-foundation.md`, `0002-database-provider-foundation.md`, `0003-application-configuration.md`.

Apply [architecture rules](../../../docs/engineering/architecture-rules.md) and [design principles](../../../docs/engineering/principles.md). Run `just architecture` and `just quality`. Standards: dependency inversion, API Guidelines, and the accepted ADRs.
