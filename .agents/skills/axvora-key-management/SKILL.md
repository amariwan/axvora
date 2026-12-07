---
name: axvora-key-management
description: Design AXVORA key lifecycle, external provider, and envelope-encryption integrations.
---

# AXVORA key management

1. Read `docs/security/key-management.md`, `envelope-encryption.md`, and the
   migration requirements.
2. Separate DEKs from KEKs, key-use permissions from administrative actions,
   and user identity from workload identity.
3. Prefer non-exportable provider keys and bounded, explicit caching.
4. Treat provider failure as an error; never fall back to plaintext or generate
   an untracked replacement key.
5. Prove rotation, revocation, rewrapping, backup, recovery, retention, and
   deletion safety against the real provider before claiming support.
