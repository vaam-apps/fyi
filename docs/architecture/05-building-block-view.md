# 5. Building Block View

## 5.1 Workspace Structure

From `Cargo.toml`:

- `crates/vym-fyi-server-redirect`
- `crates/vym-fyi-server-crud`
- `crates/vym-fyi-client`
- `crates/vym-fyi-model`
- `crates/vym-fyi-healthcheck`

## 5.2 Responsibilities per Crate

- **vym-fyi-server-redirect**
  - Axum HTTP server for redirect endpoints.
  - Parses incoming requests into `{slug}` (optionally combined with host for multi‑tenant setups).
  - Uses a read‑only Postgres connection to resolve `slug` → `target_url`.
  - Emits redirect metrics and traces; exposes `/metrics`.

- **vym-fyi-server-crud**
  - Axum HTTP server for CRUD endpoints, for example:
    - `/api/tenants` – create/list tenants.
    - `/api/api-keys` – create/rotate/revoke API keys.
    - `/api/links` – create and list short links; `/api/links/{slug}` – update and delete one (target, expiry, tag).
  - Auth middleware:
    - Extracts API key from `X-API-Key` or `Authorization: ApiKey <key>`.
    - Resolves API key to `{tenant_id, role}`.
  - Enforces role‑based permissions (e.g. `admin` vs `url` role).
  - Uses a read/write Postgres connection.
  - Emits HTTP and DB metrics and traces; exposes `/metrics`.
  - Patterns: Facade (`CrudApp`), Factory (`RepositoryFactory` + `PgRepositoryFactory`), the generated `Link` routes and the `shorten` procedure (`schema.cstack`, `src/procedures.rs`), Adapter (shared `LinkListQueryAdapter` for list queries, until the clients are generated).

- **vym-fyi-client**
  - CLI binary using `clap`.
  - Reads `config.yaml`, resolves any `$(ENV_VAR)` placeholders in `api_key`.
  - Provides commands to call CRUD endpoints (e.g. create/list links or tenants).
  - Uses the shared query adapter to keep HTTP query construction DRY.

- **vym-fyi-model**
  - Shared domain structs (tenants, API keys, short links, errors).
  - Shared telemetry utilities (e.g. `otel.rs` to set up traces and metrics).
  - Shared HTTP client helpers and logging where appropriate.
  - Patterns: Repository factory abstraction and Postgres implementation, query adapter utilities, and a singleton HTTP client for reuse across crates.

- **vym-fyi-healthcheck**
  - Simple binary used in container `HEALTHCHECK` commands to verify the environment or connectivity.
