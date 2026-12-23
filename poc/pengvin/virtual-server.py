#!/usr/bin/env python3
from endpoint import tool_root, title_peer
"""Private PengVIn MMAP provider for the isolated Nobara AVD."""
from endpoint import endpoint
from camera import cameras, emulator_arguments, game_link
from media import media_controls, mic_control, playback, private_audio_devices
from concurrent.futures import ThreadPoolExecutor
from private_adb import private_adb
import contextlib
import json
import mmap
import os
import re
from pathlib import Path
import select
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import threading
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


def adjust_volume(action):
    try:
        mode = next((line for line in shell("dumpsys", "audio").splitlines() if "Actual mode =" in line), "")
        call = "MODE_IN_COMMUNICATION" in mode or "MODE_IN_CALL" in mode
        shell("cmd", "audio", "adj-volume", "0" if call else "3", "RAISE" if action == 5 else "LOWER")
    except (OSError, subprocess.SubprocessError):
        print("Android volume adjustment unavailable", file=sys.stderr)


def recording_rate():
    """The rate of Android's open microphone input, or None.

    Android has one input. The first app to record picks its rate, and every later
    app gets that quality until all of them stop.
    """
    try:
        text = shell("dumpsys", "media.audio_flinger")
    except (OSError, subprocess.SubprocessError):
        return None
    for thread in re.findall(r"^Input thread.*?(?=^(?:Input|Output) thread|\Z)", text, re.S | re.M):
        rate = re.search(r"Sample rate: (\d+) Hz", thread)
        if rate and re.search(r"Standby: no", thread):
            return int(rate[1])
    return None


class BackgroundCalls:
    """Let apps that are already recording continue after the user leaves them.

    Android silences such apps a few seconds after they leave the foreground and
    later freezes them. This runs only by explicit user choice, only while the
    virtual microphone is on, and is undone when it is muted.
    """
    HOLD_MS = 4 * 60 * 60 * 1000

    def __init__(self):
        self._stop = threading.Event()
        self._worker = None
        self._delegated = set()

    @staticmethod
    def _guest(*args):
        with contextlib.suppress(OSError, subprocess.SubprocessError):
            return shell(*args)
        return ""

    def reset(self):
        # Also clears a value left by a session that ended abruptly.
        self._guest("settings", "delete", "global", "app_ops_constants")

    def __call__(self, keep):
        if self._worker is not None:
            self._stop.set()
            self._worker.join()
            self._worker = None
            self._stop.clear()
        if keep:
            hold = ",".join(f"{name}_state_settle_time={self.HOLD_MS}" for name in ("top", "fg_service", "bg"))
            self._guest("settings", "put", "global", "app_ops_constants", hold)
            self._worker = threading.Thread(target=self._follow)
            self._worker.start()
            print("Background calls enabled while the microphone is on", file=sys.stderr, flush=True)
        else:
            for package in self._delegated:
                self._delegate(package, "stop")
            self._delegated.clear()
            self.reset()

    def _delegate(self, package, action):
        self._guest("cmd", "activity", "set-foreground-service-delegate", "--user", "0", package, action)

    def _follow(self):
        while not self._stop.is_set():
            active = self._guest("dumpsys", "audio").split("RecordActivityMonitor", 1)[-1]
            for package in re.findall(r"source client=.* pack:([A-Za-z0-9_.]+) ", active):
                if package not in self._delegated and "." in package:
                    self._delegated.add(package)
                    self._delegate(package, "start")
            self._stop.wait(3)


