"""Prepare an allowlisted local source review archive for the proposed GitHub repo."""
import argparse
import hashlib
from pathlib import Path
import tarfile
import tomllib

import build

ROOT = build.ROOT
FILES = [
    *build.DOCS, *["distribution/pengvin/supervisor/"+name for name in ("Cargo.toml","Cargo.lock","mod.toml","lib.rs","README.md")], "distribution/pengvin/prepare_catalog.py",
    "distribution/pengvin/catalog/README.md", "distribution/pengvin/catalog/Cargo.toml",
    "distribution/pengvin/catalog/build.rs", "docs/source-register.md", ".github/ISSUE_TEMPLATE/bug_report.md",
    "docs/pengvin-release-build.md", "docs/github-release-draft.md", "docs/pengvin-catalog-request.md",
    "distribution/pengvin/prepare_source_review.py", "distribution/pengvin/build.py",
    "distribution/pengvin/install.py", "distribution/pengvin/local_rom.py",
    "distribution/pengvin/Cargo.lock", "distribution/pengvin/catalog-entry.draft.json",
    "distribution/pengvin/virtual-archives.tsv", "distribution/pengvin/virtual-wheels.json",
    "references/VISE/LICENSE", "assets/fruitbridge-icon.png", "assets/fruitbridge-icon-256.png",
    "poc/pengvin/mod.toml", *["poc/pengvin/"+n for n in build.HELPERS],
    *["poc/pengvin/screen-test/"+n for n in ("bridge.rs","live.rs","probe.cpp","fruitbridge_bars.luau")],
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True, help="New private output directory")
    args = parser.parse_args()
    version = tomllib.loads((ROOT/"poc/pengvin/mod.toml").read_text())["version"]
    directory = f"FruitBridge-PengVIn-{version}-source-review"
    args.out.mkdir(parents=True, exist_ok=False)
    archive = args.out/(directory+".tar.gz")

    def metadata(info):
        info.uid = info.gid = info.mtime = 0
        info.uname = info.gname = ""
        return info

    with tarfile.open(archive, "x:gz") as output:
        for name in sorted(FILES):
            path = ROOT/name
            if not path.is_file() or path.is_symlink():
                raise ValueError("Invalid source input: "+name)
            output.add(path, directory+"/"+name, recursive=False, filter=metadata)
    with archive.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    (args.out/"SHA256SUMS").write_text(f"{digest}  {archive.name}\n")


if __name__ == "__main__":
    main()
