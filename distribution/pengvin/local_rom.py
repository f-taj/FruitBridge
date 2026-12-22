"""Import the known API 36 development image into a separate per-user AVD."""
from pathlib import Path
import hashlib
import os
import secrets
import shlex
import shutil
import stat
import subprocess
import tempfile
import zipfile

IMAGE = "system-images/android-36/google_apis_playstore/x86_64"
DIGEST = "279c419c2829627e2bb95104f47e6de02ca9d14774506195d5db93d71bd583c8"
SIZE = 1924689206
NAME = "x86_64-36_r07.zip"
URL = "https://dl.google.com/android/repository/sys-img/google_apis_playstore/" + NAME
TERMS = "https://developer.android.com/studio/terms"


def downloads():
    """The desktop's download folder, which may be localized."""
    try:
        path = Path(subprocess.check_output(["xdg-user-dir", "DOWNLOAD"], text=True, timeout=3).strip())
    except (OSError, subprocess.SubprocessError):
        path = Path()
    return path if path.is_absolute() else Path.home() / "Downloads"


def find_image():
    """Look only for Google's exact file name and size in the download folder."""
    path = downloads() / NAME
    return path if path.is_file() and path.stat().st_size == SIZE else None


def open_page(url):
    try:
        subprocess.run(["xdg-open", url], check=True, timeout=15,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    except (OSError, subprocess.SubprocessError):
        print("Open this address in your browser:", url)


def get_image():
    """Guide the user to Google's own download. FruitBridge never fetches the image."""
    print("Virtual Android needs one file from Google:")
    print("  Android 16 (API 36) with Google Play, x86_64, revision 7")
    print("  File: ", NAME, f"({SIZE/1e9:.2f} GB)")
    print("  From: ", URL)
    print("  Terms:", TERMS)
    found = find_image()
    if not found:
        if input("Type OPEN to read Google's terms in your browser, or press Enter to stop: ").strip() != "OPEN":
            return None
        open_page(TERMS)
        if input("If you accept them, type DOWNLOAD to start Google's download in your browser: ").strip() != "DOWNLOAD":
            return None
        open_page(URL)
        print("Your browser is downloading the file. Keep it zipped in", downloads())
        input("Press Enter when the download has finished: ")
        found = find_image()
        if not found:
            raise ValueError(f"{NAME} is not complete in {downloads()}. Run get-image again when it finishes, "
                             "or use import-rom --rom with its location.")
    print("Checking", found, flush=True)
    with found.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != DIGEST:
            raise ValueError("This file does not match Google's original image. Download it again.")
    print("Image verified. Continue with import-rom; it finds this file by itself.")
    return found


def choose_file(path):
    print("Reads only the selected ZIP locally to verify its hash, ABI, tags and partitions.")
    print("Creates separate Android storage. No upload, account inspection or ROM download.", flush=True)
    path = path or find_image()
    if path:
        print("Using", path, flush=True)
        return path
    try:
        import tkinter
        from tkinter import filedialog
    except ImportError as error:
        raise ValueError("Use --rom /path/to/image.zip when Tk is unavailable.") from error
    try:
        root = tkinter.Tk()
    except tkinter.TclError as error:
        raise ValueError("Use --rom /path/to/image.zip if no graphical file picker is available.") from error
    try:
        root.withdraw()
        result = filedialog.askopenfilename(title="Select local Android 16 Google Play image",
                                            filetypes=[("System image ZIP", "*.zip")])
    finally:
        root.destroy()
    if not result:
        raise ValueError("Selection cancelled.")
    return Path(result)


def extract(path, work, sdk):
    snapshot = work / "selected.zip"
    with path.open("rb") as source:
        info = os.fstat(source.fileno())
        if not stat.S_ISREG(info.st_mode) or info.st_size != SIZE:
            raise ValueError("Unsupported image size. Expected the original API 36 Play x86_64 revision 7 ZIP.")
        with snapshot.open("xb") as output:
            shutil.copyfileobj(source, output, 1024*1024)
    with snapshot.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != DIGEST:
            raise ValueError("Unknown image digest; existing Android data was not modified.")
        with zipfile.ZipFile(stream) as archive:
            metadata = dict(line.split("=", 1) for line in archive.read("x86_64/source.properties").decode().splitlines() if "=" in line)
            expected = {"AndroidVersion.ApiLevel":"36", "SystemImage.Abi":"x86_64",
                        "SystemImage.TagId":"google_apis_playstore", "Pkg.Revision":"7"}
            if any(metadata.get(k) != v for k,v in expected.items()):
                raise ValueError("Incompatible Google Play profile.")
            names = archive.namelist()
            if any("x86_64/"+n not in names for n in ("system.img","vendor.img","ramdisk.img","kernel-ranchu")):
                raise ValueError("Required Android partition missing.")
            for item in archive.infolist():
                member = Path(item.filename)
                if member.parts[:1] != ("x86_64",) or ".." in member.parts or stat.S_ISLNK(item.external_attr >> 16):
                    raise ValueError("Unexpected archive entry.")
            archive.extractall(sdk / Path(IMAGE).parent)
    snapshot.unlink()


def provision(home, path, external, python):
    external = external.resolve()
    # Keep the venv path: resolving its interpreter symlink would lose site-packages.
    python = python.absolute()
    for item in ("emulator/emulator","platform-tools/adb","emulator/lib/emulator_controller.proto"):
        if not (external/item).is_file():
            raise ValueError("Missing tool in the user-provided Android SDK: "+item)
    subprocess.run([python,"-I","-c","import grpc, grpc_tools.protoc, google.protobuf"], check=True)
    dest = home/"virtual/android36-play-r7"
    dest.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    if os.path.lexists(dest):
        raise ValueError("This profile already exists. Install with --virtual-lab pointing to it; its userdata was preserved.")
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        work = Path(tmp)
        lab = work/"lab"
        sdk = lab/"sdk"
        sdk.mkdir(parents=True)
        extract(path, work, sdk)
        for item in ("emulator","platform-tools"):
            (sdk/item).symlink_to(external/item, target_is_directory=True)
        (lab/"sdk36").symlink_to("sdk", target_is_directory=True)
        proto = lab/"proto"
        proto.mkdir()
        schema = sdk/"emulator/lib/emulator_controller.proto"
        subprocess.run([python,"-I","-m","grpc_tools.protoc","-I"+str(schema.parent),
                        "--python_out="+str(proto),"--grpc_python_out="+str(proto),schema],check=True)
        wrapper = lab/"venv/bin/python"
        wrapper.parent.mkdir(parents=True)
        wrapper.write_text('#!/bin/sh\nexec '+shlex.quote(str(python))+' "$@"\n')
        wrapper.chmod(0o700)
        (lab/"home").mkdir()
        name = "FB_Nobara_Play36_"+secrets.token_hex(6)
        (lab/"active-profile").write_text("36\n")
        (lab/"guest-name-36").write_text(name+"\n")
        avd = lab/"avds"/(name+".avd")
        avd.mkdir(parents=True)
        settings = {"AvdId":name,"avd.ini.displayname":name,"abi.type":"x86_64","hw.cpu.arch":"x86_64",
                    "hw.cpu.ncore":"2","hw.ramSize":"3072","hw.lcd.width":"512","hw.lcd.height":"1024",
                    "hw.lcd.density":"240","hw.gpu.enabled":"yes","hw.gpu.mode":"host","hw.audioInput":"yes",
                    "hw.audioOutput":"yes","hw.keyboard":"yes","disk.dataPartition.size":"32G","image.sysdir.1":IMAGE+"/",
                    "tag.id":"google_apis_playstore","target":"android-36","PlayStore.enabled":"true"}
        (avd/"config.ini").write_text("".join(f"{k}={v}\n" for k,v in settings.items()))
        (avd.parent/(name+".ini")).write_text(f"avd.ini.encoding=UTF-8\npath={dest/'avds'/avd.name}\ntarget=android-36\n")
        lab.chmod(0o700)
        lab.rename(dest)
    return dest
