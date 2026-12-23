#!/bin/sh
# Downloads wgpu-native, the C library of the renderer, into blood/vendor/wgpu. Run it once per clone.
# A Blood package may only use files of its own directory, so render/vendor/wgpu holds the same files.
#
#   tools/fetch_wgpu.sh           for this machine
#   tools/fetch_wgpu.sh windows   for another system: linux, macos or windows
set -eu

version=v29.0.1.1
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
. "$root/tools/fetch.sh"

system=${1:-$(this_system)}
# One library is left, so the linker has no choice: the static one, except on Windows, where the static one would need
# a long list of system libraries.
case $system in
    linux)
        archive=wgpu-linux-x86_64-release.zip
        sha256=95a4d90c071005a98d03eab348beaa6b07e16eb00d1dcdb9f8348f75eb97ec5a
        unused=libwgpu_native.so ;;
    macos)
        archive=wgpu-macos-aarch64-release.zip
        sha256=a5797a37b1adf720bcd5dcffb291edbbd5b7b14be0a3874c28e6393a655a7a3e
        unused=libwgpu_native.dylib ;;
    windows)
        archive=wgpu-windows-x86_64-msvc-release.zip
        sha256=7e67d7445c42aeb85e30f88930fd8d7d83ee769e3390aeb1ada75ebf3cf78132
        unused=wgpu_native.lib ;;
    *) echo "unknown system: $system" >&2; exit 2 ;;
esac

target=$root/vendor/wgpu
# Clones made before the other systems hold the Linux library, without this mark.
if [ "$(cat "$target/version" 2>/dev/null)" = "$version $system" ]; then
    share "$target" "$root/render/vendor/wgpu"
    echo "wgpu-native $version for $system is already in $target"
    exit 0
fi

mkdir -p "$root/vendor"
work=$(mktemp -d "$root/vendor/wgpu.XXXXXX")
trap 'rm -rf "$work"' EXIT
download "https://github.com/gfx-rs/wgpu-native/releases/download/$version/$archive" "$sha256" "$work/$archive"
mkdir "$work/content"
unzip -q "$work/$archive" -d "$work/content"
rm "$work/content/lib/$unused"
echo "$version $system" > "$work/content/version"
rm -rf "$target"
mv "$work/content" "$target"
share "$target" "$root/render/vendor/wgpu"
echo "wgpu-native $version for $system is in $target"
