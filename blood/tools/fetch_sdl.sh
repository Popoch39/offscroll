#!/bin/sh
# Puts SDL3 into blood/platform/vendor/sdl, as include/ and lib/.
#
#   tools/fetch_sdl.sh            for this machine
#   tools/fetch_sdl.sh windows    for another system: macos (needs a Mac) or windows
#   tools/fetch_sdl.sh linux      builds it from its sources, for a release. To develop, use the package of the system.
set -eu

version=3.4.22
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
. "$root/tools/fetch.sh"

system=${1:-$(this_system)}
target=$root/platform/vendor/sdl
if [ "$(cat "$target/version" 2>/dev/null)" = "$version $system" ]; then
    echo "SDL $version for $system is already in $target"
    exit 0
fi

mkdir -p "$root/platform/vendor"
work=$(mktemp -d "$root/platform/vendor/sdl.XXXXXX")
trap 'rm -rf "$work"' EXIT
releases=https://github.com/libsdl-org/SDL/releases/download/release-$version
content=$work/content
mkdir -p "$content/include" "$content/lib"
case $system in
    linux)
        download "$releases/SDL3-$version.tar.gz" \
            60311d7eb782ba4db8dcf29c01c25e04071973a464a31dd96016dcdbe3ec9427 "$work/sdl.tar.gz"
        tar -xzf "$work/sdl.tar.gz" -C "$work"
        cmake -S "$work/SDL3-$version" -B "$work/build" -G Ninja -DCMAKE_BUILD_TYPE=Release \
            -DSDL_TESTS=OFF -DSDL_STATIC=OFF
        cmake --build "$work/build"
        cp -R "$work/SDL3-$version/include/SDL3" "$content/include/SDL3"
        # Two copies, for the linker and for the game: Blood refuses links inside a package.
        cp -L "$work/build/libSDL3.so.0" "$content/lib/libSDL3.so.0"
        cp -L "$work/build/libSDL3.so.0" "$content/lib/libSDL3.so" ;;
    macos)
        download "$releases/SDL3-$version.dmg" \
            9f5e89a9280b25ed82fc74f647d56fc75e5aac10da3e79851db43c9725365231 "$work/sdl.dmg"
        mkdir "$work/disk"
        hdiutil attach -quiet -nobrowse -readonly -mountpoint "$work/disk" "$work/sdl.dmg"
        framework=$work/disk/SDL3.xcframework/macos-arm64_x86_64/SDL3.framework
        trap 'hdiutil detach -quiet "$work/disk"; rm -rf "$work"' EXIT
        cp -RL "$framework/Headers" "$content/include/SDL3"
        cp -L "$framework/SDL3" "$content/lib/libSDL3.dylib"
        hdiutil detach -quiet "$work/disk"
        trap 'rm -rf "$work"' EXIT
        # A game built here finds the library where it is. tools/package.sh changes that for the players.
        chmod u+w "$content/lib/libSDL3.dylib"
        install_name_tool -id "$target/lib/libSDL3.dylib" "$content/lib/libSDL3.dylib"
        codesign --force --sign - "$content/lib/libSDL3.dylib" ;;
    windows)
        download "$releases/SDL3-devel-$version-VC.zip" \
            8e2abf2c6a0d91593b1cc9af6da5368f916da7fc8defae1bb1921247ba30954b "$work/sdl.zip"
        unzip -q "$work/sdl.zip" -d "$work"
        cp -R "$work/SDL3-$version/include/SDL3" "$content/include/SDL3"
        cp "$work/SDL3-$version/lib/x64/SDL3.dll" "$work/SDL3-$version/lib/x64/SDL3.lib" "$content/lib" ;;
    *) echo "unknown system: $system" >&2; exit 2 ;;
esac
echo "$version $system" > "$content/version"
rm -rf "$target"
mv "$content" "$target"
echo "SDL $version for $system is in $target"
