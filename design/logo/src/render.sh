#!/usr/bin/env bash
# Regenerates the logo studies. Usage: ./render.sh [name ...]
set -euo pipefail
src="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

names=("$@")
if ((!$#)); then names=(undried undriedIcon inkfall inkfallIcon offscroll offscrollIcon); fi
for name in "${names[@]}"; do
  size=1600,700
  if [[ $name == *Icon ]]; then size=600,600; fi
  chromium --headless=new --disable-gpu --no-first-run --hide-scrollbars --force-device-scale-factor=1 \
    --user-data-dir="$tmp/$name" --window-size="$size" --timeout=60000 \
    --screenshot="$src/../$name.png" "file://$src/index.html?logo=$name" 2>/dev/null
  echo "$name.png"
done
