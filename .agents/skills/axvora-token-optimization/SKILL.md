---
name: axvora-token-optimization
description: Compress terminal outputs and reduce context window waste using RTK and output filtering.
---

# AXVORA Token Optimization

Use this skill when executing build, test, lint, and git commands to minimize LLM token consumption by 60–90% while strictly preserving errors, test failures, and diagnostics.

## Core Rules

1. **Use RTK proxy for terminal commands**: Prepend `rtk` (e.g. `rtk cargo check`, `rtk cargo test`, `rtk git status`) to strip boilerplate and compress output.
2. **Preserve failures and diagnostics**: Never suppress compiler errors, warnings, failed test names, or panic stack traces.
3. **Audit trail preservation**: Raw uncompressed command output is automatically archived under `.harness/evidence/raw_commands/` for failure reproduction.
4. **Machine-readable formats**: Prefer `--json` outputs for automation tools rather than parsing human-oriented terminal text.

## Commands

```sh
rtk cargo check --workspace --all-targets   # Fast, compressed check (preserves errors)
rtk cargo test --workspace                  # Shows only test failures and summary
rtk git status                              # Concise branch & untracked file summary
rtk git diff                                # Ultra-condensed diff of changed lines
just context-usage                          # View token savings and compression analytics
```

## References

- [Token Optimization Guide](../../../docs/harness/token-optimization.md)
- [RTK Integration Details](../../../docs/harness/token-optimization.md#rtk-integration)
