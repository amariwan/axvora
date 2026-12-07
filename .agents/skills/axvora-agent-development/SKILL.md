---
name: axvora-agent-development
description: Build bounded agents and deterministic orchestration on AXVORA AI contracts.
---

# AXVORA agent development

- Keep direct model calls usable without enabling the agent runtime.
- Bound delegation, concurrency, tools, deadlines, tokens, cost, and retries.
- Pass the caller's authorization context unchanged or more narrowly; agents cannot grant permissions.
- Bind human approval to principal, exact action and parameters, and expiry.
- Keep deterministic state transitions separate from model decisions and test recovery.
