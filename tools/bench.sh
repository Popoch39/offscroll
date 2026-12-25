#!/usr/bin/env bash
# Benchmarks the game once the machine is quiet, so that the figures count. One benchmark at a time over every worktree.
#
#   tools/bench.sh                                20 seconds without a window
#   tools/bench.sh --bench 20                     other options of the game
#   GAME=/path/of/another/game tools/bench.sh     another build, to compare with
#
# Waits up to WAIT=900 seconds for other programs to leave the processor alone, and measures again when they come back
# during the run. The exit status is the one of the game, or 75 when the machine never stayed quiet for long enough.
set -euo pipefail

game=${GAME:-$(dirname "$0")/../blood/out/game}
(($# > 0)) || set -- --bench-offscreen --bench 20
[[ -x $game ]] || { echo "bench: no game at $game, run make build" >&2; exit 2; }

# Only Linux tells how busy the machine is, and the game only rejects a run there.
if [[ ! -r /proc/stat ]] || ! command -v flock > /dev/null; then exec "$game" "$@"; fi

# Share of the processor used over 3 seconds, in percent.
busy() {
    local before after total=0 i
    read -r -a before < /proc/stat
    sleep 3
    read -r -a after < /proc/stat
    for i in {1..8}; do total=$((total + after[i] - before[i])); done
    echo $((100 - 100 * (after[4] + after[5] - before[4] - before[5]) / total))
}

# The Makefile takes the same lock, shared, for checks, builds and tests: none starts during a benchmark.
exec 9> "${XDG_RUNTIME_DIR:-/tmp}/offscroll-bench.lock"
deadline=$((SECONDS + ${WAIT:-900}))
rejected=0 told=-60
while ((SECONDS < deadline)); do
    if flock -w 30 9; then
        # The game tolerates 10 %.
        if (($(busy) < 8)); then
            status=0
            report=$("$game" "$@" 2>&1 9>&-) || status=$?
            if [[ $report != *'NOT VALID'* ]]; then
                echo "$report"
                echo "bench: $SECONDS s in all, $rejected runs rejected" >&2
                exit "$status"
            fi
            rejected=$((rejected + 1))
        fi
        flock -u 9
        sleep 5
    fi
    if ((SECONDS >= told + 60)); then
        told=$SECONDS
        echo "bench: waiting for a quiet machine. Busiest now (%, since, program):" >&2
        ps -eo pcpu=,etime=,args= --sort=-pcpu | head -n 3 | cut -c 1-120 >&2 || true
    fi
done
echo "bench: the machine was never quiet, $rejected runs rejected. Try again later, or raise WAIT" >&2
exit 75
