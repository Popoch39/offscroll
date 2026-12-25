#!/usr/bin/env bash
# Builds the Windows executable, on Windows, from Git Bash. Needs LLVM and the C++ tools of Visual Studio.
#
#   tools/build_windows.sh IR_FOLDER OUT.exe
#
# The compiler of Blood for Windows is experimental, but the one for Linux writes what Clang needs to finish the work there:
#   blood build game.main --emit ir --target x86_64-pc-windows-msvc -o IR_FOLDER
# IR_FOLDER/bootstrap.ps1 does the same as this script, but cannot link SDL3 and wgpu-native.
set -euo pipefail

ir=$(cd "$1" && pwd)
mkdir -p "$(dirname "$2")"
out=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
sdl=$root/blood/platform/vendor/sdl/lib
wgpu=$root/blood/render/vendor/wgpu/lib

cd "$ir"
rm -rf obj
mkdir obj
flags() { sed -n "s/^$1: //p" MANIFEST.txt | head -n 1; }
sed -nE 's/^([0-9]{4}-[^ ]+\.ll) [0-9].*/\1/p' MANIFEST.txt |
    CFLAGS=$(flags cflags) xargs -P "$(nproc)" -I{} sh -c 'clang -c $CFLAGS "$1" -o "obj/$1.obj"' sh {}

# Each C file is compiled with the flags of the line above it.
count=0
while IFS= read -r line; do
    case $line in
        'native-cflags: '*) native=${line#native-cflags: } ;;
        'native-src: '*)
            read -r _ source _ <<< "$line"
            count=$((count + 1))
            # shellcheck disable=SC2086
            clang -c $native "$source" -o "obj/native-$count.obj" ;;
    esac
done < <(tr -d '\r' < MANIFEST.txt)

# The icon, and a manifest: UTF-8, long paths, and pixels that Windows does not stretch.
cp "$root/tools/windows/"* "$root/design/brand/logo/icon.ico" obj/
(cd obj && llvm-rc -FO game.res game.rc)

cp "$sdl/SDL3.lib" "$wgpu/wgpu_native.dll.lib" obj/
ls obj/*.obj > obj/objects.rsp
# Git Bash would turn the options that start with a slash into paths.
export MSYS2_ARG_CONV_EXCL='-Wl,'
clang --target=x86_64-pc-windows-msvc -fuse-ld=lld -fms-runtime-lib=dll -o "$(cygpath -m "$out")" \
    @obj/objects.rsp obj/game.res obj/SDL3.lib obj/wgpu_native.dll.lib \
    -Wl,/SUBSYSTEM:WINDOWS -Wl,/ENTRY:mainCRTStartup -Wl,/MANIFEST:NO \
    -Wl,/Brepro -Wl,/NODEFAULTLIB:libcmt -Wl,/STACK:8388608 -Wl,/OPT:REF -Wl,/OPT:SAFEICF -Wl,/DEBUG:NONE \
    -lkernel32 -lsynchronization -lbcrypt -lws2_32 -llegacy_stdio_definitions -lmsvcrt -lucrt -lvcruntime
echo "$out"
