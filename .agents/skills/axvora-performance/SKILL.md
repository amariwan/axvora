---
name: axvora-performance
description: Investigate AXVORA latency, allocation, throughput, and resource exhaustion with measured evidence.
---

# AXVORA performance

State the workload and target before optimizing. Establish a repeatable baseline, profile the actual path, change one bottleneck, and compare under the same conditions. Preserve correctness, security, backpressure, and clear ownership. Do not add a cache, pool, task, generic layer, or unsafe optimization without evidence.

## Repository anchors

Inspect lifecycle and HTTP paths in `crates/axvora-host/src/`, database pool boundaries in `crates/axvora-db/src/`, and configuration limits in `crates/axvora-host/src/configuration.rs`. Provider trade-offs are in [ADR 0002](../../../docs/adr/0002-database-provider-foundation.md).

Apply [performance policy](../../../docs/engineering/performance-policy.md) and [review checklist](../../../docs/engineering/review-checklist.md). Use `just benchmark` only when a repeatable benchmark exists; run `just quality` after code changes. Standards: Rust Performance Book, Tokio blocking guidance, and Criterion documentation.
