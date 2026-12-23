#!/usr/bin/env bash
# Regenerates every picture of this proposal. Needs Blender 5.x and ImageMagick. About 30 to 40 minutes on 8 cores.
set -euo pipefail
cd "$(dirname "$0")"
out=..
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
run() { blender -b --factory-startup -P "$1" -- "${@:2}" >"$tmp/log.txt" 2>&1 || { tail -30 "$tmp/log.txt"; exit 1; }; }
font=/usr/share/fonts/noto/NotoSans-Black.ttf

run hero.py A "$out/hero-a.png"
run hero.py B "$out/hero-b.png"
run sheet.py A "$out/poses-a.png"
run sheet.py B "$out/poses-b.png"
run silhouettes.py "$tmp/sil.png"
magick "$tmp/sil.png" -background "#EFEAE0" -flatten "$out/silhouettes.png"
run gameplay.py "$tmp/game.png"
run hud.py "$tmp/hud.png"
magick "$tmp/game.png" "$tmp/hud.png" -gravity south -composite \
  \( -size 260x92 xc:none -fill "#241C3AE6" -draw "roundrectangle 0,0 259,91 40,40" -font "$font" -pointsize 58 -fill "#FFF6E6" -gravity center -annotate +0-2 "3:27" \) \
  -gravity north -geometry +0+36 -composite "$out/gameplay.png"
