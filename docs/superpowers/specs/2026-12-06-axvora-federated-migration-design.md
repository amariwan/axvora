# AXVORA Federated Migration Design

## Intent

Split the existing 32-package AXVORA Cargo workspace into the 13 cohesive repositories named in the migration request. Preserve the current source checkout and all implementation progress while establishing independently usable and verifiable libraries.

## Goals and constraints

- Keep the original source checkout recoverable and do not rewrite its history.
- Use `~/dev/apps/axvora-rs/<repository>` for local repositories; do not use submodules or machine-specific paths in distributable manifests.
- Keep crate groups cohesive, preserve optional features, and enforce an acyclic dependency graph.
- Do not publish migrated source or crate releases without separate release approval.
- Treat current uncommitted source as authoritative content; `HEAD` records provenance only.

## Approaches

1. **Move crates directly into public repositories.** Fast, but loses the ability to verify each boundary before publication and risks exposing unreviewed uncommitted content.
2. **Stage local repositories from source copies, then verify dependency-ordered slices.** Preserves the original workspace, enables independent checks and provides a review point before external publication. **Selected** because the request requires recoverability, verified boundaries and no unapproved source publication.
3. **Produce only a migration map.** Safest but does not execute the requested migration.

## Architecture and execution

The source workspace remains the compatibility reference until every extracted slice and the ecosystem integration workspace pass their gates. `docs/migration/manifest.json` tracks package provenance and proposed destinations. Local repositories are created in dependency order, beginning with `foundation`; each package is adjusted only in its destination copy to use its own workspace metadata and published-version dependencies. A development coordinator may use relative Cargo patches. Cross-repository boundaries remain provisional until independent builds and integration checks pass.

Current source evidence shows `axvora-core` is the only foundation candidate and has no AXVORA crate dependency. No additional foundation crates are introduced without a concrete contract need. The first implementation slice extracts that crate as a standalone workspace. Remaining capability repositories follow the dependency map and receive separate verification evidence. Existing GitHub repositories and default branches are preserved; source publication is outside this design's authorized actions.

