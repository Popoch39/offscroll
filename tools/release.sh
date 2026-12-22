#!/usr/bin/env bash
# Makes a release: checks, version, CHANGELOG.md, commit and tag. Pushes nothing.
#
#   tools/release.sh              version deduced from the commits since the last tag
#   tools/release.sh 0.4.0        version given
#   tools/release.sh --dry-run    print the version and its notes, change nothing
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

die() { echo "release: $*" >&2; exit 1; }

dry_run=false
version=
for arg in "$@"; do
    case $arg in
        --dry-run) dry_run=true ;;
        [0-9]*.[0-9]*.[0-9]*) version=$arg ;;
        *) die "unknown argument: $arg" ;;
    esac
done

last_tag=$(git describe --tags --abbrev=0 --match 'v[0-9]*') || die "no version tag to start from"
range="$last_tag..HEAD"
repo_url=https://github.com/Popoch39/offscroll

# Commits, sorted by changelog section.
breaking= added= fixed= balance= art= performance=
pattern='^([a-z]+)(\(([a-z0-9-]+)\))?(!)?: (.+)$'
while IFS=$'\t' read -r hash title; do
    [[ $title =~ $pattern ]] || continue
    type=${BASH_REMATCH[1]} scope=${BASH_REMATCH[3]} bang=${BASH_REMATCH[4]} text=${BASH_REMATCH[5]}
    line="- ${scope:+**$scope**: }${text^} ([$hash]($repo_url/commit/$hash))"$'\n'
    if [[ -n $bang ]] || git show -s --format=%b "$hash" | grep -q '^BREAKING[ -]CHANGE: '; then
        breaking+=$line
        # Counted for the version below, listed once.
        [[ $type == feat ]] && has_feature=true
        continue
    fi
    case $type in
        feat) added+=$line; has_feature=true ;;
        fix) fixed+=$line ;;
        balance) balance+=$line ;;
        art) art+=$line ;;
        perf) performance+=$line ;;
    esac
done < <(git log --no-merges --reverse --format='%h%x09%s' "$range")

if [[ -z $version ]]; then
    [[ -n $breaking$added$fixed$balance$art$performance ]] || die "nothing to release since $last_tag"
    IFS=. read -r major minor patch <<< "${last_tag#v}"
    if [[ -n $breaking && $major -gt 0 ]]; then
        version=$((major + 1)).0.0
    elif [[ -n $breaking || ${has_feature:-false} == true ]]; then
        version=$major.$((minor + 1)).0
    else
        version=$major.$minor.$((patch + 1))
    fi
fi
tag=v$version
! git rev-parse -q --verify "refs/tags/$tag" > /dev/null || die "$tag already exists"

notes=
section() { [[ -z $2 ]] || notes+="### $1"$'\n\n'"$2"$'\n'; }
section 'Breaking changes' "$breaking"
section 'Added' "$added"
section 'Fixed' "$fixed"
section 'Balance' "$balance"
section 'Art' "$art"
section 'Performance' "$performance"

echo "$last_tag -> $tag"
echo
printf '%s' "$notes"
if $dry_run; then exit 0; fi

[[ $(git branch --show-current) == main ]] || die "not on main"
git diff --quiet HEAD || die "uncommitted changes"
# The repository is public: a pushed email stays public.
[[ $(git var GIT_COMMITTER_IDENT) == *@users.noreply.github.com\>* ]] ||
    die "git would publish a private email. Fix: git config user.email $(git log -1 --format=%ae)"

cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

sed -i "/^\[workspace\.package\]/,/^\[/ s/^version = .*/version = \"$version\"/" Cargo.toml
cargo update --workspace --offline --quiet
new=$(mktemp)
trap 'rm -f "$new"' EXIT
{
    sed '/^## /,$d' CHANGELOG.md
    printf '## [%s](%s/compare/%s...%s) - %s\n\n%s' "$version" "$repo_url" "$last_tag" "$tag" "$(date +%F)" "$notes"
    sed -n '/^## /,$p' CHANGELOG.md
} > "$new"
cat "$new" > CHANGELOG.md

git commit --quiet -m "chore(release): $tag" -- Cargo.toml Cargo.lock CHANGELOG.md
# Without --cleanup, git drops the "###" headings as comments.
git tag -a "$tag" --cleanup=whitespace -m "Offscroll $version"$'\n\n'"$notes"

cat <<EOF

$tag is ready. To publish it:
  git push --follow-tags origin main
  gh release create $tag --verify-tag --notes-from-tag --title "Offscroll $version"
EOF
