---
name: axvora-crypto-engineering
description: Implement and verify optional cryptographic capabilities in AXVORA without inventing primitives or security guarantees.
---

# AXVORA crypto engineering

1. Read `docs/security/cryptographic-architecture.md`, `crypto-policy.md`, the
   threat model, and the relevant harness requirement before editing.
2. Keep crypto providers optional and compose them at an application boundary.
   Never add a mandatory KMS or crypto dependency to `axvora-core`.
3. Use maintained, high-level provider APIs. Do not write primitives, key
   combiners, cipher formats, or custom streaming encryption.
4. Make missing providers, unsupported algorithms, and policy conflicts fail
   closed. Do not weaken the active policy to restore compatibility.
5. Add behavior-focused tests for negative cases, secret redaction, tenant
   context, and recovery where applicable.
6. Run the crypto harness gates and report the exact verified scope. Do not
   claim production readiness, compliance, or post-quantum security from a build.
