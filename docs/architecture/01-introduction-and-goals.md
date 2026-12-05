# 1. Introduction and Goals

## 1.1 Requirements Overview

- Shorten URLs and redirect users quickly to long target URLs.
- Support multiple independent clients/tenants, each identified by an API key.
- Provide a CRUD HTTP API for managing tenants, API keys, and short links.
- Provide a CLI (`vym-fyi-client`) that uses a `config.yaml` with multiple clients to call the CRUD API.
- Use a single Postgres database with:
  - A read‑only DB role used only by the redirect server.
  - A read/write DB role used only by the CRUD server.
- Expose a `/metrics` endpoint on both servers, suitable for Prometheus scraping and Grafana dashboards.
- Emit OpenTelemetry traces and metrics to an OTLP collector.

## 1.2 Quality Goals

- **Simplicity**: small number of binaries, minimal dependencies, and easy local/K8s operation.
- **Performance**: low latency redirect path (no heavy logic in redirect server).
- **Security**: isolation between tenants, strict separation of read‑only and read/write DB roles.
- **Observability**: metrics and traces available for all main flows, including per‑tenant usage where possible.
- **Operability**: predictable Docker/K8s deployment, health checks, and metrics endpoints.
- **Testability**: unit tests for helpers and strategies, integration tests for config/env resolution, CI running tests plus lint/format on every push.

## 1.3 Stakeholders

- **Operators / SREs**: deploy and operate the services on Kubernetes and configure monitoring/alerting.
- **API clients**: integrate against the CRUD API using API keys.
- **CLI users**: manage tenants and short links via `vym-fyi-client`.
- **Developers**: evolve the Rust code, DB schema, and observability.

## Why this exists

- **Tiny images**: redirect image is ~6.5 MB (`ghcr.io/vymalo/fyi-redirect:chore-dual-appa20ea015dbf8a805c5d1191f4ce6f22dd8e9c58d`).
- **Cloud native**: ships as two containers with health checks, metrics, and OTLP hooks; ready for K8s/Compose.
- **Multi‑tenant by design**: API keys are scoped to tenants; master key optional.
- **Fast path**: redirect service is read‑only and keeps the hot path lean (Axum + Rust async).
- **DRY patterns**: shared repository factory, app facades, the CRUD API as a schema with generated clients, and a singleton HTTP client.

## Comparison with other self‑hosted shorteners

Image sizes measured via `docker manifest inspect` for amd64; features sourced from project docs.

| Project                                                                           | Stack            | Dashboard/UI        | API                   | Cloud‑native story                              | Image size (amd64)                 | DB deps         | Notes                                            |
| --------------------------------------------------------------------------------- | ---------------- | ------------------- | --------------------- | ----------------------------------------------- | ---------------------------------- | --------------- | ------------------------------------------------ |
| **vym.fyi (this)**                                                                | Rust (Axum)      | None (deliberate)   | Yes (CRUD API + CLI)  | Containers, health, Prometheus `/metrics`, OTLP | ~6.5 MB (redirect)                 | Postgres        | Multi‑tenant keys; read/write vs read‑only roles |
| Shlink ([shlink.io](https://shlink.io/))                                          | PHP + RoadRunner | Optional web client | Yes                   | Docker/K8s friendly, but heavier runtime        | ~102 MB (`shlinkio/shlink:latest`) | Postgres/MySQL  | Has web UI; broader feature set (tags, visits)   |
| Kutt ([github.com/thedevs-network/kutt](https://github.com/thedevs-network/kutt)) | Node.js          | Yes                 | Yes                   | Docker image provided                           | ~109 MB (`kutt/kutt:latest`)       | Postgres, Redis | Modern UI, requires Redis                        |
| YOURLS ([yourls.org](https://yourls.org/))                                        | PHP              | Yes (admin UI)      | Plugins / limited API | Docker images exist                             | ~186 MB (`yourls:latest`)          | MySQL           | Mature, plugin ecosystem                         |
