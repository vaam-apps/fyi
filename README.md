# vym.fyi – tiny, API‑only URL shortener (Rust)

`vym.fyi` is a minimal, multi‑tenant URL shortener implemented in Rust. It ships two small services:

- `vym-fyi-server-crud`: API for creating/listing short links (multi‑tenant, API key protected).
- `vym-fyi-server-redirect`: latency‑focused redirector that resolves slugs and issues redirects.

There is intentionally **no dashboard**—only an HTTP API and CLI—so the footprint stays tiny and no resources are burned on UI hosting or rendering.

## Install and run

Requirements: Rust stable, Docker (optional), Postgres.

```bash
# run tests
cargo test --workspace --all-targets

# run CRUD API locally (env: DATABASE_URL, TENANTS_CONFIG_PATH optional)
cargo run -p vym-fyi-server-crud

# run redirect server locally (env: DATABASE_URL_RO)
cargo run -p vym-fyi-server-redirect
```

Using Docker Compose (uses the multi‑stage Dockerfile):

```bash
docker compose up --build
```

## Use it (API only)

1. Prepare a tenant config (`config.yaml`) with API keys; env placeholders like `$(CLIENT_A)` are resolved at runtime.
2. Start the CRUD API with that config; it syncs tenants and API key bindings.
3. Call the API (or use the CLI) to create/list links.
4. Point traffic to the redirect service for `/{slug}`.

## How it works

- [Architecture (arc42)](docs/architecture/README.md): context, building blocks,
  runtime, deployment, and why this exists next to other shorteners.
- [Developer guide](docs/README.md), [the CLI and `config.yaml`](docs/cli-and-config.md),
  [metrics and observability](docs/metrics.md). Published at
  <https://vaam-apps.github.io/fyi/>.

At a glance:

- Two binaries: CRUD API (read/write DB) and Redirect (read‑only DB).
- API key auth only; `X-API-Key` or `Authorization: ApiKey …`.
- Prometheus `/metrics` and OTLP tracing/metrics exposed by both services.
- Patterns: Facade (`CrudApp`, `RedirectApp`), Factory (`RepositoryFactory` + `PgRepositoryFactory`), Strategy (`ProvidedSlugStrategy` vs `GeneratedSlugStrategy`), Adapter (`LinkListQueryAdapter`), Singleton (`HttpClient::global`).

## Testing & coverage

- Run everything: `cargo test --workspace --all-targets`.
- Coverage (recommended ≥70%): `cargo llvm-cov --workspace --all-features --fail-under-lines 70`.
- CI (`.github/workflows/ci.yml`) runs lint/format/test on every push/PR.

## Roadmap

What comes next: [ROADMAP.md](ROADMAP.md).

## Contributing · Licence

MIT, see `LICENSE`.
