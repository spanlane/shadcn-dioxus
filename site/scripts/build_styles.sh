#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SITE_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

if [ -n "${TAILWINDCSS_BIN:-}" ]; then
  TAILWINDCSS="$TAILWINDCSS_BIN"
elif command -v tailwindcss >/dev/null 2>&1; then
  TAILWINDCSS="$(command -v tailwindcss)"
elif [ -x "$SITE_DIR/node_modules/.bin/tailwindcss" ]; then
  TAILWINDCSS="$SITE_DIR/node_modules/.bin/tailwindcss"
else
  echo "error: tailwindcss CLI not found (set TAILWINDCSS_BIN or install tailwindcss on PATH)" >&2
  exit 1
fi

STYLES=(vega nova maia lyra mira sera luma rhea)

mkdir -p "$SITE_DIR/assets/styles"

cd "$SITE_DIR"

"$TAILWINDCSS" -i "$SITE_DIR/assets/input.css" -o "$SITE_DIR/assets/tailwind.css" --minify

for style in "${STYLES[@]}"; do
  "$TAILWINDCSS" \
    -i "$SITE_DIR/assets/styles/input-style-${style}.css" \
    -o "$SITE_DIR/assets/styles/style-${style}.css" \
    --minify
done

echo "build_styles: compiled assets/tailwind.css and ${#STYLES[@]} per-style stylesheets under assets/styles/"
