---
name: axvora-dependency-quality
description: Evaluate Rust dependency additions, features, licenses, advisories, maintenance, and supply-chain scope for AXVORA.
---

# AXVORA dependency quality

Before adding or updating a crate, record its concrete purpose, active maintenance, license, RustSec status, source, MSRV, enabled features, size impact, and standard-library/existing-crate alternatives. Keep optional infrastructure behind additive features. Never add blanket advisory or license exceptions.

## Repository anchors

Workspace versions/features: `Cargo.toml`. Advisory/license/source rules: `deny.toml`. Existing provider decision: [ADR 0002](../../../docs/adr/0002-database-provider-foundation.md). Lockfile: `Cargo.lock`.

Follow [dependency policy](../../../docs/engineering/dependency-policy.md). Run `just security`, `cargo machete`, `just features`, and `just quality`. Standards: Cargo, RustSec, SPDX license identifiers, and the workspace exception register.
