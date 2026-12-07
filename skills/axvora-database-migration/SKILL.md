---
name: axvora-database-migration
description: Use when planning, creating, reviewing, or operating AXVORA database migrations.
---

# AXVORA migration safety

Keep migration execution separate from service startup by default. Preserve service-owned history and checksums, verify provider locking and transactional-DDL limits, and show plans before applying changes. Treat destructive changes as review-required. Test concurrent execution, rollback/recovery, and drift. Never automatically delete production data or describe a generated migration as safe without reviewing its SQL.
