#!/usr/bin/env python3
from endpoint import tool_root, title_peer
"""Private PengVIn MMAP provider for the isolated Nobara AVD."""
from endpoint import endpoint
from media import media_controls, mic_control, playback, private_audio_devices
from concurrent.futures import ThreadPoolExecutor
import hashlib
import contextlib
import mmap
import os
from pathlib import Path
import select
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import time

LAB = tool_root() / "virtual-lab"
SDK = LAB / "sdk"
sys.path.insert(0, str(LAB / "proto"))
import grpc
import emulator_controller_pb2 as pb
from emulator_controller_pb2_grpc import EmulatorControllerStub

WIDTH, HEIGHT = 512, 1024
SIZE = WIDTH * HEIGHT * 4
ADB = [SDK / "platform-tools/adb", "-s", "emulator-5584", "shell"]
RUNTIME = Path(os.environ["XDG_RUNTIME_DIR"])


def shell(*args):
    return subprocess.check_output([*ADB, *args], text=True, timeout=5,
                                   stderr=subprocess.DEVNULL).strip()


VOLUME_PACKAGE = "org.fruitbridge.volume"


def prepare_volume_receiver():
    apk = LAB.parents[1] / "virtual/volume-ui-tools/FruitBridgeVolume.apk"
    if not apk.is_file():
        return
    digest = "fa33437130b40ce2261016849c8af429369d8149e369c49a05ce74cbd98cf8f9"
    try:
        with apk.open("rb") as file:
            if hashlib.file_digest(file, "sha256").hexdigest() != digest:
                return
        installed = shell("pm", "list", "packages", VOLUME_PACKAGE)
        if "package:"+VOLUME_PACKAGE in installed.splitlines():
            return
        subprocess.run([*ADB[:-1], "install", str(apk)], check=True, timeout=25,
                       stdout=subprocess.DEVNULL)
    except (OSError, subprocess.SubprocessError):
        print("Android volume receiver unavailable", file=sys.stderr)


def adjust_volume(action):
    direction = "1" if action == 5 else "-1"
    try:
        reply = shell("am","broadcast","--receiver-foreground","-n",VOLUME_PACKAGE+"/.AdjustVolume",
                      "-a",VOLUME_PACKAGE+".ADJUST","--ei","direction",direction,"--ez","showUi","true")
        if "result=-1" not in reply:
            mode = next((line for line in shell("dumpsys","audio").splitlines() if "Actual mode =" in line), "")
            call = "MODE_IN_COMMUNICATION" in mode or "MODE_IN_CALL" in mode
            shell("cmd","audio","adj-volume","0" if call else "3","RAISE" if action == 5 else "LOWER")
    except (OSError, subprocess.SubprocessError):
        print("Android volume adjustment unavailable", file=sys.stderr)


@contextlib.contextmanager
def guest():
    profile_file = LAB / "active-profile"
    profile = os.environ.get("FRUITBRIDGE_ANDROID_PROFILE") or (profile_file.read_text().strip() if profile_file.is_file() else "15")
    if profile not in ("15", "36"):
        raise ValueError("Unsupported private AVD profile")
    sdk = LAB / ("sdk36" if profile == "36" else "sdk")
    name = (LAB / ("guest-name-36" if profile == "36" else "guest-name")).read_text().strip()
    if not name.startswith("FB_Nobara_") or not name.isidentifier():
        raise ValueError("Unexpected guest identity")
    for port in (5584, 5585, 8566):
        with socket.socket() as probe:
            probe.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            probe.bind(("127.0.0.1", port))
            probe.listen(1)
    env = dict(os.environ, ANDROID_HOME=str(sdk), ANDROID_SDK_ROOT=str(sdk),
               ANDROID_USER_HOME=str(LAB / "home"), ANDROID_AVD_HOME=str(LAB / "avds"))
    with private_audio_devices() as (input_sink, discard_sink), (LAB / f"virtual-{time.time_ns()}.log").open("x") as log:
        env.update(PULSE_SOURCE=input_sink+".monitor", PULSE_SINK=discard_sink,
                   PULSE_SERVER=os.environ.get("PULSE_SERVER") or "unix:"+str(RUNTIME/"pulse/native"))
        proc = subprocess.Popen([SDK / "emulator/emulator", "-avd", name, "-port", "5584",
                                 "-qt-hide-window", "-no-metrics", "-no-snapshot", "-audio", "pa",
                                 "-no-boot-anim", "-gpu", "host", "-accel", "on",
                                 "-grpc", "8566", "-grpc-use-token"], env=env, stdout=log, stderr=log)
        verified = False
        try:
            end = time.monotonic() + 150
            while proc.poll() is None and time.monotonic() < end:
                try:
                    verified = (shell("getprop", "ro.boot.qemu.avd_name") == name and
                                shell("getprop", "ro.kernel.qemu") == "1")
                    if verified and shell("getprop", "sys.boot_completed") == "1":
                        break
                except subprocess.SubprocessError:
                    pass
                time.sleep(.3)
            else:
                raise RuntimeError("Private AVD failed to boot")
            discovery = RUNTIME / "avd/running" / f"pid_{proc.pid}.ini"
            fields = dict(line.split("=", 1) for line in discovery.read_text().splitlines() if "=" in line)
            if fields.get("grpc.port") != "8566" or not fields.get("grpc.token"):
                raise RuntimeError("Missing authenticated emulator endpoint")
            shell("input", "keyevent", "KEYCODE_WAKEUP")
            shell("wm", "dismiss-keyguard")
            prepare_volume_receiver()
            with grpc.insecure_channel("127.0.0.1:8566") as channel:
                stub = EmulatorControllerStub(channel)
                metadata = (("authorization", "Bearer " + fields["grpc.token"]),)
                def send_media(key):
                    if proc.poll() is None and shell("getprop", "ro.boot.qemu.avd_name") == name:
                        if key in ("KEYCODE_VOLUME_DOWN", "KEYCODE_VOLUME_UP"):
                            adjust_volume(4 if key == "KEYCODE_VOLUME_DOWN" else 5)
                        else:
                            shell("input", "keyevent", key)

                with media_controls(send_media), mic_control(stub, metadata, pb, input_sink, proc.pid), playback(stub, metadata, pb):
                    yield stub, metadata
        finally:
            if proc.poll() is None and verified:
                with contextlib.suppress(subprocess.SubprocessError):
                    if shell("getprop", "ro.boot.qemu.avd_name") == name:
                        shell("reboot", "-p")
                        proc.wait(30)
            if proc.poll() is None:
                proc.terminate()
                proc.wait(20)


