#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Puts FruitBridge's source into a checkout of the community mod catalog, laid out as its
# mods are, and brings catalog.json up to date.
#   pengvin/catalog.sh <mod catalog checkout>
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
to=$(cd "$1" && pwd)
[ -f "$to/catalog.json" ] && [ -d "$to/sdk/pengvin-mod" ] || { echo "$to is not the mod catalog" >&2; exit 1; }
mod="$to/fruitbridge"
rm -rf "$mod"
mkdir -p "$mod/scripts/lib" "$mod/crates/receiver"
cp -r "$here/src" "$mod/"
cp "$here/build.rs" "$here/Cargo.toml" "$here/mod.toml" "$here/setup-android.sh" "$here/setup-usb.sh" "$mod/"
cp -r "$root/receiver/src" "$root/receiver/Cargo.toml" "$root/receiver/Cargo.lock" "$mod/crates/receiver/"
cp "$root/windows/scripts/fruitbridge.luau" "$mod/scripts/"
cp "$root/assets/fruitbridge-icon-256.png" "$mod/scripts/lib/fruitbridge-icon.png"
cp "$root/assets/fruitbridge-icon-256.png" "$mod/icon.png" # PengVIn's list of mods shows this one.
cp "$root/assets/letters.png" "$mod/scripts/lib/fruitbridge-letters.png"
cp "$root/LICENSE" "$root/THIRD_PARTY_NOTICES.md" "$root/CREDITS.md" "$mod/"
cp "$here/README.catalog.md" "$mod/README.md"
# The notices are kept out of an installed mod unless they are in a folder.
mkdir "$mod/notices"
cp "$root/THIRD_PARTY_NOTICES.md" "$root/CREDITS.md" "$mod/notices/"
sed -i 's#"../../receiver/src/meeting.rs"#"../crates/receiver/src/meeting.rs"#' "$mod/src/lib.rs"
sed -i 's#"../../windows/scripts/#"../scripts/#' "$mod/src/paint.rs"
sed -i 's#pengvin/src/handset.rs#src/handset.rs#' "$mod/THIRD_PARTY_NOTICES.md" "$mod/notices/THIRD_PARTY_NOTICES.md"
grep -q '"../crates/receiver/src/meeting.rs"' "$mod/src/lib.rs"
sed -i 's#windows/NOTICES.md#https://github.com/f-taj/FruitBridge/blob/main/windows/NOTICES.md#; s#(VIRTUAL_ANDROID.md)#(https://github.com/f-taj/FruitBridge/blob/main/VIRTUAL_ANDROID.md)#' "$mod/THIRD_PARTY_NOTICES.md" "$mod/notices/THIRD_PARTY_NOTICES.md"
cargo generate-lockfile --offline --manifest-path "$mod/Cargo.toml"
rm -rf "$to/fruitbridge-supervisor"
sed -i '/"fruitbridge-supervisor:/d' "$to/build.sh"
sed -i '/^ *"fruitbridge-supervisor",$/d' "$to/Cargo.toml"
python3 -I - "$to/catalog.json" "$here/catalog-entry.json" "$root/assets/fruitbridge-icon.svg" <<'P'
import json, sys
path, entry = sys.argv[1], json.load(open(sys.argv[2], encoding="utf-8"))
# For who has not installed it yet.
entry["icon"] = open(sys.argv[3], encoding="utf-8").read().strip()
assert len(entry["icon"]) <= 64 << 10
text = open(path, encoding="utf-8").read()
catalog = json.loads(text)
names = [mod["id"] for mod in catalog["mods"]]
old = catalog["mods"][names.index("fruitbridge")]
# The day it joined the catalog stays.
catalog["mods"][names.index("fruitbridge")] = {key: entry.get(key, old.get(key)) for key in [*entry, *(["added"] if "added" in old else [])]}
catalog["mods"] = [mod for mod in catalog["mods"] if mod["id"] != "fruitbridge-supervisor"]
open(path, "w", encoding="utf-8").write(json.dumps(catalog, ensure_ascii=False, indent=2) + "\n" * text.endswith("\n"))
P
echo "$mod"
