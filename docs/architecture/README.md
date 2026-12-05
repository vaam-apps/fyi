# Architecture (arc42)

This document follows the Arc42 structure and describes the architecture of `vymalo-fyi`: a small, multi‑tenant URL shortener implemented purely in Rust.

The system consists of:

- `vym-fyi-server-redirect`: redirect server (read‑only access to Postgres).
- `vym-fyi-server-crud`: CRUD/API server (read/write access to Postgres).
- `vym-fyi-client`: CLI tool that talks to the CRUD server using API keys from `config.yaml`.
- `vym-fyi-model`: shared models and telemetry utilities.
- `vym-fyi-healthcheck`: simple health probe used in containers.

The services are packaged as containers and deployed on Kubernetes using the existing Dockerfile and Helm charts under `charts/`.

| File                                                         | Section                     |
| ------------------------------------------------------------ | --------------------------- |
| [01-introduction-and-goals.md](01-introduction-and-goals.md) | 1. Introduction and Goals   |
| [02-constraints.md](02-constraints.md)                       | 2. Architecture Constraints |
| [03-context-and-scope.md](03-context-and-scope.md)           | 3. System Scope and Context |
| [04-solution-strategy.md](04-solution-strategy.md)           | 4. Solution Strategy        |
| [05-building-block-view.md](05-building-block-view.md)       | 5. Building Block View      |
| [06-runtime-view.md](06-runtime-view.md)                     | 6. Runtime View             |
| [07-deployment-view.md](07-deployment-view.md)               | 7. Deployment View          |
| [08-crosscutting-concepts.md](08-crosscutting-concepts.md)   | 8. Cross‑Cutting Concepts   |
| [09-architecture-decisions.md](09-architecture-decisions.md) | 9. Architecture Decisions   |
| [12-glossary.md](12-glossary.md)                             | 12. Glossary                |

The decisions are in section 9, one record each. The glossary, section 9 in the earlier single page, is file 12, as in the arc42 template.
