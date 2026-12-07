---
name: axvora-documentation
description: Maintain accurate, discoverable AXVORA documentation that matches implemented behavior.
---

# AXVORA documentation

## Workflow

1. Find the canonical document for the topic in `docs/index.md` before writing anything new.
2. Update the canonical explanation instead of duplicating rules across skills and AGENTS.md files.
3. Describe actual behavior and evidence. Mark unimplemented behavior as limitations, not features.
4. Keep relative links valid and examples compilable.
5. Update `docs/implementation-status.md` only with verified evidence.

## Rules

- Never claim production readiness from a build or unit tests alone.
- Record skipped checks and blockers explicitly.
- Use stable headings so other documents can link to sections.
- Keep AGENTS.md an entry point, not a knowledge dump.
- Do not document commands that do not exist.

## Repository anchors

- Index: `docs/index.md`.
- Status: `docs/implementation-status.md`.
- Harness docs: `docs/harness/`.
- ADRs: `docs/adr/`.

## Verification

`just harness-doctor` checks documentation links. Run it after moving or renaming documents.
