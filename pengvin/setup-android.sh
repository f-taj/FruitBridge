#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Prepares Virtual Android for FruitBridge on Linux: Google's emulator, its tools and
# Android 16 with Google Play. Everything comes from Google, is checked, and stays in
# FruitBridge's own folder. What FruitBridge 0.1 had is used again, and never changed.
#   setup-android.sh [folder with the zip files]
set -eu
data="${XDG_DATA_HOME:-$HOME/.local/share}"
own="$data/fruitbridge"
sdk="$own/sdk"
avd="$own/home/avd/FruitBridge.avd"
old="$data/fruitbridge-pengvin/virtual"
files="${1:-$own/downloads}"
google=https://dl.google.com/android/repository
image=system-images/android-36/google_apis_playstore

fail() { echo "$*" >&2; exit 1; }
ask() { printf '%s (yes/no) ' "$1"; read -r answer || answer=no; [ "$answer" = yes ]; }
# Free space where our folder is, in MB.
space() { df -Pm "$own" | awk 'NR == 2 { print $4 }'; }
running() { pgrep -x pengvin >/dev/null || pgrep -f 'qemu-system-x86_64.* -avd (FruitBridge|FB_)' >/dev/null; }

[ "$(id -u)" != 0 ] || fail "Run this as your usual user, not as root."
[ "$(uname -m)" = x86_64 ] || fail "Virtual Android needs an x86_64 PC."
running && fail "Close the game first, and wait until Android has powered off."
umask 077
mkdir -p "$own"

# What a part is: its zip, size, SHA-1, folder at Google, where it goes, and a file that it has.
parts="platform-tools_r37.0.3-linux.zip 9571024 e1579b288a7ae4e9bc28dedec6a154d78b3c04ed - . platform-tools/adb
emulator-linux_x64-16970787.zip 350068887 5f7314368fc6c05c937f6991bb4106214dc389e7 - . emulator/emulator
x86_64-36_r07.zip 1924689206 16fa3c441d29fde6c9eea2f766eecf77032d68b4 sys-img/google_apis_playstore/ $image $image/x86_64/system.img"
missing() { echo "$parts" | while read -r name size sum from to has; do [ -f "$sdk/$has" ] || echo "$name $size $sum $from $to $has"; done; }

# The tools of FruitBridge 0.1 are the same ones. Links to its files take no space,
# and stay when the old version is removed.
if [ -n "$(missing)" ] && [ ! -e "$sdk" ]; then
    for from in "$old"/*/sdk; do
        [ -f "$from/emulator/emulator" ] && [ -f "$from/platform-tools/adb" ] && [ -f "$from/$image/x86_64/system.img" ] || continue
        grep -q '^Pkg.Revision=37\.3\.10$' "$from/emulator/source.properties" || continue
        new="$own/new-sdk.$$"
        # Its folders can be symbolic links to somewhere else: the files themselves are wanted.
        cp -rlL "$from/." "$new" 2>/dev/null || { rm -rf "$new"; cp -rL "$from/." "$new"; }
        mv "$new" "$sdk"
        echo "Using the Android tools of FruitBridge 0.1 again."
        break
    done
fi

need=$(missing)
if [ -n "$need" ]; then
    for tool in curl unzip sha1sum; do command -v $tool >/dev/null || fail "Install $tool first."; done
    echo "This gets from Google: $(echo "$need" | cut -d' ' -f1 | tr '\n' ' ')"
    echo "Google's terms apply: https://developer.android.com/studio/terms"
    ask "Have you read them and do you accept them?" || { echo "Nothing was changed."; exit; }
    [ "$(space)" -gt 16000 ] || fail "Virtual Android needs about 16 GB. There are $(($(space) / 1000)) GB free."
    mkdir -p "$files" "$sdk"
    echo "$need" | while read -r name size sum from to has; do
        zip="$files/$name"
        good() { [ -f "$zip" ] && [ "$(stat -c %s "$zip")" = "$size" ] && echo "$sum  $zip" | sha1sum -c --status; }
        if ! good; then
            echo "Downloading $name ($((size / 1000000)) MB). If it stops, run this again: it goes on from there."
            curl --fail --location --continue-at - --retry 5 --output "$zip" "$google/${from#-}$name" </dev/null || fail "The download failed."
            good || fail "$zip is not Google's file. Delete it and run this again."
        fi
        echo "Unpacking $name"
        # In a folder of its own first, so that a half unpacked one is never used.
        new="$sdk/new.$$"
        unzip -q "$zip" -d "$new" </dev/null || { rm -rf "$new"; fail "$zip could not be unpacked."; }
        mkdir -p "$sdk/$to"
        for item in "$new"/*; do
            [ ! -e "$sdk/$to/${item##*/}" ] || { rm -rf "$new"; fail "$sdk/$to/${item##*/} exists but is not complete. Move it away and run this again."; }
            mv "$item" "$sdk/$to/"
        done
        rm -rf "$new"
        [ -f "$sdk/$has" ] || fail "$has is missing after unpacking."
    done
fi

# The Android of FruitBridge 0.1, with its apps and accounts.
if [ ! -e "$avd" ]; then
    for from in "$old"/*/avds/*.avd; do
        [ -f "$from/userdata-qemu.img.qcow2" ] || continue
        size=$(du -sm "$from" | cut -f1)
        echo "There is an Android of FruitBridge 0.1, with its apps and accounts ($((size / 1000)) GB)."
        ask "Copy it to the new version? The old one stays as it is." || break
        [ "$(space)" -gt $((size + 2000)) ] || fail "Not enough space: $(($(space) / 1000)) GB free."
        mkdir -p "${avd%/*}"
        new="$avd.new"
        rm -rf "$new"
        cp -a --reflink=auto --sparse=auto "$from" "$new"
        rm -rf "$new/multiinstance.lock" "$new/hardware-qemu.ini.lock" "$new/tmpAdbCmds" "$new/snapshots"
        mv "$new" "$avd"
        echo "Copied. What you do in one of them from now on does not reach the other."
        break
    done
fi

sh "$(dirname "$0")/setup-usb.sh" || echo "Sound will have more delay until setup-usb.sh has worked."

for tool in ffmpeg parec pacat; do command -v $tool >/dev/null || echo "Missing: $tool. Sound, cameras or USB phones need it."; done
h264() { ffmpeg -loglevel quiet -f lavfi -i color=s=320x240 -frames:v 1 -pix_fmt yuv420p -c:v "$1" -f null - </dev/null; }
! command -v ffmpeg >/dev/null || h264 libx264 || h264 libopenh264 || echo "Your FFmpeg cannot make H.264 video (libx264 or libopenh264). The cameras need it."
command -v wl-copy >/dev/null || command -v xclip >/dev/null || echo "Missing: wl-clipboard (or xclip on X11). Copy and paste need it."
if [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
    echo "Virtual Android is ready."
else
    echo "Linux cannot run Android fast enough yet: turn on virtualization in the BIOS, and let your user use /dev/kvm."
    exit 1
fi
