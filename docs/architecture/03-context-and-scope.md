# 3. System Scope and Context

## 3.1 Business Context

- End users access short URLs and are redirected to long URLs.
- Each “client” of the system is modelled as a **tenant** with one or more API keys.
- Tenants manage their own short links via the CRUD API or via the CLI.

## 3.2 Technical Context

High‑level context:

```mermaid
graph LR
  subgraph Cluster
    Ingress[Ingress / LB]
    Crud[vym-fyi-server-crud]
    Redirect[vym-fyi-server-redirect]
  end

  CLI[vym-fyi-client] --> Crud
  Ingress --> Crud
  Ingress --> Redirect

  Crud -->|read/write| DB[(Postgres)]
  Redirect -->|read-only| DB

  Crud --> OTEL[(OTel Collector)]
  Redirect --> OTEL
  OTEL --> Prom[(Prometheus)]
  Prom --> Grafana[(Grafana)]
```

- Inbound traffic:
  - `/api/*` → CRUD server.
  - `/r/*` or `/<slug>` → Redirect server (exact routing is configurable).
  - `/metrics` on each server → for Prometheus, not exposed publicly.
- Outbound traffic:
  - Both servers connect to Postgres using separate DB users.
  - Both servers send OTLP telemetry to an OpenTelemetry Collector.
