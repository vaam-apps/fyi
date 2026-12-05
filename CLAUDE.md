# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

`vym.fyi` is a tiny, API-only, multi-tenant URL shortener written in Rust. There is intentionally **no web UI** — only an HTTP API and a CLI. It ships as two services that share a Postgres database but use different roles:

- **`vym-fyi-server-crud`** — read/write API for creating and listing short links. API-key protected, multi-tenant. Runs migrations and syncs tenants on startup.
- **`vym-fyi-server-redirect`** — latency-focused, read-only redirector that resolves `/{slug}` and issues a 307 redirect.

## Commands

```bash
# Build / typecheck the whole workspace
cargo check --all-targets --all-features

# Run all tests (unit tests need NO Postgres; the API tests in crates/vym-fyi-server-crud/tests are #[ignore]d, run them with DATABASE_URL set and `-- --ignored`)
cargo test --workspace --all-targets

# Run a single test by name (substring match)
cargo test -p vym-fyi-model resolves_env_placeholders

# Lint (CI treats warnings as errors)
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all          # or `cargo fmt -- --check` to verify only

# Coverage (recommended >=70%)
cargo llvm-cov --workspace --all-features --fail-under-lines 70

# Dependency/license/advisory audit (matches CI SAST job)
cargo deny check advisories
cargo deny check bans licenses sources

# Run services locally (need a reachable Postgres)
DATABASE_URL=postgres://... TENANTS_CONFIG_PATH=.docker/tenants.yaml cargo run -p vym-fyi-server-crud
DATABASE_URL_RO=postgres://... cargo run -p vym-fyi-server-redirect

# Run the CLI client
cargo run -p vym-fyi-client -- --config config.yaml --client client-a ping

# Full stack (Postgres + both services + Prometheus/Grafana) via the multi-stage Dockerfile
docker compose up --build
```

`pre-commit` runs `cargo check`, `cargo fmt --all`, and `cargo clippy -D warnings` on Rust changes. The CI workflow (`.github/workflows/ci.yml`) additionally runs super-linter (YAML, GitHub Actions, gitleaks, trivy) and `cargo-deny`.

## Where the detail is

- [docs/README.agent.md](docs/README.agent.md): the workspace layout, and the
  patterns to preserve when you extend the code.
- [docs/architecture/](docs/architecture/README.md): the arc42.
- [docs/README.md](docs/README.md): the developer guide.

## Deployment

The multi-stage [Dockerfile](Dockerfile) cross-compiles to musl (static, distroless `nonroot` images) producing `vym-fyi-crud`, `vym-fyi-redirect`, and `healthcheck` binaries. Helm charts for both services live under [charts/](charts/). Local dev stack (Postgres, both services, Prometheus, Grafana dashboards) is [compose.yaml](compose.yaml) + [.docker/](.docker/).

## Linked instruction file

`AGENTS.md` is a symlink to this file — one source of truth shared by Claude Code and OpenCode. Edit this file only; never replace `AGENTS.md` with a regular file.
