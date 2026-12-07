---
name: axvora-service-development
description: Design, implement, and review AXVORA services with explicit contracts, lifecycle declarations, and optional dependencies.
---

# AXVORA service development

## Workflow

1. Read `AGENTS.md`, [architecture rules](../../../docs/engineering/architecture-rules.md), and the owning ADR before editing.
2. Identify the service boundary: what business rules, public contract, data, migrations, routes, events, jobs, and configuration it owns.
3. Declare only the dependencies and capabilities the service actually uses. Optional means optional at compile time and startup time.
4. Keep domain logic independent of Axum, transport, and concrete infrastructure. Inject typed handles through the host.
5. Test the public contract, lifecycle ordering, missing optional dependencies, and failure rollback.

## Rules

- A service never reads another service's private tables or internal types.
- Do not require unused declarations.
- Do not promise runtime activation of code that is not in the binary.
- Startup must validate duplicate ids, route conflicts, missing providers, and dependency cycles.
- Shutdown drains before closing resources and respects deadlines.

## Repository anchors

- Host composition: `crates/axvora-host/src/`.
- Example services: `examples/modular-monolith/`, `examples/minimal/`.
- Service descriptors: `services/*/service.toml`.
- ADR 0001: `docs/adr/0001-framework-foundation.md`.

## Verification

Run `just quality`. For lifecycle changes, run the relevant example or host tests and record the evidence with `just harness-verify`.
