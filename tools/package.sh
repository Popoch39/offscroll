#!/usr/bin/env bash
# Puts a built game, its data and its libraries into the archive that players download, in dist/.
#
#   tools/package.sh VERSION EXECUTABLE
#
# Packages for the system it runs on. Players need nothing else, so a Linux build must come from an old enough system:
# the release workflow does it on Ubuntu.
set -euo pipefail

version=${1#v}
game=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
cd "$(git rev-parse --show-toplevel)"
sdl=blood/platform/vendor/sdl/lib
. blood/tools/fetch.sh

system=$(this_system)
case $system in
    linux) name=offscroll-$version-linux-x86_64 ;;
    macos) name=offscroll-$version-macos-arm64 ;;
    windows) name=offscroll-$version-windows-x86_64 ;;
esac
folder=dist/$name
rm -rf "$folder"
mkdir -p "$folder"

# bring_content FOLDER GAME: data/ and assets/ for the players. GAME compresses the pictures into one file that takes the
# place of the PNG pages, so that the first launch does not have to.
bring_content() {
    cp -R data assets "$1/"
    # The game only takes the file beside the atlas.ron it was made with. The layout alone does not name the pictures.
    (cd "$1/assets" && cksum atlas-*.png | sed 's|^|// |' >> atlas.ron)
    "$2" --pack-atlas "$1/assets"
    rm "$1"/assets/atlas-*.png
}

case $system in
    linux)
        mkdir "$folder/lib"
        cp "$game" "$folder/offscroll"
        cp -L "$sdl/libSDL3.so.0" "$folder/lib/"
        strip --strip-unneeded "$folder/lib/libSDL3.so.0"
        patchelf --set-rpath '$ORIGIN/lib' "$folder/offscroll"
        bring_content "$folder" "$game"
        tar -C dist -czf "dist/$name.tar.gz" "$name" ;;
    macos)
        contents=$folder/Offscroll.app/Contents
        mkdir -p "$contents/MacOS" "$contents/Frameworks" "$contents/Resources"
        cp "$game" "$contents/MacOS/offscroll"
        cp "$sdl/libSDL3.dylib" "$contents/Frameworks/"
        bring_content "$contents/Resources" "$game"
        sed "s/@VERSION@/$version/" tools/macos/Info.plist > "$contents/Info.plist"

        icons=$(mktemp -d)/icon.iconset
        mkdir "$icons"
        for size in 16 32 128 256 512; do
            sips -z $size $size design/brand/logo/icon-ink-1024.png --out "$icons/icon_${size}x$size.png" > /dev/null
            double=$((size * 2))
            sips -z $double $double design/brand/logo/icon-ink-1024.png --out "$icons/icon_${size}x$size@2x.png" > /dev/null
        done
        iconutil -c icns "$icons" -o "$contents/Resources/icon.icns"

        library=$(otool -L "$contents/MacOS/offscroll" | awk '/libSDL3/ { print $1 }')
        install_name_tool -change "$library" @executable_path/../Frameworks/libSDL3.dylib "$contents/MacOS/offscroll"
        # Not a real identity: without an Apple developer account, players have to allow the game by hand.
        codesign --force --sign - "$contents/Frameworks/libSDL3.dylib"
        codesign --force --sign - "$folder/Offscroll.app"
        codesign --verify --deep --strict "$folder/Offscroll.app"
        ditto -c -k --keepParent "$folder/Offscroll.app" "dist/$name.zip" ;;
    windows)
        cp "$game" "$folder/offscroll.exe"
        cp "$sdl/SDL3.dll" blood/render/vendor/wgpu/lib/wgpu_native.dll "$folder/"
        # The C runtime: not every Windows has it, and Microsoft allows shipping it next to the game.
        for runtime in "/c/Program Files/Microsoft Visual Studio"/*/*/VC/Redist/MSVC/*/x64/Microsoft.VC14?.CRT; do :; done
        cp "$runtime/vcruntime140.dll" "$runtime/vcruntime140_1.dll" "$folder/"
        # The copy, which has its libraries beside it.
        bring_content "$folder" "$folder/offscroll.exe"
        (cd dist && 7z a -bso0 "$name.zip" "$name") ;;
esac
ls -l dist
