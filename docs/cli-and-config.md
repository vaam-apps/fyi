# How the CLI and `config.yaml` work

The `vym-fyi-client` CLI and the `config.yaml` file the services and the CLI read. Part of the [developer guide](./README.md).

## CLI and `config.yaml`

The `vym-fyi-client` crate provides a CLI that connects to the CRUD server using API keys defined in a YAML configuration file.

You can use the same YAML structure for:
- Local CLI usage (for example `./config/config.yaml`), and
- The tenants file used by the CRUD server in Docker (`.docker/tenants.yaml`).

### Tenant / client configuration file

At minimum, a config file looks like this:

```yaml
server:
  base_url: http://localhost:8000
  master_api_key: "$(MASTER_API_KEY)"  # optional, for admin operations

clients:
  client-a:
    name: client-a
    api_key: "$(CLIENT_A_SECRET)"
    role: admin

  client-b:
    name: client-b
    api_key: "$(CLIENT_B_SECRET)"
    role: url
```

- `server.base_url`: base URL for the CRUD API.
- `server.master_api_key`: optional master API key used for administrative operations from the CLI (also supports `$(ENV_VAR_NAME)` placeholders).
- `clients`: map of client ids to client configuration; each client corresponds to a tenant (the key, e.g. `client-a`, is used as the tenant name when the CRUD server syncs tenants).
- `name`: human-readable name for the client; typically the same as the key.
- `api_key`: may contain placeholders of the form `$(ENV_VAR_NAME)`; the CLI resolves these using environment variables at runtime.
- `role`:
  - `admin`: full management capabilities for that tenant (intended for automation/ops).
  - `url`: limited scope, mainly for creating and managing links.

To use environment placeholders, export the variables before running anything, for example:

```bash
export MASTER_API_KEY="super-admin-key"
export CLIENT_A_SECRET="client-a-key"
export CLIENT_B_SECRET="client-b-key"
```

### Trusted upstream identity header (optional)

By default a caller of the CRUD server proves who it is with an API key. A deployment that already
has a proxy or gateway in front of the server, one that authenticates callers and writes the
caller's identity into a request header, can let the server trust that header instead, so a service
needs no key of its own. Add a `trusted_identity` section under `server`:

```yaml
server:
  base_url: http://localhost:8000
  trusted_identity:
    header: x-edge-sub            # the header the proxy sets
    trusted_networks:             # only peers inside these CIDR blocks are believed
      - 10.0.0.0/8
      - fd00::/8
    identities:                   # header value -> tenant (a key of `clients`)
      "svc:downloads": client-a
      "svc:reports": client-b

clients:
  client-a: { name: client-a, api_key: "$(CLIENT_A_SECRET)" }
  client-b: { name: client-b, api_key: "$(CLIENT_B_SECRET)" }
```

How a request is decided:

1. A request with an API key is judged by the key alone, as before. A wrong key is refused (403); the
   header does not rescue it.
2. A request without a key is judged by the header, only when `trusted_identity` is configured:
   - no header, or an empty one: 401;
   - the TCP peer is outside `trusted_networks` (or its address is unknown): 401, and the header is ignored;
   - the peer is inside and the value is a key of `identities`: the request acts as that tenant;
   - the peer is inside and the value is not listed: 403.
3. An identity never gets the master scope: it is always one tenant.

The server refuses to start when the section is unusable: a header name that is not valid, or that is
`authorization`, `x-api-key` or `x-client-id`; an empty `trusted_networks`; an entry that is not a CIDR
block; an empty `identities`; or an identity whose tenant is not a key of `clients`. The value is matched
exactly, and an IPv4 peer that arrives mapped into IPv6 is matched as IPv4.

::: warning Enable this only behind a proxy that strips the header
The server cannot tell a header written by your proxy from one written by a client. Turn the mode on
only when every request reaches the server through a proxy that **removes this header from traffic
coming from outside** and sets it itself for authenticated callers. `trusted_networks` is a second
line of defence (a client that reaches the server directly, from an address you did not list, is not
believed), not a replacement: a client inside a listed network can claim any identity. Keep the
server's port closed to everything else, for example with a network policy.
:::

### How the tenants file is used

- In Docker, the CRUD server uses `.docker/tenants.yaml` (mounted as `/config/tenants.yaml` in `compose.yaml`) as its tenant configuration file.
- On startup, the server:
  - Reads `TENANTS_CONFIG_PATH` (points to `/config/tenants.yaml`).
  - Creates tenants in the database for every client id found under `clients`.
  - Deletes any tenants from the database whose name is no longer present in the file.
- You can think of the tenants file as the source of truth for which tenants exist in the system.

If you add a new client entry to `.docker/tenants.yaml` and restart the CRUD container, a new tenant row will be created automatically.

### CLI usage (step by step, noobs welcome)

1. **Prepare a config file for the CLI**

   You can reuse `.docker/tenants.yaml` or create a dedicated file such as `config/config.yaml` with the same structure as shown above.

2. **Export the environment variables for your keys**

   ```bash
   export MASTER_API_KEY="super-admin-key"
   export CLIENT_A_SECRET="client-a-key"
   export CLIENT_B_SECRET="client-b-key"
   ```

3. **Start the stack with Docker Compose**

   From the repository root:

   ```bash
   docker compose up --build
   ```

   This will start:
   - Postgres (`db`)
   - CRUD server (`crud`)
   - Redirect server (`redirect`)

