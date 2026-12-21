"""Own a loopback-only ADB server for one provider lifetime."""
import contextlib
import os
import socket
import subprocess
import time


@contextlib.contextmanager
def private_adb(adb, *, usb_serial=None, enumerate_usb=False):
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        port = probe.getsockname()[1]
    address = f"tcp:127.0.0.1:{port}"
    old_socket = os.environ.get("ADB_SERVER_SOCKET")
    old_port = os.environ.get("ANDROID_ADB_SERVER_PORT")
    os.environ.update(ADB_SERVER_SOCKET=address, ANDROID_ADB_SERVER_PORT=str(port))
    server_env = dict(os.environ, ADB_MDNS_AUTO_CONNECT="0")
    options = ["--one-device", usb_serial] if usb_serial else []
    if usb_serial is None and not enumerate_usb:
        server_env["ADB_USB"] = "0"
    child = None
    try:
        child = subprocess.Popen([str(adb), "-L", f"tcp:{port}", *options, "nodaemon", "server"], env=server_env)
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            if child.poll() is not None:
                raise RuntimeError("Private ADB server exited during startup")
            try:
                with socket.create_connection(("127.0.0.1", port), timeout=.2):
                    pass
                if child.poll() is None:
                    break
            except OSError:
                time.sleep(.1)
        else:
            raise RuntimeError("Private ADB server did not start")
        yield
    finally:
        if child is not None and child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
        for key, value in (("ADB_SERVER_SOCKET", old_socket), ("ANDROID_ADB_SERVER_PORT", old_port)):
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value


if __name__ == "__main__":
    from pathlib import Path
    from endpoint import tool_root
    adb = Path(tool_root()) / "scrcpy-linux-x86_64-v5.1/adb"
    with private_adb(adb, enumerate_usb=True):
        print("Connect your phone, unlock it and accept the USB debugging prompt.")
        input("Press Enter when ready: ")
        rows = subprocess.check_output([adb, "devices", "-l"], text=True, timeout=5)
        for row in rows.splitlines():
            if " usb:" in row:
                print(row)
