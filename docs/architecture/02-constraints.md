# 2. Architecture Constraints

- **Language**: Rust (edition 2024) for all code in this repo.
- **Framework**: Axum + Tower/Hyper as the HTTP server stack for both CRUD and Redirect.
- **Database**: Postgres as the only persistent store.
- **Authentication**: API key–based machine auth only (no browser/session auth).
- **Tenancy**: single shared database schema with `tenant_id` on all tenant‑scoped data.
- **Metrics & tracing**:
  - OpenTelemetry SDK for traces and metrics (see `vym-fyi-model`).
  - `/metrics` endpoint per server for Prometheus scraping.
- **Deployment**:
  - Docker multi‑stage build via the root `Dockerfile` (targets `crud`, `redirect`, `healthcheck`).
  - Kubernetes deployment via Helm charts per server.
 - **Design patterns**: shared factory + facade for DB access, a CrateStack schema for the CRUD API with generated clients, and a singleton HTTP client to keep HTTP consumers DRY.
