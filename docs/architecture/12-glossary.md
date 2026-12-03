# 12. Glossary

- **Tenant**: logical client of the system; owns short links and API keys.
- **Client (CLI)**: entry in `config.yaml` corresponding to a tenant and an API key.
- **Slug**: short identifier in a URL, mapped to a target URL.
- **CRUD server**: `vym-fyi-server-crud` binary exposing the management API.
- **Redirect server**: `vym-fyi-server-redirect` binary resolving and redirecting short URLs.
- **API key**: secret used to authenticate a client; bound to a tenant and role.
- **/metrics**: HTTP endpoint exposing Prometheus‑compatible metrics.
- **OTLP**: OpenTelemetry protocol for exporting traces and metrics to a collector.
