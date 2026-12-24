#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Installs FruitBridge in PengVIn, from the folder of this file. An older version is
# put aside, and comes back with: install.sh undo
set -eu
data="${XDG_DATA_HOME:-$HOME/.local/share}"
mods="$data/PengVIn/mods"
state="$mods/.pengvin/state.toml"
kept="$data/fruitbridge/previous"
here=$(cd "$(dirname "$0")" && pwd)

fail() { echo "$*" >&2; exit 1; }
[ "$(id -u)" != 0 ] || fail "Run this as your usual user, not as root."
[ -d "$mods" ] || fail "PengVIn's mods are not in $mods."
pgrep -x pengvin >/dev/null && fail "Close PengVIn first."

if [ "${1:-}" = undo ]; then
    [ -d "$kept/mods" ] || fail "There is no older version to bring back."
    rm -rf "$mods/fruitbridge"
    for mod in "$kept"/mods/*; do [ ! -d "$mod" ] || mv "$mod" "$mods/"; done
    [ ! -f "$kept/state.toml" ] || grep -E '^fruitbridge(-supervisor)? = ' "$kept/state.toml" | while read -r line; do
        grep -q "^${line%% *} = " "$state" && sed -i "s/^${line%% *} = .*/$line/" "$state" || echo "$line" >> "$state"
    done
    rm -rf "$kept"
    echo "The older version is back."
    exit
fi

[ -f "$here/fruitbridge/libfruitbridge.so" ] || fail "The folder fruitbridge is not next to this file."
[ -f "$mods/vise/mod.toml" ] || fail "Install VISE first, on PengVIn's Mods page."
# Whole before the old one goes away.
new="$mods/.fruitbridge-new.$$"
cp -r "$here/fruitbridge" "$new"
# Only version 0.1 is kept: it is the one that has a second mod.
if [ -d "$mods/fruitbridge-supervisor" ] && [ ! -d "$kept" ]; then
    mkdir -p "$kept/mods"
    [ ! -f "$state" ] || cp "$state" "$kept/"
    for mod in fruitbridge fruitbridge-supervisor; do [ ! -d "$mods/$mod" ] || mv "$mods/$mod" "$kept/mods/"; done
    echo "The older version is in $kept."
fi
rm -rf "$mods/fruitbridge"
mv "$new" "$mods/fruitbridge"
if [ -f "$state" ]; then
    sed -i '/^fruitbridge-supervisor = /d' "$state"
    sed -i 's/^fruitbridge = .*/fruitbridge = true/' "$state"
fi
echo "FruitBridge is installed. For Virtual Android run once: $mods/fruitbridge/setup-android.sh"
echo "Only for a phone on USB, run once: $mods/fruitbridge/setup-usb.sh"