class InputRepair:
    """Reopen Android's microphone input when the emulator's sound card stalls.

    A pause of about 0.15 s in the emulator can overrun the guest's capture stream.
    Its driver never recovers: Android keeps the recording open and hands silence to
    the app until the input is closed. Preferring another input for an instant and
    then dropping that preference makes Android close and reopen it, so the app keeps
    its call. This runs only while the virtual microphone is on.
    """
    TAG = "android.hardware.audio@7.1-impl.ranchu"
    # Binder codes of setPreferredDevicesForCapturePreset and its clear call. They
    # belong to one Android build, so no other build is ever sent them.
    BUILD, SET, CLEAR = "13818094", 174, 175
    # MIC, CAMCORDER, VOICE_RECOGNITION, VOICE_COMMUNICATION, UNPROCESSED, VOICE_PERFORMANCE
    SOURCES = "1 5 6 7 9 10"
    # One input device: type remote submix, address "0", no name, profiles or descriptors.
    DEVICE = "i32 1 i32 1 i32 1 i32 25 s16 0 s16 '' i32 -2147483392 i32 0 i32 0"

    def __init__(self):
        self._watch = self._reader = None

    def __call__(self, on):
        if self._watch is not None:
            self._watch.terminate()
            self._watch.wait(5)
            self._reader.join()
            self._watch.stdout.close()
            self._watch = self._reader = None
        if on:
            try:
                if shell("getprop", "ro.build.version.incremental") != self.BUILD:
                    print("Microphone repair is not available for this Android build", file=sys.stderr, flush=True)
                    return
                self._watch = subprocess.Popen([*ADB[:-1], "logcat", "-T", "1", "-v", "brief", "-s", self.TAG + ":W"],
                                               stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, errors="replace")
            except (OSError, subprocess.SubprocessError):
                return
            self._reader = threading.Thread(target=self._follow, args=(self._watch.stdout,))
            self._reader.start()

    def _follow(self, lines):
        last, wait = float("-inf"), 2
        for line in lines:
            now = time.monotonic()
            if "pcm_readi failed" not in line or now - last < wait:
                continue
            # Errors that go on right after a reopening mean it did not help: slow down.
            wait = min(wait * 2, 30) if now - last < wait + 1 else 2
            with contextlib.suppress(OSError, subprocess.SubprocessError):
                shell(f"for p in {self.SOURCES}; do service call audio {self.SET} i32 $p {self.DEVICE}; "
                      f"service call audio {self.CLEAR} i32 $p; done")
                print("Android microphone input stalled; reopened", file=sys.stderr, flush=True)
            last = time.monotonic()


