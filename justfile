set dotenv-load := true

default:
    just --list

# Apply formatting.
fmt:
    cargo fmt --all

# Non-mutating format check (CI gate).
fmt-check:
    cargo fmt --all -- --check

# Full lint gate: format check + clippy with warnings denied.
lint:
    just fmt-check
    just clippy

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

test:
    cargo nextest run --workspace

test-nextest:
    cargo nextest run --workspace

doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

deny:
    cargo deny check

machete:
    cargo machete

# Optional providers must compile independently and together.
features:
    cargo check -p axvora --no-default-features
    python3 scripts/check_http_only_features.py
    cargo check -p axvora --features full
    cargo check -p axvora --no-default-features --features database
    cargo check -p axvora --no-default-features --features api
    cargo check -p axvora --no-default-features --features query
    cargo check -p axvora --no-default-features --features auth
    cargo check -p axvora --no-default-features --features authz
    cargo check -p axvora --features ai
    cargo check -p axvora --no-default-features --features tenancy
    cargo check -p axvora --no-default-features --features messaging
    cargo check -p axvora --no-default-features --features jobs
    cargo check -p axvora --no-default-features --features storage
    cargo check -p axvora --no-default-features --features documents
    cargo check -p axvora --no-default-features --features transfer
    cargo check -p axvora --no-default-features --features audit
    cargo check -p axvora --no-default-features --features notifications
    cargo check -p axvora --no-default-features --features integration
    cargo check -p axvora --no-default-features --features workflow
    cargo check -p axvora --no-default-features --features calendar
    cargo check -p axvora --no-default-features --features service-communication
    cargo check -p axvora --no-default-features --features flags
    cargo check -p axvora --no-default-features --features i18n
    cargo check -p axvora --no-default-features --features session
    cargo check -p axvora-ai --features embeddings
    cargo check -p axvora-ai --features vector
    cargo check -p axvora-ai --features retrieval
    cargo check -p axvora --no-default-features --features ai-embeddings
    cargo check -p axvora --no-default-features --features ai-vector
    cargo check -p axvora --no-default-features --features ai-retrieval
    cargo check -p axvora --no-default-features --features 'ai-retrieval,ai-memory-sqlite'
    cargo nextest run -p axvora-ai --features retrieval --test retrieval_authorization
    cargo check -p axvora --no-default-features --features ai-prompts
    cargo check -p axvora --no-default-features --features ai-structured-output
    cargo check -p axvora --no-default-features --features ai-telemetry
    cargo check -p axvora-ai --features telemetry
    cargo check -p axvora-ai --features 'telemetry,tools-mcp,retrieval,workflows'
    cargo nextest run -p axvora-ai --features 'telemetry,tools-mcp,retrieval,workflows' --lib --test tool_authorization --test retrieval_authorization --test ai_workflows --test agent_budgets
    cargo check -p axvora --no-default-features --features ai-evaluation
    cargo check -p axvora-ai --features evaluation
    cargo nextest run -p axvora-ai --features evaluation --test deterministic_evaluation
    cargo check -p axvora --no-default-features --features 'ai-prompts,ai-structured-output'
    cargo nextest run -p axvora-ai --features prompts,structured-output --test structured_output
    cargo check -p axvora --no-default-features --features ai-workflows
    cargo nextest run -p axvora-ai --features workflows --test ai_workflows
    cargo check -p axvora-ai --features provider-openai
    cargo check -p axvora-ai --features provider-ollama
    cargo check -p axvora --no-default-features --features ai-mcp
    cargo check -p axvora --no-default-features --features ai-mcp-stdio
    cargo check -p axvora --no-default-features --features ai-mcp-streamable-http
    cargo check -p axvora --no-default-features --features ai-tools
    cargo check -p axvora --no-default-features --features ai-tools-mcp
    cargo check -p axvora --no-default-features --features ai-agents
    cargo check -p axvora --no-default-features --features ai-multi-agent
    cargo check -p axvora --no-default-features --features ai-memory
    cargo check -p axvora --no-default-features --features ai-memory-sqlite
    cargo check -p axvora --no-default-features --features ai-memory-postgres
    cargo check -p axvora --no-default-features --features 'ai-memory-sqlite,ai-memory-postgres'
    cargo nextest run -p axvora-ai --features memory --test memory_privacy
    cargo nextest run -p axvora-ai --features memory-sqlite --test memory_isolation
    cargo check -p axvora-ai --features a2a
    cargo check -p axvora-ai --features a2a-client
    cargo check -p axvora-ai --features a2a-server
    cargo check -p axvora --no-default-features --features 'ai-multi-agent,ai-a2a-client,ai-a2a-server'
    cargo nextest run -p axvora-ai --features agents --test agent_budgets
    cargo nextest run -p axvora-ai --features multi-agent --test multi_agent
    cargo nextest run -p axvora-ai --features a2a-client,a2a-server --test protocol_conformance
    cargo test -p axvora-ai --features mcp --test mcp_conformance
    cargo nextest run -p axvora-ai --features tools-mcp --test tool_authorization
    cargo test -p axvora-ai
    cargo nextest run -p axvora-ai --test capabilities
    cargo test -p axvora-communication
    cargo test -p axvora-communication --features http
    cargo test -p axvora-host --features service-communication
    cargo test -p axvora-host --features session
    cargo check -p example-contracts
    cargo check -p example-contracts --features ai-reference
    cargo check -p example-contracts --features ai-reference-openai
    cargo check -p example-contracts --features ai-reference-ollama
    cargo check -p example-contracts --features 'ai-reference-openai,ai-reference-ollama'
    cargo nextest run -p example-contracts --features ai-reference
    cargo test -p axvora-host --features csrf
    cargo check -p axvora --no-default-features --features csrf
    cargo check -p axvora --features service-http
    cargo check -p axvora-db --features sqlite
    cargo check -p axvora-db --features postgres
    cargo check -p axvora-db --features mysql
    cargo check -p axvora-db --features 'sqlite,postgres,mysql'
    cargo check -p axvora-db --features migrations
    cargo check -p axvora-messaging --features 'sqlite,postgres,mysql'
    cargo test -p axvora-messaging --features redis
    cargo test -p axvora-storage --features s3
    cargo check -p axvora --no-default-features --features storage-s3
    cargo test -p axvora-storage --features azure
    cargo check -p axvora --no-default-features --features storage-azure
    cargo check -p axvora-jobs --features 'sqlite,postgres,mysql'
    cargo check -p axvora --no-default-features --features 'messaging-sqlite,jobs-sqlite'
    cargo check -p axvora-transfer --features xlsx
    cargo check -p axvora-auth --features jwt
    cargo check -p axvora-auth --features oidc-http
    cargo test -p axvora-auth --features oidc-http
    cargo test -p axvora-auth --features jwt keycloak
    cargo check -p axvora --no-default-features --features auth-jwt
    cargo test -p axvora-auth --all-features
    cargo test -p axvora-auth --features ldap
    cargo check -p axvora-host --features security
    cargo check -p axvora --features security
    cargo check -p axvora --features crypto
    cargo check -p axvora --no-default-features --features resilience
    cargo check -p axvora --no-default-features --features observability
    cargo test -p axvora-observability --features otlp-http
    cargo test -p axvora-observability --features logging
    cargo check -p axvora --no-default-features --features observability-logging
    cargo check -p axvora --no-default-features --features observability-otlp
    cargo test -p axvora-notifications --features smtp
    cargo check -p axvora --features crypto-rustls-aws-lc
    cargo check -p axvora --features crypto-envelope-age
    cargo test -p axvora-crypto --features envelope-age --lib
    cargo check -p axvora --features crypto-ml-dsa
    cargo test -p axvora-crypto --features ml-dsa --lib
    cargo check -p axvora --no-default-features --features crypto-key-reference-sqlite
    cargo check -p axvora --no-default-features --features crypto-key-reference-postgres
    cargo check -p axvora-cli --features 'sqlite,postgres,mysql'
    cargo check -p axvora-cli --features 'sqlite-migrations,postgres-migrations,mysql-migrations'
    cargo check -p axvora-cli
    cargo check -p axvora-cli --features ai-config
    cargo nextest run -p axvora-cli --features ai-config --test ai_status

