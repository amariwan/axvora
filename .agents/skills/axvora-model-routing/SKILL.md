---
name: axvora-model-routing
description: Route AI requests by deterministic capability, privacy, locality, and budget policies.
---

# AXVORA model routing

- Check caller authorization and data classification before model selection.
- Apply local-only, region, provider allowlist, and sensitivity constraints deterministically.
- Require declared capabilities and explicit fallbacks; never let a model decide policy.
- Bound attempts, deadlines, concurrency, and cost; avoid retrying unsafe or duplicate billable calls.
- Record routing decisions without logging prompts, credentials, or sensitive payloads.
