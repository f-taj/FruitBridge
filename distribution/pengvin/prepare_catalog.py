"""Write a source overlay for the PengVIn mod catalog without building or downloading anything."""
import argparse
import json
from pathlib import Path
import shutil
import tempfile
import tomllib

from build import HERE, ROOT, P, HELPERS, copy, digest


def populate_mods(overlay, version):
    mod = overlay / "fruitbridge"
    for name in ("Cargo.toml", "build.rs"):
        copy(HERE / "catalog" / name, mod / name)
    copy(HERE / "Cargo.lock", mod / "Cargo.lock")
    for name in ("bridge.rs", "live.rs", "camera.rs", "handset.rs", "play.rs", "probe.cpp"):
        copy(P / "screen-test" / name, mod / "src" / name)
    copy(P / "mod.toml", mod / "mod.toml")
    copy(ROOT / "assets/fruitbridge-icon-256.png", mod / "scripts/lib/fruitbridge-icon.png")
    template = (P / "screen-test/fruitbridge_bars.luau").read_text()
    (mod / "scripts/fruitbridge_bars.luau").write_text(template.replace("@FRUITBRIDGE_VERSION@", version))
    copy(HERE / "catalog/README.md", mod / "README.md")
    for name in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
        copy(ROOT / name, mod / name)
        copy(ROOT / name, mod / "notices" / name)
    supervisor = overlay / "fruitbridge-supervisor"
    for name in ("Cargo.toml", "Cargo.lock", "mod.toml", "README.md"):
        copy(HERE / "supervisor" / name, supervisor / name)
    copy(HERE / "supervisor/lib.rs", supervisor / "src/lib.rs")
    for name in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
        copy(ROOT / name, supervisor / name)
        copy(ROOT / name, supervisor / "notices" / name)
    setup = supervisor / "setup"
    for name in ("install.py", "local_rom.py", "virtual-wheels.json"):
        copy(HERE / name, setup / name)
    for name in HELPERS:
        copy(P / name, setup / "runtime/poc/pengvin" / name)
    for name in ("INSTALL.md", "INSTALL.es.md", "LICENSE", "PRIVACY.md", "VIRTUAL_ANDROID.md",
                 "THIRD_PARTY_NOTICES.md", "CREDITS.md"):
        copy(ROOT / name, setup / name)
    copy(ROOT / "references/VISE/LICENSE", mod / "notices/VISE-MIT.txt")
    copy(ROOT / "references/VISE/LICENSE", supervisor / "notices/VISE-MIT.txt")
    copy(ROOT / "references/VISE/LICENSE", setup / "notices/VISE-MIT.txt")
    sums = [f"{digest(p)}  {p.relative_to(setup)}\n" for p in sorted(setup.rglob("*")) if p.is_file()]
    (setup / "SHA256SUMS").write_text("".join(sums))


def prepare(upstream, destination, *, update=False):
    entry = json.loads((HERE / "catalog-entry.draft.json").read_text())
    catalog = json.loads((upstream / "catalog.json").read_text())
    slug = entry["id"]
    existing = [mod["id"] for mod in catalog["mods"] if mod["id"] in (slug, "fruitbridge-supervisor")]
    if catalog["schema_version"] != 1:
        raise ValueError("Expected a schema 1 catalog")
    if update:
        if sorted(existing) != sorted((slug, "fruitbridge-supervisor")):
            raise ValueError("Both FruitBridge entries must already exist exactly once")
    elif existing:
        raise ValueError("FruitBridge entries already exist; use --update")
    script = (upstream / "build.sh").read_text()
    anchor = "STANDALONE_MODS=(\n"
    if script.count(anchor) != 1:
        raise ValueError("Review upstream standalone build list")
    version = tomllib.loads((P / "mod.toml").read_text())["version"]
    if entry["version"] != version or tomllib.loads((HERE/"catalog/Cargo.toml").read_text())["package"]["version"] != version:
        raise ValueError("Catalog and native versions differ")
    if destination.exists():
        raise ValueError("Choose a new overlay directory")
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as tmp:
        overlay = Path(tmp) / "overlay"
        populate_mods(overlay, version)
        supervisor = overlay / "fruitbridge-supervisor"
        entries = [{
            "id": supervisor.name, "path": supervisor.name, "name": "FruitBridge Supervisor",
            "version": version, "author": "ftaj", "category": "Runtime", "license": "GPL-3.0-or-later",
            "summary": "Owns the Android provider session for the running PengVIn title.",
            "description": "Required by FruitBridge. Starts the selected Android provider with PengVIn. Complete the one-time Android setup in the installed README before playing.",
            "library": "libfruitbridge_supervisor.so", "workspace": False, "cxx": False,
            "requires": [], "notes": "Select this mod or FruitBridge under Installed for the setup instructions. Close PengVIn, open the setup directory and follow INSTALL.md or INSTALL.es.md. After setup, enable all three mods and launch normally.",
            "hotkeys": "", "upstream": entry["upstream"],
        }, entry]
        if update:
            replacements = {mod["id"]: mod for mod in entries}
            catalog["mods"] = [replacements.get(mod["id"], mod) for mod in catalog["mods"]]
        else:
            catalog["mods"].extend(entries)
        (overlay / "catalog.json").write_text(json.dumps(catalog, indent=2, ensure_ascii=False)+"\n")
        if not update:
            # Insert the two entries near their alphabetical neighbors without reordering
            # unrelated mods.
            build_anchor = '  "garage-lens:'
            if script.count(build_anchor) != 1:
                raise ValueError("Review the upstream standalone build list")
            (overlay / "build.sh").write_text(script.replace(build_anchor,
                f'  "{slug}:{entry["library"]}"\n  "fruitbridge-supervisor:libfruitbridge_supervisor.so"\n'+build_anchor))
            manifest = (upstream / "Cargo.toml").read_text()
            exclude_anchor = '    "garage-lens",'
            if manifest.count(exclude_anchor) != 1:
                raise ValueError("Review the upstream workspace excludes")
            (overlay / "Cargo.toml").write_text(manifest.replace(exclude_anchor,
                '    "fruitbridge",\n    "fruitbridge-supervisor",\n'+exclude_anchor))
            shutil.copymode(upstream / "build.sh", overlay / "build.sh")
        overlay.rename(destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--catalog", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--update", action="store_true", help="Replace the two existing FruitBridge entries")
    args = parser.parse_args()
    prepare(args.catalog, args.out, update=args.update)
