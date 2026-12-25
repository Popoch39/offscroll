#!/usr/bin/env bash
# Films a spike of each fighter, with its sound, next to the same blow when it does not spike, into target/spikes:
#
#   tools/spikes/film.sh [take] [scene]
#
# `take` names the folder (default "now"). See blood/tools/spike_film for the names of the scenes.
# SPIKE_FILM names a program built earlier and SPIKE_ROOT the copy whose data it films, to compare with an older version.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD

out="$root/target/spikes/${1:-now}"
mkdir -p "$out"
program="${SPIKE_FILM:-$root/blood/out/spike_film}"
[ -n "${SPIKE_FILM:-}" ] || (cd blood && blood build tool_spike_film.main -o out/spike_film)
(cd blood && "$program" "${SPIKE_ROOT:-$root}" "$out" "${2:-}")

for picture in "$out"/*${2:-}*.rgba; do
    name="$(basename "$picture" .rgba)"
    ffmpeg -loglevel error -y -f rawvideo -pix_fmt rgba -s 1280x720 -framerate 60 -i "$picture" -i "$out/$name.wav" \
        -c:v libx264 -preset slow -crf 16 -pix_fmt yuv420p -c:a aac -b:a 256k "$out/$name.mp4"
    rm "$picture"
done
