---
name: axvora-ai-engineering
description: Implement optional AI capabilities within AXVORA's crate, host, facade, and harness boundaries.
---

# AXVORA AI engineering

- Read the AI architecture, ADR, and active AI harness task before changing code.
- Keep provider SDKs, transports, and model runtimes optional and behind explicit features.
- Treat AI as untrusted application input; enforce policy in typed application code.
- Verify both `axvora` without AI and the exact enabled AI feature combination.
- Report live provider/protocol behavior separately from deterministic mock evidence.