# HTTP authentication, tenant, and authorization guard tests.
security-test:
    cargo test -p axvora-host --features security

# Mirror every blocking gate from CI.
ci:
    just fmt-check
    just check
    just clippy
    just test-nextest
    just doc
    just security
    just machete
    just features
    just security-test
    just architecture

# Complete blocking pull-request gate set.
quality:
    just ci

# RustSec advisories plus license, source, ban, and advisory policy.
security:
    python3 scripts/check_security.py
    python3 scripts/check_crypto_inventory.py

# Coverage is diagnostic; do not use a global percentage as a release proxy.
coverage:
    cargo llvm-cov nextest --workspace --all-features --html

# Check the documented dependency boundaries between framework crates.
architecture:
    python3 scripts/check_architecture.py

# Runs explicitly ignored nextest cases; any required services must be started first.
integration:
    cargo nextest run --workspace --run-ignored only

# Deep checks are opt-in and may take substantially longer than PR gates.
mutation *args:
    cargo mutants --workspace {{args}}

benchmark *args:
    cargo bench --workspace {{args}}

release-check:
    just quality
    cargo package --workspace --no-verify
    cargo semver-checks check-release

check:
    cargo check --workspace --all-targets

dev:
    docker compose up -d postgres redis
    cargo run -p axvora-server

