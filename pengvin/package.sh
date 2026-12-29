#!/bin/sh
# Makes the package for PengVIn from what build.sh has built.
#   pengvin/package.sh <build.sh's work folder> <output folder>
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/mod.toml")
grep -q "^version = \"$version\"" "$here/Cargo.toml"
name="FruitBridge-PengVIn-$version"
mkdir -p "$2"
out=$(cd "$2" && pwd)
rm -rf "$out/$name"
mod="$out/$name/fruitbridge"
mkdir -p "$mod/scripts/lib"
install -m755 "$1/target/quick/libfruitbridge.so" "$mod/"
install -m755 "$here/setup-android.sh" "$here/setup-usb.sh" "$mod/"
install -m644 "$here/mod.toml" "$root/LICENSE" "$root/THIRD_PARTY_NOTICES.md" "$root/CREDITS.md" "$mod/"
install -m644 "$root/windows/scripts/fruitbridge.luau" "$mod/scripts/"
install -m644 "$root/assets/fruitbridge-icon-256.png" "$mod/scripts/lib/fruitbridge-icon.png"
install -m644 "$root/assets/fruitbridge-icon-256.png" "$mod/icon.png" # PengVIn's list of mods shows this one.
install -m644 "$root/assets/letters.png" "$mod/scripts/lib/fruitbridge-letters.png"
install -m644 "$here/README.catalog.md" "$mod/README.md"
install -m755 "$here/install.sh" "$out/$name/"
install -m644 "$root/INSTALL.md" "$root/INSTALL.es.md" "$out/$name/"
cd "$out"
tar --sort=name --owner=0 --group=0 --numeric-owner -czf "$name.tar.gz" "$name"
sha256sum "$name.tar.gz" | tee SHA256SUMS
