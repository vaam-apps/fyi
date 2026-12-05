# 8. Cross‑Cutting Concepts

## 8.1 Authentication & Authorization

- Authentication:
  - API keys are the default auth mechanism.
  - Clients send `X-API-Key: <key>` or `Authorization: ApiKey <key>`.
  - CRUD server stores only hashes of API keys in Postgres.
  - Optionally, a trusted upstream identity header: a proxy in front of the server authenticates the
    caller and sets a header, which the CRUD server believes only from peers inside configured CIDR
    blocks and maps to a tenant (`server.trusted_identity`, see [the config guide](../cli-and-config.md)).
    An API key, when sent, is judged alone. It must only be enabled behind a proxy that strips the
    header from outside traffic.
- Authorization:
  - Each API key is associated with a `tenant_id` and a `role`.
  - Minimal roles:
    - `admin`: full control of the tenant (manage keys, links, and tenant settings).
    - `url`: limited to link management only.
  - Permission checks are centralised in helper functions, not scattered across handlers.

## 8.2 Tenancy

- Tenants represent isolated clients using the system.
- Every short link belongs to exactly one tenant.
- CRUD server derives `tenant_id` from the API key.
- Redirect server does not receive explicit tenant information in the path; it looks up the slug (and optionally the host) and reads the corresponding row, which includes `tenant_id`.

## 8.3 Configuration and `config.yaml`

The CLI is configured via a YAML file with multiple clients. Example:

```yaml
server:
  base_url: https://crud.example.com
  master_api_key: "$(MASTER_API_KEY)"  # optional

clients:
  client-a:
    name: my-cli-client-a
    api_key: "$(CLIENT_A_SECRET)"
    role: admin

  client-b:
    name: my-cli-client-b
  api_key: "$(CLIENT_B_SECRET)"
  role: url
```

- `server.base_url`: URL of the CRUD server.
- `clients`: map of client ids; each id represents a client/tenant from the CLI perspective.
- `api_key`:
  - May contain placeholders like `$(CLIENT_A_SECRET)`.
  - At runtime, the CLI replaces each `$(NAME)` with the value of environment variable `NAME`.
  - This allows storing API keys in environment variables instead of on disk.
- `server.master_api_key`:
  - Optional master key for administrative operations (such as managing tenants or keys from the CLI).
  - Also supports `$(ENV_VAR_NAME)` placeholders and is resolved in the same way.

Server configuration is driven by environment variables, which are defined in deployment manifests and Helm values (e.g. DB URLs, OTLP endpoint, log level).

## 8.4 Observability

- Tracing:
  - `vym-fyi-model` provides OpenTelemetry setup.
  - Each request is wrapped in a span; tenant id and route info can be attached as attributes.
- Metrics:
  - HTTP request counters and latency histograms per route.
  - Redirect hit/miss counts.
  - Basic DB metrics (errors, timeouts).
  - Exposed via `/metrics` and exported via OTLP.

## 8.5 Testing & CI

- Unit tests cover helpers (config placeholder resolution, the auth decision, HTTP client singleton); the API itself is tested end to end against a real Postgres (`crates/vym-fyi-server-crud/tests/`).
- Integration test (`crates/vym-fyi-model/tests/config_flow.rs`) validates end-to-end config/env resolution.
- Run locally: `cargo test --workspace --all-targets`.
- Coverage recommendation: `cargo llvm-cov --workspace --all-features --fail-under-lines 70`.
- CI: `.github/workflows/ci.yml` runs lint/format and the full test suite on each push/PR.
