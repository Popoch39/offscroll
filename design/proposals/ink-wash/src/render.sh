#!/usr/bin/env bash
# Regenerates every image of the proposal. Usage: ./render.sh [scene ...]
set -euo pipefail
src="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# scene:file:width:height
targets=(heroA:hero-a:1600:2000 heroB:hero-b:1600:2000 posesA:poses-a:2400:1000 posesB:poses-b:2400:1000 silhouettes:silhouettes:1600:900 gameplay:gameplay:2560:1440)

for target in "${targets[@]}"; do
  IFS=: read -r scene name width height <<<"$target"
  if (($#)) && [[ " $* " != *" $scene "* ]]; then continue; fi
  # --disable-gpu: the drawing is pure CPU canvas, and headless GPU processes proved unstable.
  chromium --headless=new --disable-gpu --no-first-run --hide-scrollbars --force-device-scale-factor=1 \
    --user-data-dir="$tmp/$scene" --window-size="$width,$height" --timeout=120000 \
    --screenshot="$src/../$name.png" "file://$src/index.html?scene=$scene" 2>/dev/null
  echo "$name.png"
done
