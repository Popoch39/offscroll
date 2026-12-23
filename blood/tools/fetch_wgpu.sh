#!/bin/sh
# Downloads wgpu-native, the C library of the renderer, into blood/vendor/wgpu. Run it once per clone.
# A Blood package may only use files of its own directory, so render/vendor/wgpu holds the same files as hard links.
set -eu

version=v29.0.1.1
archive=wgpu-linux-x86_64-release.zip
sha256=95a4d90c071005a98d03eab348beaa6b07e16eb00d1dcdb9f8348f75eb97ec5a

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
target=$root/vendor/wgpu
link() {
    mkdir -p "$root/render/vendor"
    rm -rf "$root/render/vendor/wgpu"
    cp -al "$target" "$root/render/vendor/wgpu"
}

if [ "$(cat "$target/wgpu-native-meta/wgpu-native-git-tag" 2>/dev/null)" = "$version" ]; then
    link
    echo "wgpu-native $version is already in $target"
    exit 0
fi

mkdir -p "$root/vendor"
work=$(mktemp -d "$root/vendor/wgpu.XXXXXX")
trap 'rm -rf "$work"' EXIT
curl -fsSL "https://github.com/gfx-rs/wgpu-native/releases/download/$version/$archive" -o "$work/$archive"
echo "$sha256  $work/$archive" | sha256sum -c -
mkdir "$work/content"
unzip -q "$work/$archive" -d "$work/content"
# Only the static library is left, so the game links it into its executable, as the Rust one does.
rm "$work/content/lib/libwgpu_native.so"
rm -rf "$target"
mv "$work/content" "$target"
link
echo "wgpu-native $version is in $target"
