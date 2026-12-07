# AXVORA migration baseline

- Source revision: `68c73759c0d4e062417941ab349958b4b92562d0` on `master`.
- Worktree dirty: `true`; all existing uncommitted files are preserved.
- Workspace: 32 packages from Cargo metadata.
- All 13 target repositories now exist publicly in `axvora-rs`; `axvora` retains its existing default branch `master`, and the 12 newly created repositories are empty with no default branch until an initial branch is authorized and pushed. The unrelated private `demo-repository` was left unchanged.
- Suggested local ecosystem root was absent before extraction.
- `axvora-core` is copied into local `foundation`; `axvora-auth`, `axvora-authz`, and `axvora-tenancy` are copied into local `identity`; `axvora-db` and `axvora-query` are copied into local `data`; `axvora-crypto` is copied into local `crypto`; `axvora-api`, `axvora-communication`, `axvora-host`, `axvora-observability`, and `axvora-resilience` are copied into local `runtime`; `axvora-jobs` and `axvora-messaging` are copied into local `messaging`; `axvora-harness` and its operational documentation are copied into local `harness`; `axvora-integration` and `axvora-storage` are copied into local `storage`; audit, calendar, documents, flags, i18n, notifications, transfer, and workflow crates are copied into local `enterprise`; the service catalog and three example packages are copied into local `integration` with semver framework dependencies. `studio` has its optional-client boundary documented without a GUI. The original source remains in place. All 12 new target repositories have local directories: 11 contain unpublished crate extractions, and `studio` contains boundary documentation only. All 12 new public remotes remain empty.

## Package mapping

| Package | Source path | Target repo | Target path | State |
|---|---|---|---|---|
| `axvora` | `crates/axvora` | `axvora` | `crates/axvora` | local_migrated_unpublished |
| `axvora-ai` | `crates/axvora-ai` | `ai` | `crates/axvora-ai` | local_migrated_unpublished |
| `axvora-api` | `crates/axvora-api` | `runtime` | `crates/axvora-api` | local_migrated_unpublished |
| `axvora-audit` | `crates/axvora-audit` | `enterprise` | `crates/axvora-audit` | local_migrated_unpublished |
| `axvora-auth` | `crates/axvora-auth` | `identity` | `crates/axvora-auth` | local_migrated_unpublished |
| `axvora-authz` | `crates/axvora-authz` | `identity` | `crates/axvora-authz` | local_migrated_unpublished |
| `axvora-calendar` | `crates/axvora-calendar` | `enterprise` | `crates/axvora-calendar` | local_migrated_unpublished |
| `axvora-cli` | `apps/cli` | `axvora` | `apps/cli/Cargo.toml` | local_migrated_unpublished |
| `axvora-communication` | `crates/axvora-communication` | `runtime` | `crates/axvora-communication` | local_migrated_unpublished |
| `axvora-core` | `crates/axvora-core` | `foundation` | `crates/axvora-core` | local_migrated_unpublished |
| `axvora-crypto` | `crates/axvora-crypto` | `crypto` | `crates/axvora-crypto` | local_migrated_unpublished |
| `axvora-db` | `crates/axvora-db` | `data` | `crates/axvora-db` | local_migrated_unpublished |
| `axvora-documents` | `crates/axvora-documents` | `enterprise` | `crates/axvora-documents` | local_migrated_unpublished |
| `axvora-flags` | `crates/axvora-flags` | `enterprise` | `crates/axvora-flags` | local_migrated_unpublished |
| `axvora-harness` | `tools/harness` | `harness` | `tools/harness/Cargo.toml` | local_migrated_unpublished |
| `axvora-host` | `crates/axvora-host` | `runtime` | `crates/axvora-host` | local_migrated_unpublished |
| `axvora-i18n` | `crates/axvora-i18n` | `enterprise` | `crates/axvora-i18n` | local_migrated_unpublished |
| `axvora-integration` | `crates/axvora-integration` | `storage` | `crates/axvora-integration` | local_migrated_unpublished |
| `axvora-jobs` | `crates/axvora-jobs` | `messaging` | `crates/axvora-jobs` | local_migrated_unpublished |
| `axvora-messaging` | `crates/axvora-messaging` | `messaging` | `crates/axvora-messaging` | local_migrated_unpublished |
| `axvora-notifications` | `crates/axvora-notifications` | `enterprise` | `crates/axvora-notifications` | local_migrated_unpublished |
| `axvora-observability` | `crates/axvora-observability` | `runtime` | `crates/axvora-observability` | local_migrated_unpublished |
| `axvora-query` | `crates/axvora-query` | `data` | `crates/axvora-query` | local_migrated_unpublished |
| `axvora-resilience` | `crates/axvora-resilience` | `runtime` | `crates/axvora-resilience` | local_migrated_unpublished |
| `axvora-service-catalog` | `services/catalog` | `integration` | `services/catalog/Cargo.toml` | local_migrated_unpublished |
| `axvora-storage` | `crates/axvora-storage` | `storage` | `crates/axvora-storage` | local_migrated_unpublished |
| `axvora-tenancy` | `crates/axvora-tenancy` | `identity` | `crates/axvora-tenancy` | local_migrated_unpublished |
| `axvora-transfer` | `crates/axvora-transfer` | `enterprise` | `crates/axvora-transfer` | local_migrated_unpublished |
| `axvora-workflow` | `crates/axvora-workflow` | `enterprise` | `crates/axvora-workflow` | local_migrated_unpublished |
| `example-contracts` | `examples/contracts` | `integration` | `examples/contracts/Cargo.toml` | local_migrated_unpublished |
| `example-minimal` | `examples/minimal` | `integration` | `examples/minimal/Cargo.toml` | local_migrated_unpublished |
| `example-modular-monolith` | `examples/modular-monolith` | `integration` | `examples/modular-monolith/Cargo.toml` | local_migrated_unpublished |

