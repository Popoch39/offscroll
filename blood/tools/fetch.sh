# Functions of the fetch_*.sh scripts, which source this file.

this_system() {
    case $(uname -s) in
        Linux) echo linux ;;
        Darwin) echo macos ;;
        MINGW* | MSYS*) echo windows ;;
        *) uname -s ;;
    esac
}

# download URL SHA256 FILE
download() {
    curl -fsSL --retry 3 "$1" -o "$3"
    if command -v sha256sum > /dev/null; then
        echo "$2  $3" | sha256sum -c -
    else
        echo "$2  $3" | shasum -a 256 -c -
    fi
}

# unpack_zip ARCHIVE FOLDER: the bash of Git for Windows has no unzip, but the runners of GitHub have 7-Zip.
unpack_zip() {
    if command -v unzip > /dev/null; then
        unzip -q "$1" -d "$2"
    else
        (cd "$2" && 7z x -y -bso0 "$1")
    fi
}

# share FROM TO: the same files in another place, without a second copy where the system allows it.
share() {
    mkdir -p "$(dirname "$2")"
    rm -rf "$2"
    cp -al "$1" "$2" 2> /dev/null || { rm -rf "$2"; cp -R "$1" "$2"; }
}
