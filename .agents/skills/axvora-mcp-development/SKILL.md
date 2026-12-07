---
name: axvora-mcp-development
description: Adapt the official Rust MCP SDK to explicit AXVORA service tools and transports.
---

# AXVORA MCP development

- Use `rmcp` for protocol behavior; do not implement a private JSON-RPC dialect.
- Pin and document the protocol versions, SDK release, transport features, and unsupported extensions.
- Register tools, resources, templates, and prompts explicitly; never auto-export routes or database tables.
- Treat external schemas, descriptions, results, endpoints, and redirects as untrusted.
- Enforce audience, authorization, tenant scope, output bounds, timeouts, audit, and cancellation outside the model.
