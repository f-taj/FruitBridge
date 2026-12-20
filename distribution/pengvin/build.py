"""Build a private review bundle from an explicit Linux source allowlist."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
P = ROOT / "poc/pengvin"
HELPERS = "launch.py physical-server.py virtual-server.py capture-physical.sh capture-raw.py direct_touch.py touch.py endpoint.py media.py mic_sources.py audio_activity.py".split()
DOCS = "README.md README.es.md INSTALL.es.md CREDITS.md THIRD_PARTY_NOTICES.md CHANGELOG.md PRIVACY.md CONTRIBUTING.md VIRTUAL_ANDROID.md INSTALL.md SECURITY.md PENGVIN-ACCEPTANCE.md".split()


def copy(src, dst):
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(src, dst)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk", type=Path, required=True, help="PengVIn mod-browser source checkout")
    parser.add_argument("--pengvin", type=Path, required=True, help="PengVIn source checkout with LICENSE")
    parser.add_argument("--out", type=Path, required=True, help="New private output directory")
    parser.add_argument("--fetch-crates", action="store_true",
                        help="Let Cargo fetch missing locked registry sources from crates.io before building")
    args = parser.parse_args()
    sdk = args.sdk.resolve()
    out = args.out.resolve()
    version = tomllib.loads((P / "mod.toml").read_text())["version"]
    out.mkdir(parents=True, exist_ok=False)
    bundle = out / f"FruitBridge-PengVIn-{version}-review"
    mod = bundle / "mod"
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        obj = work / "probe.o"
        subprocess.run(["g++", "-std=c++20", "-O2", "-fPIC", f'-DFRUITBRIDGE_VERSION="{version}"',
                        "-I", sdk / "vise-bridge/sdk/include", "-c", P / "screen-test/probe.cpp", "-o", obj], check=True)
        manifest = f"""[workspace]
[package]
name = "fruitbridge-probe"
version = "{version}"
edition = "2024"
[lib]
path = {json.dumps(str(P / "screen-test/bridge.rs"))}
crate-type = ["cdylib"]
[dependencies]
vise-bridge = {{path = {json.dumps(str(sdk / "vise-bridge"))}}}
pengvin-mod = {{path = {json.dumps(str(sdk / "sdk/pengvin-mod"))}}}
serde_json = "1"
"""
        (work / "Cargo.toml").write_text(manifest)
        copy(HERE / "Cargo.lock", work / "Cargo.lock")
        env = dict(os.environ, CARGO_TARGET_DIR=str(work / "target"),
                   RUSTFLAGS=f"--remap-path-prefix={Path.home()}=/build --remap-path-prefix={work}=/build/work")
        if args.fetch_crates:
            subprocess.run(["cargo", "fetch", "--locked"], cwd=work, env=env, check=True)
        subprocess.run(["cargo", "rustc", "--offline", "--locked", "--release", "--",
                        "-C", f"link-arg={obj}", "-C", "link-arg=-lstdc++"], cwd=work, env=env, check=True)
        copy(work / "target/release/libfruitbridge_probe.so", mod / "libfruitbridge_probe.so")
    copy(P / "mod.toml", mod / "mod.toml")
    copy(P / "screen-test/fruitbridge_bars.luau", mod / "scripts/fruitbridge_bars.luau")
    copy(ROOT / "assets/fruitbridge-icon-256.png", mod / "scripts/lib/fruitbridge-icon.png")
    ui = mod / "scripts/fruitbridge_bars.luau"
    ui.write_text(ui.read_text().replace("@FRUITBRIDGE_VERSION@", version))
    for name in HELPERS:
        copy(P / name, bundle / "runtime/poc/pengvin" / name)
    for name in DOCS:
        copy(ROOT / name, bundle / name)
    copy(HERE / "install.py", bundle / "install.py")
    issue_template = ".github/ISSUE_TEMPLATE/bug_report.md"
    for base in (bundle, bundle / "source"):
        copy(ROOT / issue_template, base / issue_template)
        copy(ROOT / "assets/fruitbridge-icon-256.png", base / "assets/fruitbridge-icon-256.png")
        for name in ("docs/source-register.md", "docs/pengvin-release-build.md", "docs/github-release-draft.md", "docs/pengvin-catalog-request.md",
                     "distribution/pengvin/catalog-entry.draft.json"):
            copy(ROOT / name, base / name)
    for name in ("local_rom.py", "virtual-wheels.json", "virtual-archives.tsv"):
        copy(HERE / name, bundle / name)
    for name in ("bridge.rs", "live.rs", "probe.cpp", "fruitbridge_bars.luau"):
        copy(P / "screen-test" / name, bundle / "source/poc/pengvin/screen-test" / name)
    for name in ("Cargo.lock", "build.py", "install.py", "local_rom.py", "virtual-wheels.json", "virtual-archives.tsv"):
        copy(HERE / name, bundle / "source/distribution/pengvin" / name)
    copy(ROOT / "docs/pengvin-release-build.md", bundle / "BUILD.md")
    for name in HELPERS:
        copy(P / name, bundle / "source/poc/pengvin" / name)
    for name in DOCS:
        copy(ROOT / name, bundle / "source" / name)
    for name in ("assets/fruitbridge-icon-256.png", "poc/pengvin/mod.toml",
                 "docs/pengvin-release-build.md", "references/VISE/LICENSE"):
        copy(ROOT / name, bundle / "source" / name)
    notices = bundle / "notices"
    copy(args.pengvin / "LICENSE", notices / "PengVIn-GPL-3.0.txt")
    copy(ROOT / "references/VISE/LICENSE", notices / "VISE-MIT.txt")
    rustdoc = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())/"share/doc/rust"
    copy(rustdoc/"COPYRIGHT-library.html", notices/"rust/COPYRIGHT-library.html")
    shutil.copytree(rustdoc/"licenses", notices/"rust/licenses")
    for crate in tomllib.loads((HERE / "Cargo.lock").read_text())["package"]:
        if "source" not in crate:
            continue
        ident = crate["name"]+"-"+crate["version"]
        registry = Path(os.environ.get("CARGO_HOME", Path.home()/".cargo")) / "registry/src"
        directory, = registry.glob("*/"+ident)
        metadata = tomllib.loads((directory/"Cargo.toml").read_text())["package"]
        dest = notices / ident
        dest.mkdir(parents=True)
        (dest/"metadata.json").write_text(json.dumps({k: metadata.get(k) for k in
            ("name","version","authors","license","repository")}, indent=2)+"\n")
        for file in directory.rglob("*"):
            if file.is_file() and file.name.upper().startswith(("LICENSE","COPYING","NOTICE","UNLICENSE")):
                copy(file, dest/file.relative_to(directory))
    sums = "".join(f"{digest(file)}  {file.relative_to(bundle)}\n" for file in sorted(bundle.rglob("*")) if file.is_file())
    (bundle/"SHA256SUMS").write_text(sums)
    archive = out/(bundle.name+".tar.gz")
    with tarfile.open(archive, "w:gz") as tar:
        def normalize(info):
            info.uid = info.gid = 0
            info.uname = info.gname = ""
            return info
        tar.add(bundle, arcname=bundle.name, filter=normalize)
    (out/"SHA256SUMS").write_text(f"{digest(archive)}  {archive.name}\n")


if __name__ == "__main__":
    main()
