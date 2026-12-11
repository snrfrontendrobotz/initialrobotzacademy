#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

PATTERN='bg-cosmic-|text-cosmic-|#[0-9A-Fa-f]{3,8}\b|rgb\(|hsl\('

if rg -n "$PATTERN" \
  --glob 'apps/**/*.{ts,tsx,js,jsx}' \
  --glob 'packages/ui/src/components/**/*.{ts,tsx,js,jsx}' \
  --glob 'packages/ui/src/providers/**/*.{ts,tsx,js,jsx}' \
  --glob '!apps/**/dist/**' \
  --glob '!apps/**/.next/**' \
  --glob '!apps/**/out/**'; then
  echo "\nColor lint failed: semantic tokens only in component code."
  echo "Move color values/classes into token/theme CSS files."
  exit 1
fi

echo "Color lint passed."
