#!/usr/bin/env bash
# Films how the actions of each fighter flow into each other, into target/motion, for tools/motion/index.html:
#
#   tools/motion/film.sh [take] [fighter] [scene]
#
# `take` names the folder (default "now"): film one before a change and one after, and the page shows both.
# MOTION_FILM names a program built earlier and MOTION_ROOT the copy whose data it films, to compare with an older version.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD

take="${1:-now}"
out="target/motion/$take"
mkdir -p "$out"
program="${MOTION_FILM:-$root/blood/out/motion_film}"
data="${MOTION_ROOT:-$root}"
[ -n "${MOTION_FILM:-}" ] || (cd blood && blood build tool_motion_film.main -o out/motion_film)

# Name, distance of the opponent, keys, and if needed the percent of both and the keys of the opponent: see
# blood/tools/motion_film.
passes="50:- 22:b 50:- 3:J 12:b 3:J 26:b 40:- 40:- 3:J 12:w 3:J 26:w 40:- 40:-"
scenes=(
    "walk_run|90|24:- 50:w 16:- 34:r 26:- 22:l 26:r 8:l 8:r 8:l 8:r 24:- 22:d 20:-"
    "jumps|90|14:- 12:J 16:r 8:rJ 44:- 2:J 40:- 12:J 14:- 6:lJ 50:- 12:J 16:- 30:d 20:-"
    "aerials|90|10:- 2:J 4:- 2:A 42:- 2:J 4:- 2:> 42:- 2:J 4:- 2:< 42:- 10:J 4:- 2:^ 50:- 10:J 6:- 2:v 60:-"
    "ground_moves|90|10:- 2:A 12:- 2:A 14:- 2:A 46:- 3:wA 44:- 3:eA 44:- 3:xA 40:- 14:r 2:rA 50:-"
    "smashes|90|10:- 2:> 66:- 2:^ 66:- 2:v 66:- 30:> 60:-"
    "specials|110|10:- 2:S 100:- 2:rS 80:- 2:dS 90:- 2:uS 110:-"
    # A pummel lasts about 20 frames, hitlag included, and the stick is only read once it is over.
    "throws|11|10:- 2:G 26:- 2:A 28:- 2:A 30:- 3:r 80:-"
    "throw_back|11|10:- 2:G 40:- 3:l 100:-"
    "throw_up|11|10:- 2:G 40:- 3:u 100:-"
    "throw_down|11|10:- 2:G 40:- 3:d 100:-"
    "defence|60|10:- 30:H 2:Hr 40:- 2:Hl 44:- 14:H 2:Hd 34:- 10:J 2:H 50:- 10:J 4:- 2:rH 60:-"
    "hits_fight|12|10:- 2:A 20:- 2:xA 34:- 2:> 100:-"
    "watch_0|40|370:-|0,0|$passes"
    "watch_80|40|370:-|80,80|$passes"
    "watch_150|40|370:-|150,150|$passes"
    "wait|120|1080:-|0,0"
    "ko|14|20:- 2:> 230:-|40,260"
    "far_return|60|6:- 22:l 12:lJ 40:l 3:rJ 40:r 2:uS 60:r 110:-|60,60"
)
film() {
    IFS='|' read -r name gap keys percents answer <<<"$2"
    frames="$out/frames-$1-$name"
    rm -rf "$frames"
    rival=brame
    [ "$1" = brame ] && rival=zibel
    (cd blood && "$program" "$data" "$root/$frames" "$1" "$rival" "$gap" "$keys" "${percents:-30,30}" "$answer")
    cat "$frames"/*.rgba | ffmpeg -loglevel error -y -f rawvideo -pix_fmt rgba -s 800x600 -framerate 60 -i - \
        -c:v libx264 -preset veryfast -crf 14 -pix_fmt yuv420p "$out/$1-$name.mp4"
    rm -r "$frames"
}
for fighter in zibel ghanta brame istra kawara; do
    for scene in "${scenes[@]}"; do
        [[ "$fighter" == *"${2:-}"* && "${scene%%|*}" == *"${3:-}"* ]] || continue
        film "$fighter" "$scene" &
        while [ "$(jobs -r | wc -l)" -ge 4 ]; do wait -n; done
    done
done
wait
date +%s >"target/motion/stamp"
