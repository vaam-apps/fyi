# 7. Deployment View

## 7.1 Containers and Images

- Multi‑stage `Dockerfile` builds:
  - `vym-fyi-server-crud` (target: `crud`).
  - `vym-fyi-server-redirect` (target: `redirect`).
  - `vym-fyi-healthcheck`.
- Runtime images use `gcr.io/distroless/static-debian12:nonroot` for a minimal surface area.
- Containers are configured via environment variables.

## 7.2 Kubernetes and Helm

- Separate Helm charts for each server:
  - `charts/vym-fyi-server-crud`.
  - `charts/vym-fyi-server-redirect`.
- Typical K8s objects:
  - `Deployment` per server (with liveness/readiness probes using `vym-fyi-healthcheck` or HTTP health).
  - `Service` per server.
  - `Ingress` or IngressRoute mapping external paths/hosts to the two services.
- Metrics exposure:
  - `/metrics` is exposed on the same Service ports, scraped by Prometheus within the cluster.
  - Not exposed to the public internet.

## 7.3 Supporting Components

- Postgres instance (managed or in‑cluster).
- OpenTelemetry Collector for receiving OTLP from the Rust services.
- Prometheus for scraping `/metrics`.
- Grafana for dashboards.
