---
name: axvora-graph-navigation
description: Navigate workspace dependencies, service boundaries, call relations, and impact analysis via Graphify.
---

# AXVORA Graph Navigation

Use this skill to explore cross-crate dependencies, architectural service boundaries, callers/callees, and change impact without loading the complete 6MB knowledge graph into context.

## Core Rules

1. **Scoped queries only**: Never dump `graph.json` or `GRAPH_REPORT.md` into context. Use targeted CLI queries.
2. **Impact before refactoring**: Run `just context-impact "<target>"` before modifying shared traits, errors, or service contracts.
3. **Verify edge provenance**: Distinguish compiler-derived/AST relationships (`EXTRACTED`, confidence 1.0) from model inferences (`INFERRED`).
4. **Test discovery**: Find tests linked to modified symbols through graph neighbor traversal.

## Commands

```sh
just context-impact "<symbol_or_crate>"    # Change impact & upstream caller analysis
just context-query "<concept>"             # Find graph entities and community hubs
open graphify-out/graph.html               # Interactive visual graph exploration in browser
```

## References

- [Knowledge Graph Integration Guide](../../../docs/harness/knowledge-graph.md)
- [Architecture Rules](../../../docs/engineering/architecture-rules.md)
