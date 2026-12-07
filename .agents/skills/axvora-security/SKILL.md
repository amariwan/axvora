---
name: axvora-security
description: Analyze AXVORA authentication, authorization, tenancy, configuration, network, storage, and secret boundaries.
---

# AXVORA security

## Review steps

1. Map untrusted input to validation, authorization, resource use, and encoded output.
2. Verify deny-by-default authorization and tenant/object isolation at the server boundary.
3. Check parameterized queries, bounded work, transaction ownership, TLS identity, and cancellation where relevant.
4. Check secret redaction in errors, `Debug`, CLI output, tests, and logs.
5. Separate confirmed findings from unknown or absent capabilities; add a regression test for each confirmed defect.

## Repository anchors

Configuration/environment parsing: `crates/axvora-host/src/configuration.rs`. Database secrets/TLS: `crates/axvora-db/src/` and `docs/database/configuration.md`. HTTP composition: `crates/axvora-host/src/`. Supply chain: `deny.toml`.

Use [security standards](../../../docs/engineering/security-standards.md), [ADR 0002](../../../docs/adr/0002-database-provider-foundation.md), and OWASP ASVS/API Security Top 10. Run focused regression checks, `just security`, and `just quality`. Never state compliance from checklist completion alone.