## Cross-repository dependencies

| Consumer | Provider | Kind | Optional |
|---|---|---|---|
| `ai/axvora-ai` | `enterprise/axvora-workflow` | normal | true |
| `ai/axvora-ai` | `messaging/axvora-jobs` | normal | true |
| `axvora/axvora` | `ai/axvora-ai` | normal | true |
| `axvora/axvora` | `crypto/axvora-crypto` | normal | true |
| `axvora/axvora` | `data/axvora-db` | normal | false |
| `axvora/axvora` | `data/axvora-query` | normal | true |
| `axvora/axvora` | `enterprise/axvora-audit` | normal | true |
| `axvora/axvora` | `enterprise/axvora-calendar` | normal | true |
| `axvora/axvora` | `enterprise/axvora-documents` | normal | true |
| `axvora/axvora` | `enterprise/axvora-flags` | normal | true |
| `axvora/axvora` | `enterprise/axvora-i18n` | normal | true |
| `axvora/axvora` | `enterprise/axvora-notifications` | normal | true |
| `axvora/axvora` | `enterprise/axvora-transfer` | normal | true |
| `axvora/axvora` | `enterprise/axvora-workflow` | normal | true |
| `axvora/axvora` | `foundation/axvora-core` | normal | false |
| `axvora/axvora` | `identity/axvora-auth` | normal | true |
| `axvora/axvora` | `identity/axvora-authz` | normal | true |
| `axvora/axvora` | `identity/axvora-tenancy` | normal | true |
| `axvora/axvora` | `messaging/axvora-jobs` | normal | true |
| `axvora/axvora` | `messaging/axvora-messaging` | normal | true |
| `axvora/axvora` | `runtime/axvora-api` | normal | true |
| `axvora/axvora` | `runtime/axvora-communication` | normal | true |
| `axvora/axvora` | `runtime/axvora-host` | normal | false |
| `axvora/axvora` | `runtime/axvora-observability` | normal | true |
| `axvora/axvora` | `runtime/axvora-resilience` | normal | true |
| `axvora/axvora` | `storage/axvora-integration` | normal | true |
| `axvora/axvora` | `storage/axvora-storage` | normal | true |
| `axvora/axvora-cli` | `data/axvora-db` | normal | false |
| `axvora/axvora-cli` | `foundation/axvora-core` | normal | false |
| `axvora/axvora-cli` | `runtime/axvora-host` | normal | false |
| `crypto/axvora-crypto` | `data/axvora-db` | normal | true |
| `data/axvora-query` | `identity/axvora-tenancy` | normal | false |
| `enterprise/axvora-audit` | `identity/axvora-tenancy` | normal | false |
| `integration/axvora-service-catalog` | `axvora/axvora` | normal | false |
| `integration/example-contracts` | `axvora/axvora` | normal | false |
| `integration/example-minimal` | `axvora/axvora` | normal | false |
| `integration/example-modular-monolith` | `axvora/axvora` | normal | false |
| `messaging/axvora-jobs` | `identity/axvora-tenancy` | normal | false |
| `messaging/axvora-messaging` | `identity/axvora-tenancy` | normal | false |
| `runtime/axvora-communication` | `foundation/axvora-core` | normal | false |
| `runtime/axvora-host` | `crypto/axvora-crypto` | normal | true |
| `runtime/axvora-host` | `data/axvora-db` | normal | false |
| `runtime/axvora-host` | `foundation/axvora-core` | normal | false |
| `runtime/axvora-host` | `identity/axvora-auth` | normal | true |
| `runtime/axvora-host` | `identity/axvora-authz` | normal | true |
| `runtime/axvora-host` | `identity/axvora-tenancy` | normal | true |
| `storage/axvora-storage` | `identity/axvora-tenancy` | normal | false |

## Findings

