---
name: axvora-session-recovery
description: Recover interrupted session state, resume active tasks, and compact context into durable memory.
---

# AXVORA Session Recovery

Use this skill when resuming work in a new session, recovering after an interruption, or compacting context before ending an agent turn.

## Core Rules

1. **Resume before exploring**: Run `just harness-resume` and `just context-compact` to restore the active task and blockers.
2. **Lossless state invariants**: Always preserve objective, requirement IDs, acceptance criteria, active blockers, and uncommitted changes.
3. **Discard conversational noise**: Discard intermediate plans, superseded compiler error tails, and duplicate file snippets.
4. **Persistent memory**: Store durable architectural facts and lessons in `.harness/context/memory/` rather than relying on ephemeral conversation history.

## Commands

```sh
just harness-resume          # Restore session lease and print handoff state
just context-compact         # Compact active state and persist to .harness/context/memory/
just harness-handoff         # Write clean final session handoff
```

## References

- [Agent Memory & Session Recovery](../../../docs/harness/agent-memory.md)
- [Harness Task Lifecycle](../../../docs/harness/task-lifecycle.md)
