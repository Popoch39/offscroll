#!/usr/bin/env bash
# Films the demonstrations of the combo trials of a fighter, into target/combos/<fighter>:
#
#   tools/motion/film_routes.sh <fighter> [part of a name]
#
# One video for each route, and next to it a sheet of its contacts, of what happens between them and of how it ends, to
# judge its rhythm and its journey without watching the video.
# ROUTES_ROOT names the copy whose data it films, to watch candidates before they are written in data/routes, and MOTION_FILM a
# program built earlier.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
data="${ROUTES_ROOT:-$root}"
fighter="$1"
out="$root/target/combos/$fighter"
mkdir -p "$out"
program="${MOTION_FILM:-$root/blood/out/motion_film}"
[ -n "${MOTION_FILM:-}" ] || (cd blood && blood build tool_motion_film.main -o out/motion_film)

film() {
    slug=$(tr 'A-Z ' 'a-z-' <<<"$1" | tr -cd 'a-z0-9-')
    frames="$out/frames-$slug"
    rm -rf "$frames"
    "$program" route "$data" "$frames" "$fighter" "$1" >"$out/$slug.txt"
    cat "$frames"/*.rgba | ffmpeg -loglevel error -y -f rawvideo -pix_fmt rgba -s 1280x720 -framerate 60 -i - \
        -c:v libx264 -preset veryfast -crf 18 -pix_fmt yuv420p "$out/$slug.mp4"
    rm -r "$frames"
    # A quill that lands in the same tick as another gives one picture.
    grep -E ' (hit|grabbed)$' "$out/$slug.txt" | cut -d' ' -f1 | uniq >"$out/$slug.contacts"
    # Three pictures after the last contact, for the launch.
    pick=$(awk 'NR > 1 { print int((last + $1) / 2) } { print; last = $1 } END { print last + 12; print last + 30; print last + 60 }' \
        "$out/$slug.contacts" | sort -nu)
    rows=$((($(wc -l <<<"$pick") + 3) / 4))
    pick=$(sed 's/.*/eq(n,&)/' <<<"$pick" | paste -sd+)
    ffmpeg -loglevel error -y -i "$out/$slug.mp4" -vf "select='$pick',scale=480:-1,tile=4x$rows" -fps_mode vfr -frames:v 1 "$out/$slug.png"
}
rg -o 'name: "([^"]+)"' -r '$1' "$data/data/routes/$fighter.ron" | while read -r name; do
    [[ "$name" == *"${2:-}"* ]] && film "$name" </dev/null || true
done
