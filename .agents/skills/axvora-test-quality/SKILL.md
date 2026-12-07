---
name: axvora-test-quality
description: Design AXVORA tests that prove public behavior, failure handling, and provider or lifecycle contracts.
---

# AXVORA test quality

## Choose the test

- Unit test parsers, identifiers, graph validation, error redaction, and pure transformations.
- Integration test CLI output, filesystem effects, service lifecycle, and configured providers.
- Use a real service when protocol, TLS, migrations, transaction, or server semantics are part of the claim.
- Apply property tests to parsers and broad input invariants; fuzz parsers exposed to untrusted input.
- Reserve coverage and mutation campaigns for diagnostic review of critical paths.

Tests should assert behavior through public interfaces and include meaningful failure cases. Keep test data deterministic and secret-free. Do not equate compilation with runtime verification.

## Repository anchors and checks

Tests live alongside crates such as `crates/axvora-host/src/` and `crates/axvora-db/src/`; CLI behavior is in `apps/cli/src/main.rs`. Follow [testing strategy](../../../docs/engineering/testing-strategy.md), [ADR 0002](../../../docs/adr/0002-database-provider-foundation.md), and Rust test conventions. Run focused tests, `just test`, and `just quality`; use `just integration` only with required services available.
