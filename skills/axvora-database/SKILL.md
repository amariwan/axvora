---
name: axvora-database
description: Use for database configuration, provider selection, lifecycle, transactions, and capability work in AXVORA.
---

# AXVORA database work

1. Read the database docs and ADR 0002 before changing public contracts.
2. Keep drivers and ORMs optional; preserve a no-database default build.
3. Preserve database-family semantics and provider-native escape hatches.
4. Redact URLs and credentials from debug output, errors, diagnostics, and examples.
5. Add conformance evidence before changing a provider's status to verified.
6. Report test commands and exact provider/version coverage; never infer production readiness.
