#!/usr/bin/env bash
# Runs the tests that have not passed yet with what they test now: the code they reach and, when they read files, data/
# and assets/. Blood remembers what passed in its dev builds only, so `blood test --release` plays everything again.
#
#   tools/test_changed.sh                 every package
#   tools/test_changed.sh content view    these ones
#   tools/test_changed.sh --list [...]    print what would run
#
# What passed is kept in $PASSED_TESTS, or inside .git for all the worktrees. The hash of the same code can still differ
# from one Blood store to another, after other edits: those tests only run once more.
# For a full run whatever passed before: `blood test --release --timeout 400`, as tools/release.sh does.
set -euo pipefail
export LC_ALL=C
cd "$(git rev-parse --show-toplevel)/blood"

die() { echo "test_changed: $*" >&2; exit 1; }

list=false
if [[ ${1:-} == --list ]]; then list=true; shift; fi
wanted=$(IFS='|'; echo "$*")

passed=${PASSED_TESTS:-$(git rev-parse --path-format=absolute --git-common-dir)/offscroll-passed-tests}
touch "$passed"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# Of the files that exist, tracked or not. A deleted one leaves the list, so it counts as a change.
hash_files() { git ls-files -z --cached --others --exclude-standard -- "$@" | { xargs -0 sha256sum 2> /dev/null || true; } | sha256sum | cut -c 1-16; }

# "<hash of the code it reaches> <name>" of each test, for these targets.
tests_of() {
    blood test "$@" --list --json > "$work/json" || { blood check; die "blood cannot list the tests"; }
    grep -o '"name":"[^"]*","id":"[^"]*","depth":[0-9]*,"reason":"[A-Za-z]*","cone":"[0-9a-f]*"' "$work/json" |
        sed -E 's/^"name":"([^"]*)".*"cone":"([0-9a-f]*)"$/\2 \1/' > "$work/tests"
    # A name that this does not read would be a test that never runs.
    grep -q "\"listed\":$(($(wc -l < "$work/tests")))," "$work/json" || die "cannot read the list of tests"
    cat "$work/tests"
}

# One line per test: everything that can change its result, then its name.
state() {
    local around content
    # The C sources, the shaders and the manifests are outside of the hash that Blood gives.
    around=$({ blood --version; cat vendor/wgpu/version 2> /dev/null || true; hash_files . ':!*.blood' ':!*.md'; hash_files '*package.blood' '*workspace.blood'; } | sha256sum | cut -c 1-16)
    content=$(hash_files ../data ../assets)
    tests_of > "$work/all"
    tests_of std.sys.SystemFs --all-reaching > "$work/readers"
    awk -v around="$around" -v content="$content" '
        { cone = $1; name = substr($0, length($1) + 2) }
        FILENAME == ARGV[1] { reads[name] = 1; next }
        { print cone, around, (name in reads ? content : "-"), name }' "$work/readers" "$work/all" |
        { if [[ -n $wanted ]]; then grep -E "^[^ ]+ [^ ]+ [^ ]+ ($wanted)\." || die "no test in $wanted"; else cat; fi; }
}

state > "$work/before"
grep -vxFf "$passed" "$work/before" > "$work/todo" || true
count=$(($(wc -l < "$work/todo")))
echo "$count of $(($(wc -l < "$work/before"))) tests to run, the others passed with the same code and data"
cut -d ' ' -f 4- "$work/todo" > "$work/names"
if $list; then cat "$work/names"; exit 0; fi
[[ $count -gt 0 ]] || exit 0

names=()
while IFS= read -r name; do names+=("$name"); done < "$work/names"
status=0
blood test "${names[@]}" --all-reaching --release --timeout 400 2>&1 | tee "$work/output" || status=$?

# After a red run, what passed still counts, if the report names every test that did not.
sed -nE 's/^(.+) \(depth [0-9]+, [A-Za-z]+\) release$/\1/p' "$work/output" | sort -u > "$work/failed"
failed=$(($(wc -l < "$work/failed")))
grep -q " picked=$count executed=$count passed=$((count - failed)) failed=$failed skipped=0 refused=0" <(sed 's/^/ /' "$work/output") ||
    die "cannot read the report, so nothing is remembered"
# Neither does what was edited during the run.
state > "$work/after"
grep -xFf "$work/after" "$work/todo" |
    awk 'FILENAME == ARGV[1] { failed[$0] = 1; next } { name = $0; sub(/^[^ ]+ [^ ]+ [^ ]+ /, "", name) } !(name in failed)' "$work/failed" - \
        >> "$passed" || true
exit "$status"
