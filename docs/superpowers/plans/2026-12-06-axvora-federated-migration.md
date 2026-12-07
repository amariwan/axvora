# AXVORA Federated Migration Implementation Plan

> **For agentic workers:** Follow this plan task by task. Keep the original checkout untouched; no commits or public source pushes are authorized by this plan.

**Goal:** Build a local, dependency-ordered AXVORA repository ecosystem from the current source while preserving each crate's behavior and provenance.

**Architecture:** Copy source into cohesive repositories under `~/dev/apps/axvora-rs`, keep package boundaries and features, then make each repository independently resolvable. Use a relative local Cargo patch layer for unpublished sibling packages and validate public-version builds only when dependencies are available.

**Tech Stack:** Rust 2024, Cargo resolver 2, Just, Git, GitHub CLI for authorized repository setup.

**Spec:** `docs/superpowers/specs/2026-12-06-axvora-federated-migration-design.md`

## Global Constraints

- Source revision `68c7375` is provenance; the source worktree is dirty and its content must be preserved.
- Repository boundaries are library boundaries; do not require microservice deployment.
- Every extracted crate retains its current name, version, edition, MSRV, license, tests, examples and features.
- Do not commit, force-push, publish crates, or publish migrated source.
- Do not add machine-specific absolute paths to distributable manifests.
- Foundation must remain infrastructure independent; no AXVORA capability, Axum, SQLx, Redis, provider SDK or business-logic dependencies.
- Verification of a copied package is component evidence only; it is not repository, ecosystem or release evidence.

## Review Focus

- An unpublished sibling dependency must resolve from the relative development patch layer and must not leak into distributable manifests.
- A minimal feature build must not pull unused provider infrastructure.
- Source copy must include uncommitted files and preserve license and test content.
- Dependency direction across repositories must remain acyclic, including dev and optional edges.
- Public repository setup must not publish migrated source or alter existing repository default branches.

---

### Task 1: Audit and provenance manifest

**Files:** `docs/migration/manifest.json`, `docs/migration/baseline.md`.

- [x] Generate package inventory from `cargo metadata`.
- [x] Record source revision, original/destination paths, package versions, feature sets and internal dependency edges.
- [x] Validate JSON and confirm every Cargo workspace package has exactly one destination.
- [x] Compute repository-level dependency cycles including normal, optional, build and dev edges.

Expected: 32 packages map once; each destination is one of the 13 named repositories; the package dependency graph contains no Cargo cycles.

### Task 2: Standalone foundation repository

**Files:**
- Create: `~/dev/apps/axvora-rs/foundation/Cargo.toml`
- Copy: `~/dev/apps/axvora-rs/foundation/crates/axvora-core/**`
- Create: `~/dev/apps/axvora-rs/foundation/README.md`, `AGENTS.md`, `.github/workflows/ci.yml`

- [x] Copy `crates/axvora-core` without modifying the source checkout.
- [x] Replace inherited workspace fields in the copied manifest with its existing concrete values and standalone dependencies.
- [x] Define a one-member Cargo workspace and `forbid(unsafe_code)` lint.
- [x] Add independent build, tests, rustdoc and package-metadata checks to CI.
- [x] Run `cargo metadata --no-deps`, `cargo check --offline`, `cargo test --offline`, and `cargo package --list --allow-dirty` from the destination.

Expected: the copied `axvora-core` package resolves without sibling AXVORA packages and its Rust source remains byte-identical to the source checkout.

### Task 3: Dependency-ordered capability repositories

**Repositories:** `data`, `identity`, `crypto`, `messaging`, `storage`, `enterprise`, `ai`, `runtime`.

- [x] Extract identity (`axvora-auth`, `axvora-authz`, `axvora-tenancy`) as an independent workspace; verify defaults and all optional features.
- [x] Validate package metadata and cargo package archives for all four locally extracted packages.
- [ ] Extract the remaining cohesive crate groups according to the manifest.
- [ ] Convert each repository to an independent Cargo workspace with no machine-specific paths.
- [ ] Preserve all tests, examples, docs, features, licensing and security constraints.
- [ ] Add repository-local `AGENTS.md` and scoped CI.
- [ ] Run package tests and minimal/optional feature matrices independently.
- [ ] Record ambiguous boundary changes as manifest decisions with source evidence.

Expected: every package builds in its destination with compatible public dependency constraints; unresolved unpublished sibling dependencies are supplied only by the ecosystem coordinator.

### Task 4: Harness, facade and integration repositories

**Repositories:** `harness`, `axvora`, `integration`, `studio`.

- [ ] Extract `tools/harness` without requiring AXVORA capability crates.
- [ ] Keep facade and CLI composition in `axvora`, consuming public optional capability packages.
- [ ] Move examples and service catalog into `integration`; preserve their smoke tests.
- [ ] Establish `studio` repository boundaries without adding GUI implementation before APIs stabilize.

Expected: harness operates on external Rust repositories, facade default features stay minimal, and integration examples consume repository APIs.

### Task 5: Local ecosystem coordination and integration gates

**Files:** ecosystem manifest, bootstrap command/Justfile, integration tests and CI workflows.

- [ ] Create a local coordinator using relative Cargo patches and no submodules.
- [ ] Track repository, crate, version, revision, compatible foundation range, MSRV, features and evidence.
- [ ] Mechanically check acyclic repository edges, duplicate foundation versions and feature compatibility.
- [ ] Verify minimal app, modular monolith, standalone service and hybrid examples.

Expected: a clean local clone can bootstrap sibling repositories without manifest rewriting; independent checkouts use published versions only.

### Task 6: Review and evidence

- [ ] Run repository-scoped formatting, check, clippy, tests, feature checks, rustdoc and security/license audits.
- [ ] Run cross-repository integration and dependency-cycle checks.
- [ ] Review all destination diffs and secret-sensitive files before any external publication.
- [ ] Record component, repository, ecosystem and release evidence separately.

Expected: no ecosystem-ready or release-ready claim until every mandatory integration and security gate passes.

