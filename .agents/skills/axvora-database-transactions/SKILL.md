---
name: axvora-database-transactions
description: Keep AXVORA database transactions atomic, connection-bound, cancellation-safe, and honest about uncertain commits.
---

# AXVORA database transactions

## Workflow

1. Trace the owning service and the exact connection a transaction uses.
2. Define the unit of work: statements, side effects, and what must be atomic.
3. Use a consuming commit or rollback. Never leak a transaction across tasks or connections.
4. Handle cancellation, deadlock retry, savepoints, and uncertain commit outcomes explicitly.
5. Test commit, rollback, rollback-on-error, and concurrent access against a real provider where possible.

## Rules

- A transaction is bound to one connection.
- Do not hide cross-database transactions; they are not atomic.
- Retry only operations proven safe to retry.
- Side effects that cannot be transactional must be documented.
- Preserve vendor error codes and isolation semantics.

## Repository anchors

- Engine and provider contracts: `crates/axvora-db/src/`.
- Transaction ADR: `docs/adr/0006-transaction-lifecycle-contract.md`.
- Documentation: `docs/database/transactions.md`.

## Verification

Run the provider tests for the affected database. Mark real-server tests as `real_provider` evidence; in-memory SQLite is not a production provider. Record with `just harness-verify`.
