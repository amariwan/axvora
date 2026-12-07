# AI-007: bounded orchestration and A2A

## Intent and scope

Provide opt-in bounded multi-agent composition and interoperable A2A v1 types,
client, and server contracts. Keep MCP tools as a separate application-use-case
boundary. Pass only the originating caller's authority, and stop orchestration
when its deadline, delegation, token, cost, step, or concurrency budget is
exhausted.

## Approaches

- Implement A2A wire types and transports inside AXVORA. Rejected because it
  duplicates a maintained protocol SDK and increases protocol drift risk.
- Use the official A2A Rust SDK and expose it behind optional features.
  Selected because it owns protocol operations and transport behavior while
  AXVORA adds endpoint policy and host authorization boundaries.
- Add role-specific orchestration runtimes for every pattern. Rejected because
  their control flow overlaps; represent patterns as bounded DAG shapes and
  execute them through one deterministic scheduler.

## Design

Add an optional `multi-agent` capability with typed plan nodes and constructors
for sequential, parallel, supervisor/worker, specialist, handoff, evaluator,
and explicit dependency-graph patterns. A scheduler enforces one global
deadline, maximum graph depth and node count, bounded parallelism, token/cost
allocations, cancellation, and no automatic retries. Each invocation receives
the originating identity with permissions intersected against its declared
delegation grant, plus only completed dependency outputs. A redacted trace
records node identifiers, outcomes, and usage without request or result text.

Add an opt-in A2A v1 module using the official Apache-2.0 SDK crates. Keep A2A
agent cards/tasks separate from MCP tool descriptors. Validate every discovered
interface against an application host allowlist; require HTTPS except explicitly
enabled loopback HTTP. Expose official client and server contracts behind
independent features. No provider credentials, push callbacks, or arbitrary
remote destinations are trusted by the adapter.

## Verification

Test each graph shape, dependency ordering, concurrency and budget ceilings,
permission narrowing, cancellation, cycle/depth rejection, and absence of
automatic retries. Verify A2A v1 card fixtures, endpoint policy, and SDK client
and server feature compilation. Run formatting, workspace checks, Clippy, AI
conformance, dependency security, and Harness gates for AI-007.
