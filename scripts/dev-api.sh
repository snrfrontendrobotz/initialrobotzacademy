#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [[ -f .env ]]; then
  set -a
  source .env
  set +a
fi

if [[ -z "${DATABASE_URL:-}" ]]; then
  echo "DATABASE_URL is required. Set it in .env or shell env."
  exit 1
fi

pushd services/api-gateway >/dev/null

sqlx migrate run --source migrations --database-url "$DATABASE_URL"
cargo run

popd >/dev/null
