---
name: axvora-messaging
description: Build durable AXVORA messaging with transactional outbox, idempotent consumers, retries, DLQ, and replay.
---

# AXVORA messaging

## Workflow

1. Decide whether the message is an in-process event or a durable integration event. Never silently downgrade guarantees.
2. Define a versioned typed contract with correlation, causation, and trace context.
3. Write outbox records in the same local transaction as the business mutation.
4. Make consumers idempotent. Persist deduplication and business effects atomically where possible.
5. Test duplicate delivery, concurrent consumers, broker outage, retry, DLQ, and replay.

## Rules

- Acknowledge only after required durable processing.
- Retry only proven-safe operations; bound retries and add jitter.
- Do not claim exactly-once delivery without evidence.
- Document ordering scope, recovery, and delivery guarantees.
- Non-transactional side effects must be explicit.

## Repository anchors

- Contracts and in-memory implementations: `crates/axvora-messaging/src/`.
- Jobs: `crates/axvora-jobs/src/`.
- Capability catalog: `docs/architecture/capabilities.md`.

## Verification

Provider-conformance and failure-recovery tests. In-memory delivery is not durable-broker evidence. Record with `just harness-verify`.