- Dependency edges are generated from each package’s declared dependencies, including optional and development dependencies; normal edges alone are insufficient to validate repository boundaries.
- `axvora` has `default = []`, but its non-optional dependency list includes `axum`, `axvora-db`, and `axvora-host`; feature-minimality must be checked against the resolved minimal graph, not inferred from optional capability flags.
- `axvora-host` is the current high-coupling composition point: it directly depends on core, DB and observability and has optional dependencies spanning identity, crypto and communication.
- `axvora-ai` optionally depends on jobs and workflow; this is an explicit cross-capability edge that needs compatibility/version treatment.
- `axvora-storage` depends on tenancy and `axvora-integration`; source inspection shows the latter provides outbound signing (including SigV4) and storage is its only workspace consumer, so both are mapped to storage.
- Provider features span SQLx, Redis, SMTP, S3/Azure and AI SDKs; independent packaging must preserve optionality and verify minimal feature graphs.
- Proposed package and repository dependency graphs are acyclic across normal, optional, build and dev edges.

## Verification baseline

| Scope | Check | Result |
|---|---|---|
| Original workspace | `just fmt-check` | PASS |
| Original workspace | `just test-nextest` | PASS, 294 passed, 0 skipped |
| Original workspace | `just architecture` | PASS, boundaries valid for 32 packages |
| Original workspace | `just features` | PASS, minimal and declared feature combinations compiled/tested |
| Original workspace | `just security` | PASS; dependency advisory/license checks and crypto inventory passed |
| Foundation | fmt, all-target check, strict clippy, tests, rustdoc, package dry-run (offline) | PASS; package has 0 unit/doctests |
| Identity | metadata, fmt, default and all-feature checks, strict clippy, all-feature tests, rustdoc, package dry-run (offline) | PASS; 68 unit tests, 0 doctests |
| Data | metadata, fmt, default and all-feature checks, strict clippy, all-feature tests, rustdoc, package dry-run (offline), provider feature matrix | PASS; 26 passed, 12 ignored (live DB required), 0 failed |
| Crypto | metadata, fmt, default and all-feature checks, strict clippy, all-feature tests, rustdoc, package dry-run (offline), key-reference feature matrix | PASS; 67 passed, 2 ignored (live OpenBao required), 0 failed |
| Runtime | metadata, fmt, default and all-feature checks, strict clippy (default all-targets and all-feature libraries), all-feature tests, rustdoc, package dry-run (offline) | PASS; 130 tests passed, 0 failed |
| Messaging | metadata, fmt, default and all-feature checks, strict clippy (default all-targets and all-feature libraries), all-feature tests, rustdoc, package dry-run (offline), provider matrix | PASS; 39 tests passed, 0 failed |
| Storage | metadata, fmt, default and all-feature checks, strict clippy (default all-targets and all-feature libraries), all-feature tests, rustdoc, package dry-run (offline), S3/Azure feature matrix | PASS; 26 tests passed, 0 failed |
| Enterprise | metadata, fmt, default and all-feature checks, strict clippy (default all-targets and all-feature libraries), all-feature tests, rustdoc, package dry-run (offline), audit backend and XLSX feature matrix | PASS; 75 tests passed, 0 failed |
| AI | metadata, fmt, default and all-feature checks, strict default-feature clippy, all-feature tests, rustdoc, all-feature package dry-run (offline) | PASS; 55 tests passed, 0 failed |
| Framework and CLI | metadata, fmt, default and all-feature checks, strict clippy (default all-targets and all-feature lib/bin), all-feature tests, rustdoc, package dry-run (offline), minimal dependency graph | PASS; 25 tests passed, 0 failed; no SQLx in minimal facade graph |
| Harness | fmt, workspace check, strict clippy, isolated fixture tests, rustdoc, package validation, local install and consumer-project Justfile smoke test | PASS; 25 integration tests passed; the consumer project received state and the harness checkout remained clean |
| Integration | metadata, fmt, default/all-feature checks, strict clippy, all-feature tests, rustdoc, package validation, minimal dependency graph | PASS; 5 tests passed; minimal example graph has no SQLx |

Security-gate notes: cargo-deny reported a duplicate `base64` version and two configured advisories not encountered in the lockfile; both are warnings, and the gate exited successfully. Two live RustSec advisories remain explicitly registered with expiry dates. No source was changed to address those existing warnings.

## Provenance and limitations

- `HEAD` is source provenance only; the manifest also stores SHA-256 digests for every package source tree plus the workspace manifest and lockfile, because the working-tree content is uncommitted.
- Package-to-repository placement remains proposed until independent builds and integration checks pass.
- Existing harness evidence is historical and does not establish a current baseline for this source state.
- Migrated source has not been published; the crates.io usage examples remain unverified until separately authorized releases. The data CI workflow needs the identity branch populated, and crypto CI needs data and identity branches populated, before hosted CI can run.
