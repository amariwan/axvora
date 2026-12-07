---
name: axvora-crypto-review
description: Review AXVORA cryptographic code, policy, and claims for implementation and deployment gaps.
---

# AXVORA crypto review

1. Compare code, tests, manifests, policy, inventory, and documentation; treat
   roadmap text as intent rather than evidence.
2. Check algorithm/status accuracy, downgrade behavior, peer validation,
   nonce/key lifecycle, secret exposure, resource bounds, and failure handling.
3. Trace every connection hop and distinguish resumed-session properties from
   fresh-handshake properties.
4. Check dependencies, lockfile, advisories, licenses, and enabled features.
5. Report concrete findings with severity, code evidence, consequence, and
   repair. Do not state production assurance without independent review and
   deployment evidence.
