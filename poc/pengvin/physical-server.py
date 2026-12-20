"""Private single-user capture endpoint for the PengVIn preview."""
from endpoint import tool_root, title_peer
import argparse
import os
from pathlib import Path
import selectors
import signal
import socket
import struct
import sys
import subprocess
from endpoint import endpoint
from media import physical_audio, media_controls
import touch

def stop_server(_signum, _frame):
    # Unwind the active capture before the game launcher reaps this helper.
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    raise SystemExit(0)


signal.signal(signal.SIGTERM, stop_server)
parser = argparse.ArgumentParser()
parser.add_argument("serial")
parser.add_argument("--direct-touch", action="store_true")
parser.add_argument("--touch", action="store_true")
parser.add_argument("--raw", action="store_true", help="Use the direct H.264 preview transport")
args = parser.parse_args()
capture = ([sys.executable, str(Path(__file__).with_name("capture-raw.py").resolve())] if args.raw
           else [str(Path(__file__).with_name("capture-physical.sh").resolve())])
def send_media(key):
    adb = str(tool_root() / "scrcpy-linux-x86_64-v5.1/adb")
    devices = subprocess.check_output([adb, "devices", "-l"], text=True, timeout=2)
    if any(row.split()[:2] == [args.serial, "device"] and " usb:" in row for row in devices.splitlines()):
        subprocess.run([adb, "-s", args.serial, "shell", "input", "keyevent", key], timeout=2, check=True)


os.umask(0o077)
with endpoint() as server, physical_audio(args.serial) as connect_audio, media_controls(send_media):
    while True:
        client, _ = server.accept()
        with client:
            pid, uid, _ = struct.unpack("3i", client.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))
            if not title_peer(pid, uid):
                continue
            try:
                connect_audio()
            except (OSError, subprocess.SubprocessError):
                print("Physical audio unavailable", file=sys.stderr)
            proc = subprocess.Popen([*capture, args.serial] + (["--direct-touch"] if args.direct_touch else []), stdin=subprocess.PIPE if args.direct_touch else subprocess.DEVNULL, stdout=client, start_new_session=True)
            try:
                with selectors.DefaultSelector() as events:
                    events.register(client, selectors.EVENT_READ)
                    pending = bytearray()
                    adb = [str(tool_root() / "scrcpy-linux-x86_64-v5.1/adb"), "-s", args.serial]
                    while proc.poll() is None:
                        if not events.select(0.25):
                            continue
                        data = client.recv(4096 if args.direct_touch else touch.PACKET.size-len(pending))
                        if data and args.direct_touch:
                            try:
                                proc.stdin.write(data)
                                proc.stdin.flush()
                            except BrokenPipeError:
                                break
                            continue
                        if not data or not args.touch:
                            break
                        pending.extend(data)
                        if len(pending) == touch.PACKET.size:
                            try:
                                touch.dispatch(adb,pending)
                            except (OSError,subprocess.SubprocessError):
                                print("Touch unavailable on selected device", file=sys.stderr)
                            pending.clear()
            finally:
                if proc.stdin:
                    try:
                        proc.stdin.close()
                    except BrokenPipeError:
                        pass
                if proc.poll() is None:
                    os.killpg(proc.pid, signal.SIGTERM)
                proc.wait()