class Rotation:
    """Follow Android's display rotation and flip it on request.

    Apps normally choose: a full-screen video turns the display by itself. The
    rotation key overrides that choice until it is pressed again.
    """
    READ = "dumpsys window displays | grep -m1 -oE 'mCurrentRotation=ROTATION_[0-9]+'"
    TURNS = {"0": 0, "90": 1, "180": 2, "270": 3}

    def __init__(self):
        self.turn = 0
        self._forced = False
        self._lock = threading.RLock()
        self._for_camera = False
        self.release()  # Also clears an override left by an earlier session.

    @contextlib.contextmanager
    def following(self):
        watch = subprocess.Popen([*ADB, f"while {self.READ}; do sleep .4; done"],
                                 stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        reader = threading.Thread(target=self._follow, args=(watch.stdout,))
        reader.start()
        try:
            yield
        finally:
            watch.terminate()
            watch.wait(5)
            reader.join()
            watch.stdout.close()

    def _follow(self, lines):
        for line in lines:
            self._read(line)

    def _read(self, text):
        self.turn = self.TURNS.get(text.strip().rpartition("_")[2], self.turn)

    def release(self):
        self._forced = False
        with contextlib.suppress(OSError, subprocess.SubprocessError):
            shell("cmd window fixed-to-user-rotation default; cmd window user-rotation free")

    def _force(self, turn):
        self._forced = True
        shell(f"cmd window user-rotation lock {turn}; cmd window fixed-to-user-rotation enabled")

    @contextlib.contextmanager
    def landscape_camera(self, lens):
        """Turn Android sideways while an app uses the rear camera.

        The rear camera shows the wide game picture, which is tiny on an upright
        screen. The rotation key still overrides this until the camera closes.
        """
        done = threading.Event()

        def follow():
            seen, idle = False, 0
            while not done.wait(.2):
                if lens.active:
                    idle = 0
                    if not seen:
                        seen = True
                        with self._lock, contextlib.suppress(OSError, subprocess.SubprocessError):
                            self._read(shell(self.READ))
                            if not self.turn & 1:
                                self._for_camera = True
                                self._force(1)
                elif seen:
                    # Apps close and reopen the camera while they turn.
                    idle += 1
                    if idle >= 12:
                        seen = False
                        with self._lock:
                            if self._for_camera:
                                self._for_camera = False
                                self.release()

        worker = threading.Thread(target=follow)
        worker.start()
        try:
            yield
        finally:
            done.set()
            worker.join()

    def flip(self):
        with self._lock, contextlib.suppress(OSError, subprocess.SubprocessError):
            self._for_camera = False
            self._read(shell(self.READ))
            sideways = self.turn & 1
            if self._forced:
                self.release()
                time.sleep(.7)
                self._read(shell(self.READ))
                if self.turn & 1 != sideways:
                    return
            self._force(1 - sideways)


class Controls:
    """The player's keyboard and controller while the large window is open.

    Keys go to the emulator's own keyboard. The controller is a virtual input
    device made by Android's `uinput` tool; it disappears when that tool ends.
    """
    BUTTONS = {0: 315, 1: 314, 2: 304, 3: 305, 4: 307, 5: 308, 10: 310, 11: 311, 12: 317, 13: 318}
    AXES = {1: 0, 2: 1, 3: 3, 4: 4, 5: 2, 6: 5}
    HATS = {17: (6, 7), 16: (8, 9)}

    def __init__(self, stub, metadata):
        self._stub, self._metadata = stub, metadata
        self._keys = set()
        self._pad = None
        self._state = [0] * 7
        self._wanted = list(self._state)
        self._ready = 0
        self._used = False
        self.open = False

    def _key(self, code, down):
        kind = pb.KeyboardEvent.keydown if down else pb.KeyboardEvent.keyup
        self._stub.sendKey(pb.KeyboardEvent(codeType=pb.KeyboardEvent.Evdev, eventType=kind, keyCode=code),
                           metadata=self._metadata, timeout=1)

    def key(self, code, down):
        if not self.open or not 0 < code < 128 or (code in self._keys) == bool(down):
            return
        (self._keys.add if down else self._keys.discard)(code)
        self._key(code, down)

    def pad(self, field, value):
        if self.open and field < len(self._wanted):
            self._wanted[field] = value
            self._used = True

    def _write(self, **command):
        self._pad.stdin.write((json.dumps({"id": 1, **command}) + "\n").encode())
        self._pad.stdin.flush()

    def _connect(self):
        self._pad = subprocess.Popen([*ADB[:-1], "shell", "-T", "uinput -"], stdin=subprocess.PIPE,
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        def axis(code, low, high, flat=0):
            return {"code": code, "info": {"value": 0, "minimum": low, "maximum": high,
                                           "fuzz": 0, "flat": flat, "resolution": 0}}
        # These ids select Android's stock layout for a common USB controller.
        self._write(command="register", name="FruitBridge Controller", vid=0x045e, pid=0x028e, bus="usb",
                    configuration=[{"type": 100, "data": [1, 3]},
                                   {"type": 101, "data": sorted([*self.BUTTONS.values(), 316])},
                                   {"type": 103, "data": [0, 1, 2, 3, 4, 5, 16, 17]}],
                    abs_info=[*(axis(code, -32768, 32767, 128) for code in (0, 1, 3, 4)),
                              *(axis(code, 0, 255) for code in (2, 5)), *(axis(code, -1, 1) for code in (16, 17))])
        # Android needs a moment to open the new device; earlier events are lost.
        self._ready = time.monotonic() + 1

    def flush(self):
        """Send the controller's changes since the last call as one report."""
        if not self.open or self._wanted == self._state and self._pad is not None:
            return
        if self._pad is None:
            if not self._used:
                return
            self._connect()
        if time.monotonic() < self._ready or self._pad.poll() is not None:
            return
        old, new = self._state, self._wanted
        events = []
        for bit, code in self.BUTTONS.items():
            if (old[0] ^ new[0]) >> bit & 1:
                events += [1, code, new[0] >> bit & 1]
        for code, (low, high) in self.HATS.items():
            before, after = ((v[0] >> high & 1) - (v[0] >> low & 1) for v in (old, new))
            if before != after:
                events += [3, code, after]
        for field, code in self.AXES.items():
            if old[field] != new[field]:
                value = new[field]
                events += [3, code, value - 65536 if field < 5 and value > 32767 else value]
        self._state = list(new)
        if events:
            with contextlib.suppress(OSError):
                self._write(command="inject", events=[*events, 0, 0, 0])

    def mode(self, on):
        if on:
            self.open = True
            return
        self.open = False
        for code in self._keys:
            with contextlib.suppress(grpc.RpcError):
                self._key(code, False)
        self._keys.clear()
        self._used = False
        self._state, self._wanted = [0] * 7, [0] * 7
        if self._pad is not None:
            with contextlib.suppress(OSError):
                self._pad.stdin.close()
            try:
                self._pad.wait(2)
            except subprocess.TimeoutExpired:
                self._pad.kill()
                self._pad.wait()
            self._pad = None


def integrated_graphics(root=Path("/sys/bus/pci/devices")):
    """Run Android on an AMD integrated GPU when the game has its own AMD card.

    A game that fills the card's memory stutters if Android takes part of it.
    Set FRUITBRIDGE_ANDROID_GPU=main to keep Android on the main card.
    """
    if os.environ.get("FRUITBRIDGE_ANDROID_GPU") == "main":
        return {}
    integrated, cards = [], 0
    for device in root.iterdir():
        try:
            if (device / "driver").resolve().name != "amdgpu" or not any((device / "drm").glob("renderD*")):
                continue
            # Integrated graphics only reserve a little system memory.
            if int((device / "mem_info_vram_total").read_text()) < 3 << 30:
                integrated.append(device)
            else:
                cards += 1
        except (OSError, ValueError):
            continue
    if len(integrated) != 1 or not cards:
        return {}
    vendor, model = ((integrated[0] / name).read_text().strip().removeprefix("0x") for name in ("vendor", "device"))
    return {"DRI_PRIME": "pci-" + integrated[0].name.replace(":", "_").replace(".", "_"),
            "MESA_VK_DEVICE_SELECT": f"{vendor}:{model}!",
            "MESA_VK_DEVICE_SELECT_FORCE_DEFAULT_DEVICE": "1"}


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
    graphics = integrated_graphics()
    env.update(graphics)
    print("Android graphics: " + ("integrated" if graphics else "main card"), file=sys.stderr, flush=True)
    for old in sorted(LAB.glob("session-virtual-*.log"), key=lambda file: file.stat().st_mtime, reverse=True)[9:]:
        old.unlink(missing_ok=True)
    camera_changed = threading.Event()
    # The camera pipes must outlive the emulator that reads them.
    with cameras(camera_changed.set) as lenses, contextlib.ExitStack() as audio, (LAB / f"session-virtual-{time.time_ns()}.log").open("x") as log:
        input_sink, discard_sink = audio.enter_context(private_audio_devices())
        env.update(PULSE_SOURCE=input_sink+".monitor", PULSE_SINK=discard_sink,
                   PULSE_SERVER=os.environ.get("PULSE_SERVER") or "unix:"+str(RUNTIME/"pulse/native"))
        proc = subprocess.Popen([SDK / "emulator/emulator", "-avd", name, "-port", "5584",
                                 "-qt-hide-window", "-no-metrics", "-no-snapshot", "-audio", "pa",
                                 "-no-boot-anim", "-gpu", "host", "-accel", "on",
                                 "-netdelay", "none", "-netspeed", "full",
                                 "-grpc", "8566", "-grpc-use-token",
                                 # Emulator 37.3.10 can lose the order of guest Vulkan commands. Chrome
                                 # then freezes and two host threads spin until it is closed.
                                 "-feature", "-VulkanQueueSubmitWithCommands",
                                 *emulator_arguments(lenses)], env=env, stdout=log, stderr=log)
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
            with grpc.insecure_channel("127.0.0.1:8566") as channel:
                stub = EmulatorControllerStub(channel)
                metadata = (("authorization", "Bearer " + fields["grpc.token"]),)
                background = BackgroundCalls()
                background.reset()
                def send_media(key):
                    if proc.poll() is None and shell("getprop", "ro.boot.qemu.avd_name") == name:
                        if key in ("KEYCODE_VOLUME_DOWN", "KEYCODE_VOLUME_UP"):
                            adjust_volume(4 if key == "KEYCODE_VOLUME_DOWN" else 5)
                        else:
                            shell("input", "keyevent", key)

                with game_link(lenses, camera_changed), media_controls(send_media), mic_control(stub, metadata, pb, input_sink, proc.pid, background, recording_rate, InputRepair()), playback(stub, metadata, pb):
                    rotation = Rotation()
                    if not lenses:
                        print("Cameras unavailable: FFmpeg offers no libx264 or libopenh264 encoder", file=sys.stderr, flush=True)
                    with rotation.landscape_camera(lenses["back"]) if lenses else contextlib.nullcontext():
                        yield stub, metadata, rotation
        finally:
            # Release audio routes before waiting for the emulator to power off.
            audio.close()
            if proc.poll() is None and verified:
                with contextlib.suppress(subprocess.SubprocessError):
                    if shell("getprop", "ro.boot.qemu.avd_name") == name:
                        shell("reboot", "-p")
                        proc.wait(30)
            if proc.poll() is None:
                proc.terminate()
                proc.wait(20)


def stream(client, stub, metadata, rotation):
    pending = bytearray()
    last_touch = None
    controls = Controls(stub, metadata)

    def touch(x, y, pressure):
        event = pb.TouchEvent(touches=[pb.Touch(x=x, y=y, pressure=pressure, identifier=0)])
        stub.sendTouch(event, metadata=metadata, timeout=1)

    client.settimeout(1)
    with tempfile.NamedTemporaryFile(dir="/dev/shm", prefix="fruitbridge-") as image:
        image.truncate(SIZE)
        request = pb.ImageFormat(format=pb.ImageFormat.RGBA8888, width=WIDTH, height=HEIGHT,
                                 transport=pb.ImageTransport(channel=pb.ImageTransport.MMAP,
                                                             handle=Path(image.name).as_uri()))
        with mmap.mmap(image.fileno(), SIZE) as pixels, rotation.following(), ThreadPoolExecutor(max_workers=1) as volume:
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
                            if action == 6 and x == y == 0:
                                volume.submit(rotation.flip)
                                continue
                            if action == 7:
                                controls.key(x, y)
                                continue
                            if action == 8:
                                controls.pad(x, y)
                                continue
                            if action == 9:
                                controls.mode(x == 1)
                                continue
                            if x >= WIDTH or y >= HEIGHT or action > 3:
                                raise ValueError("Invalid touch packet")
                            if action == 0 or (last_touch is not None and action == 2):
                                last_touch = (x, y)
                                touch(x, y, 1024)
                            elif last_touch is not None and action in (1, 3):
                                touch(*(last_touch if action == 3 else (x, y)), 0)
                                last_touch = None
                    controls.flush()
                    if time.monotonic() >= deadline:
                        deadline = time.monotonic() + 1/30
                        frame = stub.getScreenshot(request, metadata=metadata, timeout=2)
                        if frame.image or (frame.format.width, frame.format.height) != (WIDTH, HEIGHT):
                            raise RuntimeError("Unexpected MMAP frame layout")
                        # The first alpha value carries the rotation; 255 is upright.
                        pixels[3] = 255 - rotation.turn
                        client.sendall(pixels)
            finally:
                controls.mode(False)
                if last_touch is not None:
                    touch(*last_touch, 0)


def main():
    os.umask(0o077)
    with private_adb(ADB[0]), endpoint() as listener, contextlib.ExitStack() as lifetime:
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
