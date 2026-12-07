---
name: axvora-ai-security
description: Review AI provider, tool, retrieval, memory, and agent trust boundaries.
---

# AXVORA AI security

- Treat prompts, outputs, retrieved data, MCP responses, and external agent artifacts as untrusted.
- Enforce provider access, permissions, tenant isolation, and approval outside model behavior.
- Default to no external provider, no automatic tool execution, and no sensitive payload logging.
- Validate outbound destinations, redirects, token audiences, arguments, schemas, resource limits, and cancellation.
- Record confirmed findings and regression evidence; never claim prompt injection is eliminated.
