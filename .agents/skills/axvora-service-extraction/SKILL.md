---
name: axvora-service-extraction
description: Extract an AXVORA service from a modular monolith without changing business logic or losing durable data.
---

# AXVORA service extraction

## Workflow

1. Confirm the service owns its rules, contract, data, and migrations.
2. Snapshot the current behavior: routes, events, jobs, and persistence touched.
3. Produce an inspectable plan before changing anything: files, deployments, data migration, routing, rollback.
4. Replace in-process calls with explicit remote adapters that expose real failure semantics.
5. Keep the public contract identical; verify both sides with contract tests.
6. Preserve persistent data and durable messages by default.

## Rules

- Never pretend a remote call is an infallible local call.
- Do not move another service's tables.
- Destructive removal requires explicit authorization.
- Report manual steps that cannot be automated.
- Hybrid deployment must be able to run old and new paths during migration.

## Repository anchors

- Host and service graph: `crates/axvora-host/src/`.
- CLI: `apps/cli/src/`.
- Example: `examples/modular-monolith/`.

## Verification

Contract tests for both local and remote adapters, lifecycle tests for startup/shutdown ordering, and a documented rollback. Record evidence with `just harness-verify`.
