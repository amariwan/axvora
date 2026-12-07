---
name: axvora-database-provider
description: Use when adding or reviewing an AXVORA database provider adapter.
---

# AXVORA provider adapter

Implement `DatabaseProvider` and `DatabaseEngine` in a provider-owned module/crate. Define the feature set beside the adapter and keep it opt-in. Verify capability parity, URL/driver selection, timeout and shutdown behavior, credential-safe errors, pool ownership, and a native typed escape hatch. Add real provider conformance tests for every advertised guarantee. Mark status experimental until real database versions and supported platforms have passed.
