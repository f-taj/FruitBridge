#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Gets ADB and scrcpy's server, from scrcpy's official release. A phone on USB needs
# both. Virtual Android needs the server for sound with less delay. What FruitBridge 0.1 had is used again, and never changed.
#   setup-usb.sh [scrcpy-linux-x86_64-v5.1.tar.gz]
set -eu
data="${XDG_DATA_HOME:-$HOME/.local/share}"
own="$data/fruitbridge"
to="$own/tools/scrcpy"
name=scrcpy-linux-x86_64-v5.1
sum=2baf9aa7ce484f23fea9acde48dc9d339a271c04ba36df301a6741ffa96e769e

fail() { echo "$*" >&2; exit 1; }
[ "$(id -u)" != 0 ] || fail "Run this as your usual user, not as root."
[ "$(uname -m)" = x86_64 ] || fail "This is only for an x86_64 PC."
command -v ffmpeg >/dev/null || echo "Install ffmpeg too: the USB mode needs it."
if [ -x "$to/adb" ] && [ -f "$to/scrcpy-server" ]; then echo "The tools of scrcpy are ready."; exit; fi

umask 077
mkdir -p "$own/tools"
work=$(mktemp -d "$own/tools/new.XXXXXX")
trap 'rm -rf "$work"' EXIT
from="$data/fruitbridge-pengvin/runtime/build/pengvin/$name"
if [ $# = 0 ] && [ -f "$from/adb" ] && [ -f "$from/scrcpy-server" ]; then
    echo "Using the USB tools of FruitBridge 0.1 again."
else
    zip="${1:-}"
    if [ -z "$zip" ]; then
        echo "This gets scrcpy 5.1 (Apache-2.0, with Google's ADB) from https://github.com/Genymobile/scrcpy"
        printf 'Download it? (yes/no) '
        read -r answer || answer=no
        [ "$answer" = yes ] || { echo "Nothing was changed."; exit; }
        zip="$work/scrcpy.tar.gz"
        curl --fail --location --retry 5 --output "$zip" "https://github.com/Genymobile/scrcpy/releases/download/v5.1/$name.tar.gz" || fail "The download failed."
    fi
    echo "$sum  $zip" | sha256sum -c --status || fail "$zip is not scrcpy's official file."
    tar -xzf "$zip" -C "$work" "$name/adb" "$name/scrcpy-server" "$name/LICENSE"
    from="$work/$name"
fi
mkdir "$work/scrcpy"
cp -L "$from/adb" "$from/scrcpy-server" "$work/scrcpy/"
[ ! -f "$from/LICENSE" ] || cp -L "$from/LICENSE" "$work/scrcpy/"
chmod 755 "$work/scrcpy/adb"
rm -rf "$to"
mv "$work/scrcpy" "$to"
echo "The tools of scrcpy are ready."
