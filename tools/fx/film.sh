#!/usr/bin/env bash
# Films every effect into target/fx, for tools/fx/index.html:
#
#   tools/fx/film.sh [take] [scene]
#
# `take` names the folder (default "now"): film one before a change and one after, and the page shows both.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD

take="${1:-now}"
frames="target/fx/frames/$take"
mkdir -p "$frames" "target/fx/$take"
(cd blood && blood run tool_fx_sheet.main --release -- "$root/$frames" "${@:2:1}")
for scene in "$frames"/*${2:-}*/; do
    name="$(basename "$scene")"
    ffmpeg -loglevel error -y -framerate 60 -i "$scene%03d.png" -c:v libx264 -crf 14 -pix_fmt yuv420p \
        "target/fx/$take/$name.mp4" </dev/null
    # Only its own pictures: another scene may be filming next to this one.
    rm -r "$scene"
done
date +%s >"target/fx/stamp"
