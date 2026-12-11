#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if rg -n --glob 'apps/**/*.{ts,tsx,js,jsx,mjs,cjs}' --glob 'packages/**/*.{ts,tsx,js,jsx,mjs,cjs}' '@prisma/client|\bprisma\b'; then
  echo "\nPrisma lint failed: app/package code must not depend on Prisma."
  echo "Use Rust SQLx API in services/api-gateway instead."
  exit 1
fi

if find apps packages -type f -name '*.prisma' | grep -q .; then
  echo "\nPrisma lint failed: .prisma files are not allowed in apps/packages."
  exit 1
fi

echo "Prisma lint passed."
