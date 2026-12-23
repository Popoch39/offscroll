#!/bin/sh
# Installs the Blood compiler of this project into a folder, checked against a known hash. For the release workflow: on
# your own machine, use the installer of Blood.
#
#   tools/fetch_blood.sh FOLDER
set -eu

version=0.0.19
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
. "$root/tools/fetch.sh"

case $(this_system) in
    linux) host=linux-x86_64 sha256=1ed9c1a22f26a5de04901a0cd2ac4e5dc86fc74dc1151231d30cc01f88a1b9c8 ;;
    macos) host=macos-arm64 sha256=7cbb55dae59d7224e2d1fb1c6a204a4d360105c258f7a8a0e463637ced922128 ;;
    *) echo "Blood $version has no compiler for this system" >&2; exit 2 ;;
esac
mkdir -p "$1"
download "https://github.com/anomalyco/blood/releases/download/v$version/blood-$version-$host.tar.gz" "$sha256" "$1/blood.tar.gz"
tar -xzf "$1/blood.tar.gz" -C "$1"
rm "$1/blood.tar.gz"
