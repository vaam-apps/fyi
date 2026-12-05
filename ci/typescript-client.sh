#!/usr/bin/env bash
# Generate the TypeScript client from the CRUD server's schema, and type-check it.
#
#   ci/typescript-client.sh [OUT_DIR]     OUT_DIR defaults to target/typescript-client
#
# The client is generated, never committed: the schema is the source. Publishing it as an npm package
# is `npm publish` in OUT_DIR; the package name is set below.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-$root/target/typescript-client}
# The generator is the CrateStack release the server is built with (Cargo.toml of the crud crate).
cratestack_version=0.22.0

rm -rf "$out"
npx --yes "@cratestack/cli@${cratestack_version}" generate-typescript \
  --schema "$root/crates/vym-fyi-server-crud/schema.cstack" \
  --out "$out" \
  --package-name "@vaam-apps/fyi-client"

cd "$out"
npm install --no-audit --no-fund
npx tsc --noEmit
echo "ok: the TypeScript client of crates/vym-fyi-server-crud/schema.cstack type-checks in $out"
