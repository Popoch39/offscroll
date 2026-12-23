#!/usr/bin/env bash
# Regenerates every picture of this proposal. Needs blender (5.x), node and chromium. About 5 minutes on an Intel Arc 140V.
# Usage: src/build.sh [work dir]
set -euo pipefail
src="$(cd "$(dirname "$0")" && pwd)"
work="${1:-$(mktemp -d)}"
mkdir -p "$work"
run() { blender -b --factory-startup -P "$src/$1" -- "${@:2}" | grep -E "done|Error|Traceback" || true; }

node "$src/faces.mjs"
run render.py izzi hero "$work/ha.png" w=1600 h=2000 line=1.55 key=1 fine=1.35 samples=48
run render.py bourdon hero "$work/hb.png" w=1600 h=2000 line=1.55 key=-1 fine=1.35 samples=48
for pose in idle fsmash dair upb; do
  run render.py izzi $pose "$work/izzi-$pose.png" w=1300 h=1000 ppm=318 cz=1.28 cx=0 lens=60 fine=1.15 samples=48
  run render.py bourdon $pose "$work/bourdon-$pose.png" w=1300 h=1000 ppm=236 cz=1.72 cx=0 lens=60 fine=1.15 samples=48
done
for who in izzi bourdon; do for pose in idle fsmash; do
  run render.py $who $pose "$work/sil-$who-$pose.png" w=900 h=900 ppm=160 cz=1.22 cx=0 lens=60 line=0 fine=1 sil='#120818'
done; done
run stage.py "$work" 1.1
node "$src/compose.mjs" "$work"