4. **Ping the CRUD server using a client API key**

   From another terminal, still in the repo root:

   ```bash
   cargo run -p vym-fyi-client -- \
     --config .docker/tenants.yaml \
     --client client-a \
     ping
   ```

   What happens:
   - The CLI loads `.docker/tenants.yaml`.
   - It selects `clients.client-a`.
   - It replaces `$(CLIENT_A_SECRET)` with the value of the `CLIENT_A_SECRET` environment variable.
   - It calls `http://localhost:8000/health` with headers:
     - `X-API-Key: client-a-key`
     - `X-Client-Id: client-a`

5. **Ping using the master API key**

   If `MASTER_API_KEY` is set and `server.master_api_key` is configured:

   ```bash
   cargo run -p vym-fyi-client -- \
     --config .docker/tenants.yaml \
     --client client-a \
     --use-master \
     ping
   ```

   In this case, the CLI:
   - Still reads the same config and client entry.
   - Resolves both `api_key` and `master_api_key` env placeholders.
   - Sends `X-API-Key: super-admin-key` instead of the client-specific key.
   - Still sets `X-Client-Id: client-a`, but the server accepts the master key for any client id.

6. **Create a short link from the CLI**

   ```bash
   cargo run -p vym-fyi-client -- \
     --config .docker/tenants.yaml \
     --client client-a \
     links-create \
       --slug promo-2025 \
       --target https://example.com/landing \
       --expires-at 2030-01-01T00:00:00Z \
       --tag campaign
   ```

   - `--slug` is optional: without it the server picks a short random slug, and the answer shows it.
   - A slug that is already taken is a conflict, also for your own tenant: change a link with `links-update`.
   - `--expires-at` (RFC 3339) and `--tag` (a label of your own, at most 64 characters) are optional.

7. **List, change and delete links from the CLI**

   ```bash
   # your links, newest first; filter by tag or active flag
   cargo run -p vym-fyi-client -- --config .docker/tenants.yaml --client client-a \
     links-list --tag campaign --active true --limit 50

   # change what you name; a flag left out stays. --no-expiry and --clear-tag remove them.
   cargo run -p vym-fyi-client -- --config .docker/tenants.yaml --client client-a \
     links-update --slug promo-2025 --target https://example.com/new --no-expiry

   # the slug stops redirecting
   cargo run -p vym-fyi-client -- --config .docker/tenants.yaml --client client-a \
     links-delete --slug promo-2025
   ```

   The commands print the JSON the server answered. They are thin: the CLI calls the Rust client that is
   generated from the server's schema, so it has the same operations and fields as the API below.

All CLI commands follow the same basic pattern:
- You point to a config file with `--config`.
- You choose which client (tenant) to act as with `--client`.
- Optionally you add `--use-master` to use the master API key instead of the client-specific key. The master key reads every tenant's links and writes none.

## HTTP API of the CRUD server

The API is a [CrateStack](https://github.com/cratestack/cratestack) schema, `crates/vym-fyi-server-crud/schema.cstack`
([ADR 1](architecture/09-architecture-decisions.md)). It answers JSON and CBOR: JSON unless the request's `Accept` asks for `application/cbor` (a request with no `Accept`, or `*/*`, gets JSON); it reads either by `Content-Type`.
Every call needs a caller (an API key, or a trusted identity header, see above) and works on the **caller's
own tenant**: another tenant's slug looks exactly like a slug that does not exist.

- `POST /api/$procs/shorten`: create a link. Body `{ "args": { "targetUrl", "slug"?, "expiresAt"?, "tag"? } }`.
  Without a `slug` the server picks one. Answers the link, or 409 if the slug is taken (by anyone).
- `POST /api/links`: create a link with a slug you give (`slug`, `targetUrl`, `expiresAt?`, `tag?`). Answers
  the link, or 409 if the slug is taken.
- `GET /api/links`: list the caller's links. Filter by field, for example `?tag=campaign`; `limit`, `offset`,
  `sort`. Answers an array.
- `GET /api/links/{slug}`: one link, or an error if it is not the caller's.
- `PATCH /api/links/{slug}`: change `targetUrl`, `expiresAt`, `tag` or `isActive`. A field left out stays;
  `null` clears `expiresAt` or `tag`. Answers the link.
- `DELETE /api/links/{slug}`: delete the link; the slug stops redirecting. Answers an empty body.

`expiresAt` must be in the future on every create and update (a past one is a 400), and a `tag` is trimmed (a blank one clears it) and refused when it holds a control character or is longer than 64 characters.

A link is `{ slug, tenantId, targetUrl, isActive, expiresAt, tag, createdAt }`. After `expiresAt`, or once the
link is inactive or deleted, the redirect service answers 404 (its answers are cached by clients for up to a
minute, `Cache-Control: max-age=60`). A `tag` is a label the caller chooses to group and find its own links.

## Clients

Both clients are generated from the schema, so they cannot drift from the server.

- **Rust**: `vym-fyi-client` (`src/lib.rs`) includes the schema with `include_client_schema!`; the CLI uses it.
- **TypeScript**: `ci/typescript-client.sh` generates the package (`@vaam-apps/fyi-client`) with
  `cratestack generate-typescript` and type-checks it; CI runs it on every pull request. Publishing it to npm is not
  wired yet.
