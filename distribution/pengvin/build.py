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
HELPERS = "launch.py physical-server.py virtual-server.py camera.py capture-raw.py direct_touch.py touch.py private_adb.py endpoint.py media.py mic_sources.py graphics.py audio_activity.py".split()
DOCS = "LICENSE README.md README.es.md INSTALL.es.md CREDITS.md THIRD_PARTY_NOTICES.md CHANGELOG.md PRIVACY.md CONTRIBUTING.md VIRTUAL_ANDROID.md INSTALL.md SECURITY.md PENGVIN-ACCEPTANCE.md".split()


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
    parser.add_argument("--catalog-build", type=Path,
                        help="Use already-built quick-profile libraries from a matching catalog source tree")
    args = parser.parse_args()
    sdk = args.sdk.resolve()
    out = args.out.resolve()
    version = tomllib.loads((P / "mod.toml").read_text())["version"]
    out.mkdir(parents=True, exist_ok=False)
    bundle = out / f"FruitBridge-PengVIn-{version}-review"
    from prepare_catalog import populate_mods
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        populate_mods(work, version)
        for slug, folder in (("fruitbridge", "mod"), ("fruitbridge-supervisor", "supervisor")):
            src = work / slug
            manifest = src / "Cargo.toml"
            library = tomllib.loads((src/"mod.toml").read_text())["library"]
            if args.catalog_build:
                built = args.catalog_build.resolve() / slug
                for name in ("Cargo.toml", "Cargo.lock"):
                    if (src/name).read_bytes() != (built/name).read_bytes():
                        raise ValueError(f"Catalog build differs: {slug}/{name}")
                for file in (src/"src").rglob("*"):
                    if file.is_file() and file.read_bytes() != (built/file.relative_to(src)).read_bytes():
                        raise ValueError(f"Catalog build differs: {slug}/{file.relative_to(src)}")
                if (src/"build.rs").is_file() and (src/"build.rs").read_bytes() != (built/"build.rs").read_bytes():
                    raise ValueError(f"Catalog build differs: {slug}/build.rs")
                binary = built/"target/quick"/library
            else:
                # Resolve Cargo path dependencies in their real SDK workspace. The
                # adjacent header link is used only by the C++ build recipe.
                content = manifest.read_text()
                for relative in ("sdk/pengvin-mod", "vise-bridge"):
                    content = content.replace(json.dumps("../"+relative), json.dumps(str(sdk/relative)))
                manifest.write_text(content)
                header_link = work/"vise-bridge"
                if not header_link.exists():
                    header_link.symlink_to(sdk/"vise-bridge", target_is_directory=True)
                env = dict(os.environ, RUSTFLAGS=f"--remap-path-prefix={Path.home()}=/build --remap-path-prefix={work}=/build/work")
                if args.fetch_crates:
                    subprocess.run(["cargo", "fetch", "--locked", "--manifest-path", manifest], cwd=src, env=env, check=True)
                subprocess.run(["cargo", "build", "--offline", "--locked", "--profile", "quick",
                                "--manifest-path", manifest, "--target-dir", src/"target"], cwd=src, env=env, check=True)
                binary = src/"target/quick"/library
            target = bundle/folder
            copy(binary, target/library)
            for name in ("mod.toml", "README.md", "LICENSE", "THIRD_PARTY_NOTICES.md"):
                copy(src/name, target/name)
            for name in ("scripts", "setup", "notices"):
                if (src/name).is_dir():
                    shutil.copytree(src/name, target/name)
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
    for name in ("local_rom.py", "virtual-wheels.json"):
        copy(HERE / name, bundle / name)
    from prepare_source_review import FILES
    for name in FILES:
        copy(ROOT/name, bundle/"source"/name)
    copy(ROOT/"docs/pengvin-release-build.md", bundle/"BUILD.md")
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
