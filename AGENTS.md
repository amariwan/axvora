# AXVORA — Agent Instructions

> Write once. Compose freely. Deploy independently.

## 1. Mission

AXVORA is a Rust-native, composable application and microservice framework built on Axum, Tokio, and Tower. Simple applications must remain simple; enterprise capabilities must be opt-in. A developer can start with a single service, compose a modular monolith, extract microservices, or remove optional services without rewriting business logic.

## 2. Mandatory Engineering Principles & Priorities

In descending order:
1. **Correctness, security, and data integrity** (fail-closed, transactional, zero unverified claims).
2. **Reliability and explicit behavioral guarantees** (idempotency, outbox, bounded queues).
3. **Simplicity and maintainability** (SOLID, ports/adapters, no speculative abstractions).
4. **Testability and developer experience** (constructor injection, typed Axum state).
5. **Practical extensibility** (small capability interfaces; no global state or macros).
6. **Measured performance** (optimize only proven bottlenecks).

See [Engineering Principles](docs/engineering/principles.md) and [Architecture Rules](docs/engineering/architecture-rules.md).

## 3. Security Boundaries (MUST)

- **Authorization**: Enforce at use-case and persistence boundaries, never middleware alone.
- **Tenant Isolation**: Mandatory across queries, databases, caches, events, jobs, and audits.
- **Untrusted Input**: Validate bounds, formats, and sizes. Treat external tool & LLM output as untrusted.
- **Secrets & Cryptography**: Redact secrets from logs, metrics, and errors. Never commit real credentials.
- **No Unsafe**: Framework code is strictly `forbid(unsafe_code)` unless an audited, tested exception is approved.

See [Security Standards](docs/engineering/security-standards.md) and [Cryptographic Architecture](docs/security/cryptographic-architecture.md).

## 4. Required Workflow & Context Engine

Do not repeatedly read the full repository or dump massive file contents into context. Use the AXVORA Context Engine and Harness:

```sh
just context-task           # Assemble budget-bounded context package for the active task
just context-query "<sym>"  # Precision symbol & hybrid documentation search
just context-map            # Token-bounded repository map (LOD 0-4)
just context-impact "<mod>" # Graph-based change impact analysis
```

1. **Acquire & Contextualize**: `just harness-next` then `just context-task`
2. **Implement**: Smallest surgical slice adhering to [Clean Code Standards](docs/engineering/clean-code.md).
3. **Verify Locally**: `just harness-check` (or `rtk cargo check` / `rtk cargo test`).
4. **Review & Gate**: `just harness-complete` and `just harness-review`.
5. **Record Evidence**: `just harness-verify` (machine-generated proof required).
6. **Handoff**: `just harness-handoff` before ending the session.

## 5. Essential Verification Commands

```sh
just fmt-check                  # Non-mutating formatting check
just check                      # Workspace type checking
just clippy                     # Strict clippy check (-D warnings)
just test-nextest               # Fast workspace unit/integration tests
just security                   # Advisory and crypto inventory checks
just architecture               # Crate dependency direction enforcement
just features                   # Independent additive feature combination matrix
```

## 6. Authoritative Documentation References

- **Documentation Index**: [docs/index.md](docs/index.md)
- **Quality Gates & DoD**: [docs/engineering/quality-gates.md](docs/engineering/quality-gates.md), [docs/engineering/definition-of-done.md](docs/engineering/definition-of-done.md)
- **Database Architecture**: [docs/database/architecture.md](docs/database/architecture.md)
- **Harness Architecture & Lifecycle**: [docs/harness/architecture.md](docs/harness/architecture.md), [docs/harness/task-lifecycle.md](docs/harness/task-lifecycle.md)
- **Context Engineering**: [docs/harness/context-engineering.md](docs/harness/context-engineering.md)
- **Skill Inventory**: [docs/engineering/skill-inventory.md](docs/engineering/skill-inventory.md)
