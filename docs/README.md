# Developer Guide

Entry point for working on this repo. For architecture details, see [the arc42](./architecture/README.md).

This repository contains a small, multi‑tenant URL shortener implemented as a Rust workspace with multiple binaries:

- `vym-fyi-server-crud`: CRUD/API server for tenants, API keys, and short links.
- `vym-fyi-server-redirect`: redirect server used on the hot path for resolving short URLs.
- `vym-fyi-client`: CLI for calling the CRUD API using API keys from `config.yaml`.
- `vym-fyi-model`: shared models and telemetry utilities.
- `vym-fyi-healthcheck`: lightweight health probe binary for container health checks.

The services are intended to run in containers and on Kubernetes, using the existing `Dockerfile`, `compose.yaml`, and Helm charts under `charts/`.

## Design patterns in the app layer

- Strategy: `ProvidedSlugStrategy` vs `GeneratedSlugStrategy` choose link-creation flow (slug supplied vs generated) in `crates/vym-fyi-server-crud/src/handlers/links.rs`.
- Facade: `CrudApp` and `RedirectApp` wrap pools, factories, and API-key stores (`crates/vym-fyi-server-crud/src/app.rs`, `crates/vym-fyi-server-redirect/src/app.rs`).
- Factory: `RepositoryFactory` with `PgRepositoryFactory` supplies typed repositories (`crates/vym-fyi-model/src/services/repos.rs`).
- Adapter: `LinkListQueryAdapter` + `QueryParamsBuilder` convert list inputs to HTTP query params in one place (`crates/vym-fyi-model/src/services/query_adapter.rs`), reused by CLI and Node bindings.
- Singleton: `HttpClient::global` exposes a shared HTTP client for reuse across crates (`crates/vym-fyi-model/src/services/http_client.rs`).

## Testing and coverage

- Unit tests live next to services (config placeholder resolution, query adapter, HTTP client singleton, link creation strategies).
- Integration test for config/env resolution: `crates/vym-fyi-model/tests/config_flow.rs`.
- Run everything locally: `cargo test --workspace --all-targets`.
- Coverage (recommend 70%+): `cargo llvm-cov --workspace --all-features --fail-under-lines 70`.
- CI runs `cargo test --workspace --all-targets` via `.github/workflows/ci.yml`.

## Prerequisites

- Rust (stable toolchain via `rustup`, edition 2024 in this workspace).
- Docker (for building/running images locally).
- A Postgres instance (local container or managed DB).
- Optional: `kubectl` and Helm for Kubernetes deployments.

## Initial setup

1. Install Rust toolchain:
   - `rustup default stable`
2. Fetch dependencies and build once to warm the cache:
   - `cargo build`
3. Ensure you have a Postgres database available and note:
   - Connection URL for the CRUD server (read/write user).
   - Connection URL for the redirect server (read‑only user).

Exact environment variables for DB configuration, telemetry, and HTTP settings are defined in the server crates and Helm chart values (see the `charts/` directory).

## Running locally

### Using Cargo

You can run each server directly:

- CRUD server:
  - `cargo run -p vym-fyi-server-crud -- <args>`
- Redirect server:
  - `cargo run -p vym-fyi-server-redirect -- <args>`

The healthcheck binary can be run as:

- `cargo run -p vym-fyi-healthcheck`

### Using Docker Compose

The root `compose.yaml` defines services for CRUD and Redirect using the multi‑stage `Dockerfile`:

- `crud` → builds and runs the `vym-fyi-server-crud` target.
- `redirect` → builds and runs the `vym-fyi-server-redirect` target.

You can start them with:

- `docker compose up --build`

You still need to provide a Postgres instance and appropriate environment variables (for example via Docker networking or a managed DB reachable from the containers).

## CLI and `config.yaml`

See [How the CLI and `config.yaml` work](./cli-and-config.md).

## Metrics and Observability

See [How metrics and observability work](./metrics.md).

## Testing, linting, formatting

- Format: `cargo fmt`
- Lint: `cargo clippy --workspace --all-targets`
- Tests: `cargo test --workspace`

These commands should be wired into CI alongside security tooling:

- `deny.toml` for `cargo-deny`.
- `trivy.yaml` for container image scanning.

## Where to go next

- Architecture and design: [the arc42](./architecture/README.md).
- What comes next: [the roadmap](https://github.com/vaam-apps/fyi/blob/main/ROADMAP.md).
- Charts and deployment: `charts/` for Helm charts of CRUD and Redirect servers.
- Crate‑specific details: per‑crate `README.md` files under `crates/` (if present).
