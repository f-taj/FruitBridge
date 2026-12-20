#!/usr/bin/env python3
"""Supervise the PengVIn game and its selected Android provider."""
import contextlib
import json
import struct
from mic_sources import sources
import os
from pathlib import Path
import select
import shutil
import socket
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent


def command(mode):
    if mode == "virtual":
        python = HERE.parents[1] / "build/pengvin/virtual-lab/venv/bin/python"
        return [python, HERE / "virtual-server.py"]
    config = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config") / "fruitbridge"
    serial = (config / "usb-serial").read_text().strip()
    if not serial or len(serial.split()) != 1:
        raise ValueError("Select a USB serial in the FruitBridge configuration.")
    return [sys.executable, HERE / "physical-server.py", "--raw", "--direct-touch", serial]


def stop(child):
    if child is not None and child.poll() is None:
        child.terminate()
        child.wait()


def launch():
    if sys.argv[1:] not in ([], ["--virtual"]):
        raise ValueError("Usage: launch.py [--virtual]")
    data = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local/share")
    with tempfile.TemporaryDirectory(dir=os.environ["XDG_RUNTIME_DIR"], prefix="fruitbridge-") as directory, contextlib.ExitStack() as stack:
        listeners = {}
        env = dict(os.environ, FRUITBRIDGE_MIC_SOCKET=str(Path(directory) / "mic"))
        for mode, key in (("physical", "FRUITBRIDGE_VIDEO_SOCKET"), ("virtual", "FRUITBRIDGE_VIRTUAL_SOCKET")):
            # Only advertise a provider that this installation can start.
            env.pop(key, None)
            tools = HERE.parents[1] / "build/pengvin"
            if mode == "physical":
                usb = tools / "scrcpy-linux-x86_64-v5.1"
                config = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home()/".config") / "fruitbridge/usb-serial"
                ready = (all(os.access(usb / name, os.X_OK) for name in ("adb", "scrcpy"))
                         and config.is_file() and len(config.read_text().split()) == 1
                         and shutil.which("ffmpeg"))
            else:
                lab = tools / "virtual-lab"
                ready = (os.access("/dev/kvm", os.R_OK | os.W_OK)
                         and all(os.access(lab / name, os.X_OK) for name in
                                 ("venv/bin/python", "sdk/emulator/emulator", "sdk/platform-tools/adb"))
                         and (lab / "proto/emulator_controller_pb2_grpc.py").is_file()
                         and all(shutil.which(tool) for tool in ("pactl", "pacat", "parec")))
            if not ready:
                continue
            listener = stack.enter_context(socket.socket(socket.AF_UNIX))
            path = str(Path(directory) / mode)
            listener.bind(path)
            listener.listen(1)
            listeners[listener] = mode
            env[key] = path
        audio_clock = Path(directory) / "audio-clock"
        audio_clock.write_bytes(bytes(8))
        env["FRUITBRIDGE_AUDIO_CLOCK"] = str(audio_clock)
        picker_socket = stack.enter_context(socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM))
        env["FRUITBRIDGE_PICKER_SOCKET"] = str(Path(directory) / "choose")
        env["FRUITBRIDGE_SOURCE_FILE"] = str(Path(directory) / "source")
        picker_socket.bind(env["FRUITBRIDGE_PICKER_SOCKET"])
        picker_socket.setsockopt(socket.SOL_SOCKET, socket.SO_PASSCRED, 1)
        devices = sources()
        env["FRUITBRIDGE_SOURCE_LABELS"] = json.dumps({"labels": [label for _, label in devices]})
        game = subprocess.Popen([data / "PengVIn/current/pengvin", "run"], env=env)
        active = child = None
        try:
            while game.poll() is None:
                if child is not None and child.poll() is not None:
                    active = child = None
                ready, _, _ = select.select([picker_socket, *(s for s in listeners if s != active)], [], [], .2)
                for listener in ready:
                    if listener is picker_socket:
                        packet, creds, _, _ = listener.recvmsg(8, socket.CMSG_SPACE(12))
                        if len(packet) == 1 and packet[0] < len(devices) and creds and creds[0][:2] == (socket.SOL_SOCKET, socket.SCM_CREDENTIALS):
                            pid, uid, _ = struct.unpack("3i", creds[0][2])
                            if uid == os.getuid() and Path(f"/proc/{pid}/exe").resolve().name == "pengvin":
                                target = Path(env["FRUITBRIDGE_SOURCE_FILE"])
                                temp = target.with_suffix(".new")
                                temp.write_text(devices[packet[0]][0])
                                temp.replace(target)
                        continue
                    stop(child)
                    active = child = None
                    fd = listener.fileno()
                    try:
                        child = subprocess.Popen(command(listeners[listener]), pass_fds=(fd,),
                                                 env=dict(env, FRUITBRIDGE_LISTEN_FD=str(fd)))
                        active = listener
                    except (OSError, ValueError) as exc:
                        print(exc, file=sys.stderr)
                        conn, _ = listener.accept()
                        conn.close()
            return game.returncode
        finally:
            stop(child)


if __name__ == "__main__":
    try:
        sys.exit(launch())
    except (ValueError, OSError, RuntimeError) as exc:
        print(exc, file=sys.stderr)
        if shutil.which("kdialog"):
            subprocess.run(["kdialog", "--error", str(exc)])
        sys.exit(1)
