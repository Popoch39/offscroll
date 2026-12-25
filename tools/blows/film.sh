#!/usr/bin/env bash
# Films how each fighter takes every kind of blow, twice in a row, into target/blows:
#
#   tools/blows/film.sh [take] [fighter] [blow]
#
# `take` names the folder (default "now"). Each blow is one video: see blood/tools/blow_film for their names.
# BLOW_FILM names a program built earlier and BLOW_ROOT the copy whose data it films, to compare with an older version.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD

out="target/blows/${1:-now}"
mkdir -p "$out"
program="${BLOW_FILM:-$root/blood/out/blow_film}"
data="${BLOW_ROOT:-$root}"
[ -n "${BLOW_FILM:-}" ] || (cd blood && blood build tool_blow_film.main -o out/blow_film)

for fighter in zibel ghanta brame istra kawara; do
    [[ "$fighter" == *"${2:-}"* ]] || continue
    frames="$out/frames-$fighter"
    rm -rf "$frames"
    (cd blood && "$program" "$data" "$root/$frames" "$fighter" "${3:-}")
    for blow in "$frames"/*/; do
        cat "$blow"*.rgba | ffmpeg -loglevel error -y -f rawvideo -pix_fmt rgba -s 560x480 -framerate 60 -i - \
            -c:v libx264 -preset veryfast -crf 14 -pix_fmt yuv420p "$out/$fighter-$(basename "$blow").mp4"
    done
    rm -r "$frames"
done
