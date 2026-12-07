---
name: axvora-context-engineering
description: Assemble task-specific, token-bounded context packages using hybrid retrieval and progressive disclosure.
---

# AXVORA Context Engineering

Use this skill when preparing or refreshing context for engineering tasks, searching code and architecture documentation, or analyzing workspace structure without loading massive files into the LLM context.

## Core Rules

1. **Never read the entire repository**: Use `just context-task [task_id]` to assemble a budget-bounded context package.
2. **Deterministic first**: Query exact symbols and semantic index before falling back to full-text or broad searches.
3. **Progressive disclosure**: Start at Repository Map LOD 1 or LOD 2; inspect full source code only for files directly modified.
4. **Budget respect**: Never exceed the allocated token profile (`minimal` = 2,000, `balanced` = 8,000, `deep` = 16,000).

## Commands

```sh
just context-task [task_id]   # Assemble complete ranked context package
just context-query "<query>"  # Hybrid code & documentation search
just context-map [0-4]        # Token-bounded repository map (LOD 0-4)
just context-status           # Check index freshness and scale
```

## References

- [Context Engineering Guide](../../../docs/harness/context-engineering.md)
- [Retrieval Architecture](../../../docs/harness/retrieval.md)
- [Context Budgets](../../../docs/harness/context-budgets.md)
