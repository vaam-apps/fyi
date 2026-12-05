# 9. Architecture Decisions

One record per decision that is hard to reverse. Each says what was decided, why, and what it costs.

## ADR 1: The CRUD API is a CrateStack schema, and the clients are generated

- **Status**: accepted, 2026-12-05.
- **Context**: The CRUD API was hand-written: Axum handlers, a repository, and two hand-written clients (a CLI and a Node binding) that each rebuilt the request and response shapes. Every new operation (expiry, update, delete, tags) meant the same change in four places, and a caller in another service had no typed client to use. The API is small (one resource, links) and its rules are about who may touch which row, which is what a schema with policies states directly.
- **Decision**:
  - `crates/vym-fyi-server-crud/schema.cstack` declares the `Link` model over the existing `short_links` table (`@@map` and `@map` adopt it; no data moves) and the `shorten` procedure. [CrateStack](https://github.com/cratestack/cratestack) 0.22.0 serves the routes: `GET/POST /api/links`, `GET/PATCH/DELETE /api/links/{slug}`, `POST /api/$procs/shorten`. The hand-written handlers and repository code for these are removed.
  - Tenant isolation is a model policy (`tenantId == auth().tenantId`), enforced by the generated SQL on every read, update and delete. The master key reads every tenant's links and writes none.
  - The auth provider is the only hand-written part of the boundary: it turns an API key, or the trusted upstream identity header, into the `auth()` the policies read.
  - `shorten` stays a procedure because a generated create requires the slug, and callers may leave it out; the procedure draws a slug and retries on a collision.
  - The redirect service is not part of the schema. It stays a plain `GET /{slug}` with a read-only connection and one query.
  - The Rust client (through `include_client_schema!`) and the TypeScript client (through `cratestack generate-typescript`) are generated from the same schema; the CLI uses the Rust client and the hand-written Node binding is replaced by the TypeScript client.
- **Consequences**:
  - The wire changes (camelCase fields, CrateStack's error envelope and list filters, `PATCH` semantics): a breaking release, `2.0.0`.
  - Creating a link with a slug that already exists is a 409, also for the same tenant; to change a link, update it. The earlier "create replaces" behaviour is gone.
  - `short_links` gains a `tenant_ref` text column and a trigger that keeps the `tenant_id` uuid, and its foreign key to `tenants`, in step: CrateStack's row policies compare text, not uuid.
  - `sqlx` moves from 0.8 to 0.9, which CrateStack requires. `chrono` leaves the dependency tree (CrateStack's `DateTime` is `jiff`-based), which clears RUSTSEC-2026-0543 (chrono is unmaintained) for good.
  - Two licences enter the graph through CrateStack's dependencies, both permissive: `BlueOak-1.0.0` (`minicbor`, its CBOR codec), which `deny.toml` now allows with the maintainer's approval, and `Apache-2.0 WITH LLVM-exception` (`ar_archive_writer`, a build dependency), which it does not allow yet.
  - A change to the API is a change to `schema.cstack`; `cratestack diff` classifies it as breaking or additive.
- **Alternatives**: keep the hand-written handlers and generate only the clients from an OpenAPI file (rejected: the policies would stay hand-written and could drift from the clients); put the whole service, redirect included, on CrateStack (rejected: the redirect is one indexed read where every microsecond counts, and has no caller identity).
