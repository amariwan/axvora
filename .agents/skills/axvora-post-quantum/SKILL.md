---
name: axvora-post-quantum
description: Verify post-quantum standards and provider interoperability for AXVORA changes.
---

# AXVORA post-quantum work

1. Read `docs/security/post-quantum.md` and check current NIST, IETF, BSI, and
   EU sources before selecting algorithms or deadlines.
2. Label each item as a final standard, informational RFC, active draft,
   experimental implementation, or AXVORA runtime-verified capability.
3. Verify the complete TLS path and record the actual negotiated protocol and
   group. A library feature flag alone is not evidence.
4. Keep key exchange, certificate authentication, token signatures, stored
   data, and key protection as separate security claims.
5. Fail closed when mandatory hybrid negotiation is unavailable. Do not add
   unsupported JOSE algorithm identifiers or custom composite formats.