worker:
    cargo run -p axvora-worker

run-cli *args:
    cargo run -p axvora-cli -- {{args}}

migrate:
    echo "Migrations run automatically on server/worker startup."

docker-up:
    docker compose up --build

docker-down:
    docker compose down -v

# ---------------------------------------------------------------------------
# Agentic engineering harness (see docs/harness/)
# ---------------------------------------------------------------------------

# Generic entry point: just harness <args>
harness *args:
    cargo run -q -p axvora-harness -- {{args}}

harness-init:
    cargo run -q -p axvora-harness -- init

harness-sync:
    cargo run -q -p axvora-harness -- sync

harness-status:
    cargo run -q -p axvora-harness -- status

harness-status-json:
    cargo run -q -p axvora-harness -- --json status

harness-next:
    cargo run -q -p axvora-harness -- next

harness-context:
    cargo run -q -p axvora-harness -- context

harness-check:
    cargo run -q -p axvora-harness -- check --tier fast

harness-check-standard:
    cargo run -q -p axvora-harness -- check --tier standard

harness-check-security:
    cargo run -q -p axvora-harness -- check --tier security

harness-complete:
    cargo run -q -p axvora-harness -- task complete

harness-review:
    cargo run -q -p axvora-harness -- review

harness-review-pass:
    cargo run -q -p axvora-harness -- review --pass

harness-verify:
    cargo run -q -p axvora-harness -- verify

harness-verify-dry-run:
    cargo run -q -p axvora-harness -- verify --dry-run

harness-verify-gate gate:
    cargo run -q -p axvora-harness -- verify --gate {{gate}}

harness-doctor:
    cargo run -q -p axvora-harness -- doctor

harness-doctor-json:
    cargo run -q -p axvora-harness -- --json doctor

harness-evaluate:
    cargo run -q -p axvora-harness -- evaluate

harness-audit:
    cargo run -q -p axvora-harness -- audit

harness-audit-json:
    cargo run -q -p axvora-harness -- --json audit

harness-release-check:
    cargo run -q -p axvora-harness -- release-check

harness-release-check-gates:
    cargo run -q -p axvora-harness -- release-check --run-gates

harness-resume:
    cargo run -q -p axvora-harness -- resume

harness-handoff:
    cargo run -q -p axvora-harness -- handoff

harness-gc:
    cargo run -q -p axvora-harness -- gc

harness-retry task:
    cargo run -q -p axvora-harness -- task retry {{task}}

harness-retry-reset task:
    cargo run -q -p axvora-harness -- task retry {{task}} --reset

harness-block task kind reason:
    cargo run -q -p axvora-harness -- task block {{task}} --kind {{kind}} --reason "{{reason}}"

harness-unblock target:
    cargo run -q -p axvora-harness -- task unblock {{target}}

harness-evidence:
    cargo run -q -p axvora-harness -- evidence list

harness-evidence-task task:
    cargo run -q -p axvora-harness -- evidence list {{task}}

harness-evidence-show id:
    cargo run -q -p axvora-harness -- evidence show {{id}}

# ---------------------------------------------------------------------------
# Context Engineering & Token Optimization (see docs/harness/context-engineering.md)
# ---------------------------------------------------------------------------

context-init:
    cargo run -q -p axvora-harness -- context init

context-index:
    cargo run -q -p axvora-harness -- context index

context-update:
    cargo run -q -p axvora-harness -- context update

context-status:
    cargo run -q -p axvora-harness -- context status

context-status-json:
    cargo run -q -p axvora-harness -- --json context status

context-query query:
    cargo run -q -p axvora-harness -- context query "{{query}}"

context-map lod="2":
    cargo run -q -p axvora-harness -- context map {{lod}}

context-impact target:
    cargo run -q -p axvora-harness -- context impact "{{target}}"

context-task *task:
    cargo run -q -p axvora-harness -- context task {{task}}

context-compact:
    cargo run -q -p axvora-harness -- context compact

context-usage:
    cargo run -q -p axvora-harness -- context usage

context-benchmark:
    cargo run -q -p axvora-harness -- context benchmark

context-doctor:
    cargo run -q -p axvora-harness -- context doctor

context-doctor-json:
    cargo run -q -p axvora-harness -- --json context doctor

context-evaluate:
    cargo run -q -p axvora-harness -- context evaluate
