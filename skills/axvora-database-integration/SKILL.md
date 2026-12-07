---
name: axvora-database-integration
description: Use when verifying database providers or persistence features against real databases in AXVORA.
---

# AXVORA database integration verification

Run the reusable conformance checks against the exact database and driver versions being claimed. Cover connection, parameter safety, typed decoding, CRUD, transaction affinity/rollback, pool exhaustion/recovery, cancellation limits, schema/migration locks, precision/time zones, Unicode and binary data. Record skipped checks as unverified. Do not promote compile-only evidence to a supported-provider claim.
