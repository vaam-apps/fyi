# 6. Runtime View

## 6.1 Redirect Flow

1. User requests a short URL (e.g. `https://short.example.com/abc123`).
2. Ingress forwards the request to the Redirect server.
3. Redirect server:
   - Parses `slug` (`abc123`) from the request.
   - Queries Postgres using the read‑only pool for an active short link (and, if applicable, host‑scoped tenant).
   - Emits metrics (success/failure counters, latency) and tracing spans.
   - Returns an HTTP redirect (e.g. `302`) to the target URL.

## 6.2 CRUD Flow via CLI

1. User runs `vym-fyi-client` with a selected client id, for example:
   - `vym-fyi-client links create --client client-a --slug abc123 --target https://example.com`.
2. CLI:
   - Loads `config.yaml`.
   - Selects `clients.client-a`.
   - Resolves `api_key` by substituting any `$(ENV_VAR_NAME)` placeholders with environment variables.
   - Sends a request to `server.base_url` with the resolved API key in headers.
3. CRUD server:
   - Validates the API key and looks up `{tenant_id, role}`.
   - Checks authorization for the requested operation.
   - Executes the DB operation and returns JSON.
   - Emits metrics and tracing spans.

## 6.3 Metrics Flow

1. Both servers expose `GET /metrics` on their HTTP port.
2. Prometheus scrapes these endpoints at regular intervals.
3. Metrics are visualised in Grafana dashboards (e.g. per‑service, per‑route, per‑tenant where applicable).
4. In parallel, OpenTelemetry exports traces and metrics via OTLP to a collector.
