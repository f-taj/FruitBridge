"""Per-user PengVIn installer for the local FruitBridge review package."""
import argparse
from contextlib import ExitStack
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import sys
import subprocess
import tarfile
import tempfile
import tomllib
import urllib.request

PACKAGE = Path(__file__).resolve().parent
DATA = Path(os.environ.get("XDG_DATA_HOME") or Path.home()/".local/share")
CONFIG = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home()/".config")/"fruitbridge"
HOME = DATA/"fruitbridge-pengvin"
MODS = DATA/"PengVIn/mods"
DEST = (MODS/"fruitbridge", HOME/"runtime", DATA/"applications/fruitbridge-pengvin-release.desktop", MODS/"fruitbridge-supervisor")
RECEIPT = HOME/"installation.json"
TOOL = "scrcpy-linux-x86_64-v5.1"
URL = "https://github.com/Genymobile/scrcpy/releases/download/v5.1/"+TOOL+".tar.gz"
SHA = "2baf9aa7ce484f23fea9acde48dc9d339a271c04ba36df301a6741ffa96e769e"


def checksum(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def verify():
    for line in (PACKAGE/"SHA256SUMS").read_text().splitlines():
        expected, name = line.split("  ", 1)
        path = (PACKAGE/name).resolve()
        if not path.is_relative_to(PACKAGE) or checksum(path) != expected:
            raise ValueError("Package checksum mismatch: "+name)


def fetch_virtual_wheels():
    """Cache only the reviewed CPython 3.14 Linux x86_64 transport dependencies."""
    verify()
    print("Private review: these wheels alone cannot start Virtual Android.")
    directory = HOME / "downloads" / "cp314-linux-x86_64"
    for item in json.loads((PACKAGE / "virtual-wheels.json").read_text()):
        name = item["file"]
        if Path(name).name != name or not item["url"].startswith("https://files.pythonhosted.org/"):
            raise ValueError("Invalid wheel inventory")
        target = directory / name
        if target.exists() and checksum(target) == item["sha256"]:
            print("Already verified:", name)
            continue
        print(item["name"], item["version"], "-", item["purpose"])
        print("Terms:", item["terms"], "\nOfficial release metadata:", item["source"])
        if input("Type ACCEPT to download this file, or press Enter to skip: ").strip() != "ACCEPT":
            continue
        directory.mkdir(mode=0o700, parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=directory) as tmp:
            staged = Path(tmp) / name
            with urllib.request.urlopen(item["url"], timeout=60) as response, staged.open("xb") as output:
                shutil.copyfileobj(response, output)
            if checksum(staged) != item["sha256"]:
                raise ValueError("Official wheel checksum mismatch: " + name)
            staged.replace(target)
        print("Verified:", name)


def prepare_tools(archive, stage):
    if not archive:
        print("Optional physical Android transport: Genymobile scrcpy 5.1 Linux x86_64 (includes ADB).")
        print("Project license and release contents: https://github.com/Genymobile/scrcpy/tree/v5.1")
        print("Apache-2.0: https://www.apache.org/licenses/LICENSE-2.0")
        if input("Type DOWNLOAD to retrieve the official archive, or press Enter to skip: ").strip() != "DOWNLOAD":
            return False
        archive = stage/"scrcpy.tar.gz"
        with urllib.request.urlopen(URL, timeout=60) as response, archive.open("xb") as out:
            shutil.copyfileobj(response, out)
    if checksum(archive) != SHA:
        raise ValueError("scrcpy archive does not match its official SHA256.")
    with tarfile.open(archive, "r:gz") as tar:
        for item in tar:
            path = Path(item.name)
            if path.parts[:1] != (TOOL,) or len(path.parts)>2 or ".." in path.parts:
                raise ValueError("Unexpected archive layout")
            if item.isdir():
                (stage/path).mkdir(exist_ok=True)
            elif item.isfile():
                with tar.extractfile(item) as source, (stage/path).open("xb") as out:
                    shutil.copyfileobj(source, out)
                (stage/path).chmod(0o755 if path.name in ("adb","scrcpy") else 0o644)
            else:
                raise ValueError("Unexpected archive member")
    return True


def move(source, target, rollback):
    target.parent.mkdir(parents=True, exist_ok=True)
    if os.path.lexists(target):
        raise ValueError("Destination already exists: "+str(target))
    source.rename(target)
    rollback.callback(target.rename, source)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["install","uninstall","verify","fetch-virtual-wheels","get-image","import-rom"])
    parser.add_argument("--scrcpy-archive", type=Path, help="Official local v5.1 archive")
    parser.add_argument("--skip-physical", action="store_true")
    parser.add_argument("--virtual-lab", type=Path, help="Already provisioned and authorized private development lab")
    parser.add_argument("--replace-existing", action="store_true", help="Back up the existing plugin before installation")
    parser.add_argument("--rom", type=Path, help="Locally obtained unchanged Google Play API 36 revision 7 ZIP")
    parser.add_argument("--android-sdk", type=Path, help="User-installed SDK with emulator and adb")
    parser.add_argument("--python", type=Path, default=Path(sys.executable), help="Local Python with grpcio, grpcio-tools and protobuf")
    args = parser.parse_args()
    if args.action == "verify":
        verify()
        return
    if not DATA.is_absolute() or not CONFIG.is_absolute():
        raise ValueError("XDG directories must be absolute.")
    if os.geteuid() == 0:
        raise ValueError("Run as the desktop user; root is unnecessary.")
    if args.action == "fetch-virtual-wheels":
        fetch_virtual_wheels()
        return
    if args.action == "get-image":
        import local_rom
        verify()
        local_rom.get_image()
        return
    if args.action == "install":
        print("Importing a local Android image. See VIRTUAL_ANDROID.md for supported image details and terms.")
    if args.action == "import-rom":
        import local_rom
        verify()
        if not args.android_sdk:
            raise ValueError("Supply your own installed SDK with --android-sdk.")
        try:
            dest = local_rom.provision(HOME, local_rom.choose_file(args.rom), args.android_sdk, args.python)
        except subprocess.CalledProcessError as error:
            raise ValueError("Local Python transport prerequisites or schema generation failed.") from error
        print("Profile prepared. Use install --virtual-lab", dest)
        return
    if game_running():
        raise ValueError("Close PengVIn before changing its mods.")
    HOME.mkdir(mode=0o700, parents=True, exist_ok=True)
    with (HOME/"installer.lock").open("a") as lock, ExitStack() as rollback:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.action=="uninstall":
            record = json.loads(RECEIPT.read_text())
            name = record["backup"]
            if Path(name).name != name or not name.startswith("previous-"):
                raise ValueError("Invalid installation receipt")
            backup = HOME/name
            preserved = Path(tempfile.mkdtemp(prefix="removed-", dir=HOME))
            if record.get("standalone_split"):
                indices = (0, 1, 3)
            else:
                indices = (1,) if record.get("supervisor_only") else ((1, 2) if record.get("catalog") else (0, 1, 2))
            for idx in indices:
                target = (MODS/"fruitbridge-probe") if idx == 0 and "mod_id" not in record else DEST[idx]
                if os.path.lexists(target):
                    move(target, preserved/str(idx), rollback)
                original = backup/str(idx)
                if os.path.lexists(original):
                    move(original, target, rollback)
            move(RECEIPT, preserved/"receipt.json", rollback)
            rollback.pop_all()
            print("Uninstalled. Replaced entries restored. Removed files retained at", preserved)
            return
        verify()
        if RECEIPT.exists():
            raise ValueError("Already installed. Uninstall before changing versions.")
        if os.path.lexists(MODS/"fruitbridge-probe"):
            raise ValueError("Remove the previous fruitbridge-probe installation with its original installer or Browse before installing FruitBridge. Keep the Android profile.")
        catalog = PACKAGE == (MODS / "fruitbridge-supervisor/setup").resolve()
        indices = (1,) if catalog else (0, 1, 3)
        if not catalog and any((DEST[i]/".pengvin-browser.json").exists() for i in (0, 3)):
            raise ValueError("Use the installed catalog setup or remove the mod through Browse first.")
        if catalog and not (PACKAGE.parent/"mod.toml").is_file():
            raise ValueError("Install the native mod through Browse before setup.")
        if any(os.path.lexists(DEST[i]) for i in indices) and not args.replace_existing:
            raise ValueError("Existing installation found. Review it and pass --replace-existing to back it up.")
        if platform.machine()!="x86_64" or not (DATA/"PengVIn/current/pengvin").is_file() or not (MODS/"vise/mod.toml").is_file():
            raise ValueError("Requires x86_64 PengVIn and installed VISE. See README.")
        vise = tomllib.loads((MODS/"vise/mod.toml").read_text())
        # The plugin checks VISE ABI compatibility at load, so accept any installed version here.
        print("Using installed VISE", vise.get("version", "(unknown version)"))
        missing = [name for name in ("ffmpeg","pactl","pacat","parec") if not shutil.which(name)]
        if missing:
            raise ValueError("Install these system tools with your distribution: "+", ".join(missing))
        lab = args.virtual_lab.resolve() if args.virtual_lab else None
        if lab:
            if not shutil.which("pw-cli"):
                raise ValueError("Virtual Android requires PipeWire. Install pw-cli through your distribution.")
            profile = (lab/"active-profile").read_text().strip() if (lab/"active-profile").exists() else "15"
            sdk, guest = ("sdk36","guest-name-36") if profile=="36" else ("sdk","guest-name")
            if profile not in ("36","15") or not all((lab/p).exists() for p in
                ("venv/bin/python","proto/emulator_controller_pb2.py", "proto/emulator_controller_pb2_grpc.py",
                 "avds", guest, "sdk/emulator/emulator", "sdk/platform-tools/adb", sdk+"/system-images")):
                raise ValueError("Incomplete virtual development lab. See README.")
        with tempfile.TemporaryDirectory(dir=HOME) as tmp:
            stage = Path(tmp)
            physical = not args.skip_physical and prepare_tools(args.scrcpy_archive, stage)
            if not physical and not lab:
                raise ValueError("No usable provider selected. Nothing installed.")
            shutil.copytree(PACKAGE/"runtime", stage/"runtime")
            tools = stage/"runtime/build/pengvin"
            tools.mkdir(parents=True)
            if physical:
                (stage/TOOL).rename(tools/TOOL)
            if lab:
                (tools/"virtual-lab").symlink_to(lab, target_is_directory=True)
            if not catalog:
                shutil.copytree(PACKAGE/"mod", stage/"mod")
                shutil.copytree(PACKAGE/"supervisor", stage/"supervisor")
            backup = Path(tempfile.mkdtemp(prefix="previous-", dir=HOME))
            # Roll back these renames before temporary staging is cleaned up.
            with ExitStack() as transaction:
                for idx in indices:
                    source, target = ("mod","runtime","desktop","supervisor")[idx], DEST[idx]
                    if os.path.lexists(target):
                        move(target, backup/str(idx), transaction)
                    move(stage/source, target, transaction)
                (stage/"receipt").write_text(json.dumps({"mod_id":"fruitbridge", "backup":backup.name, "catalog":catalog, "supervisor_only":catalog, "standalone_split":not catalog})+"\n")
                move(stage/"receipt", RECEIPT, transaction)
                transaction.pop_all()
        print("Setup complete. Enable FruitBridge, FruitBridge Supervisor and VISE. Launch PengVIn normally.")
        if physical:
            print("Select your USB serial in the private configuration as described in INSTALL.md or INSTALL.es.md.")


def game_running():
    target = DATA/"PengVIn/current/pengvin"
    for path in Path("/proc").glob("[0-9]*/exe"):
        try:
            if path.samefile(target):
                return True
        except OSError:
            continue
    return False


if __name__=="__main__":
    try:
        main()
    except (OSError, ValueError, EOFError, tarfile.TarError) as error:
        sys.exit(str(error))
