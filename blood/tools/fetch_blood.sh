#!/bin/sh
# Installs the Blood compiler of this project into a folder, checked against a known hash. For the release workflow: on
# your own machine, use the installer of Blood.
#
#   tools/fetch_blood.sh FOLDER
set -eu

version=0.0.23
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
. "$root/tools/fetch.sh"

case $(this_system) in
    linux) host=linux-x86_64 sha256=22bc7b4896607dfc0d69dab91db54416b94367b81646e77d12054f682866ec9a ;;
    macos) host=macos-arm64 sha256=f211878a859e2c230a952092a10b07979783afc18d68ab321f4ea927c3e34355 ;;
    *) echo "Blood $version has no compiler for this system" >&2; exit 2 ;;
esac
mkdir -p "$1"
download "https://github.com/anomalyco/blood/releases/download/v$version/blood-$version-$host.tar.gz" "$sha256" "$1/blood.tar.gz"
tar -xzf "$1/blood.tar.gz" -C "$1"
rm "$1/blood.tar.gz"