def stream(client, stub, metadata):
    pending = bytearray()
    last_touch = None

    def touch(x, y, pressure):
        event = pb.TouchEvent(touches=[pb.Touch(x=x, y=y, pressure=pressure, identifier=0)])
        stub.sendTouch(event, metadata=metadata, timeout=1)

    client.settimeout(1)
    with tempfile.NamedTemporaryFile(dir="/dev/shm", prefix="fruitbridge-") as image:
        image.truncate(SIZE)
        request = pb.ImageFormat(format=pb.ImageFormat.RGBA8888, width=WIDTH, height=HEIGHT,
                                 transport=pb.ImageTransport(channel=pb.ImageTransport.MMAP,
                                                             handle=Path(image.name).as_uri()))
        with mmap.mmap(image.fileno(), SIZE) as pixels, ThreadPoolExecutor(max_workers=1) as volume:
            deadline = time.monotonic()
            try:
                while True:
                    if select.select([client], [], [], max(0, deadline-time.monotonic()))[0]:
                        data = client.recv(4096)
                        if not data:
                            return
                        pending.extend(data)
                        while len(pending) >= 6:
                            action, x, y = struct.unpack_from("!3H", pending)
                            del pending[:6]
                            if action in (4, 5) and x == y == 0:
                                volume.submit(adjust_volume, action)
                                continue
                            if x >= WIDTH or y >= HEIGHT or action > 3:
                                raise ValueError("Invalid touch packet")
                            if action == 0 or (last_touch is not None and action == 2):
                                last_touch = (x, y)
                                touch(x, y, 1024)
                            elif last_touch is not None and action in (1, 3):
                                touch(*(last_touch if action == 3 else (x, y)), 0)
                                last_touch = None
                    if time.monotonic() >= deadline:
                        deadline = time.monotonic() + 1/30
                        frame = stub.getScreenshot(request, metadata=metadata, timeout=2)
                        if frame.image or (frame.format.width, frame.format.height) != (WIDTH, HEIGHT):
                            raise RuntimeError("Unexpected MMAP frame layout")
                        client.sendall(pixels)
            finally:
                if last_touch is not None:
                    touch(*last_touch, 0)


def main():
    os.umask(0o077)
    with endpoint() as listener, contextlib.ExitStack() as lifetime:
        controller = None
        while True:
            client, _ = listener.accept()
            with client:
                pid, uid, _ = struct.unpack("3i", client.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))
                if not title_peer(pid, uid):
                    continue
                if controller is None:
                    controller = lifetime.enter_context(guest())
                try:
                    stream(client, *controller)
                except (OSError, grpc.RpcError, ValueError, RuntimeError) as error:
                    print(f"Virtual session ended: {type(error).__name__}", file=sys.stderr)


def stop_server(_signum, _frame):
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    raise SystemExit(0)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, stop_server)
    main()
