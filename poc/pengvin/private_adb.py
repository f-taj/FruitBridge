"""Own private ADB sessions and reuse compatible USB servers when necessary."""
import contextlib
import os
import socket
import subprocess
import time
import re
import sys


def adb_query(port, request):
    """Read an existing ADB server without starting, stopping or replacing it."""
    with socket.create_connection(("127.0.0.1", port), timeout=.7) as connection:
        connection.settimeout(1)
        payload = request.encode("ascii")
        connection.sendall(f"{len(payload):04x}".encode("ascii") + payload)

        def read_exact(size):
            result = bytearray()
            while len(result) < size:
                chunk = connection.recv(size - len(result))
                if not chunk:
                    raise OSError("ADB server closed its response")
                result.extend(chunk)
            return bytes(result)

        if read_exact(4) != b"OKAY":
            raise OSError("ADB server rejected its request")
        size = int(read_exact(4), 16)
        return read_exact(size).decode("utf-8", errors="replace")


def adb_protocol(adb):
    version = subprocess.check_output([str(adb), "version"], text=True, timeout=3)
    match = re.search(r"Android Debug Bridge version 1\.0\.(\d+)", version)
    if not match:
        raise RuntimeError("Unable to identify the ADB client protocol")
    return f"{int(match[1]):04x}"


def existing_usb_server(adb, serial=None):
    """Only borrow a local server whose protocol matches the client."""
    protocol = adb_protocol(adb)
    configured = os.environ.get("ADB_SERVER_SOCKET", "")
    match = re.fullmatch(r"tcp:(?:127\.0\.0\.1|localhost):(\d+)", configured)
    preferred = match[1] if match else os.environ.get("ANDROID_ADB_SERVER_PORT", "5037")
    ports = [int(preferred)] if preferred.isdecimal() and 0 < int(preferred) < 65536 else []
    if 5037 not in ports:
        ports.append(5037)
    for port in ports:
        try:
            version = adb_query(port, "host:version")
            if version != protocol:
                continue
            rows = adb_query(port, "host:devices-l").splitlines()
            if serial is None or any(row.split()[:1] == [serial] and " usb:" in row for row in rows):
                return port
            # A compatible default server can claim a USB device as soon as
            # it is plugged in. Reuse it instead of competing for the device.
            if port == 5037:
                return port
        except (OSError, ValueError):
            continue
    return None


def usb_devices(adb):
    """Query only a live compatible server. A missing daemon never gets spawned here."""
    configured = os.environ.get("ADB_SERVER_SOCKET", "")
    match = re.fullmatch(r"tcp:(?:127\.0\.0\.1|localhost):(\d+)", configured)
    if not match:
        return []
    try:
        port = int(match[1])
        protocol = os.environ.get("FRUITBRIDGE_ADB_PROTOCOL") or adb_protocol(adb)
        if adb_query(port, "host:version") != protocol:
            return []
        return adb_query(port, "host:devices-l").splitlines()
    except (OSError, ValueError, subprocess.SubprocessError):
        return []


@contextlib.contextmanager
def private_adb(adb, *, usb_serial=None, enumerate_usb=False):
    is_usb = usb_serial is not None or enumerate_usb
    borrowed_port = existing_usb_server(adb, usb_serial) if is_usb else None
    if borrowed_port is not None:
        port = borrowed_port
    else:
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", 0))
            port = probe.getsockname()[1]
    address = f"tcp:127.0.0.1:{port}"
    settings = {
        "ADB_SERVER_SOCKET": address,
        "ANDROID_ADB_SERVER_PORT": str(port),
        "FRUITBRIDGE_ADB_PROTOCOL": adb_protocol(adb),
    }
    previous = {key: os.environ.get(key) for key in settings}
    os.environ.update(settings)
    server_env = dict(os.environ, ADB_MDNS_AUTO_CONNECT="0")
    options = ["--one-device", usb_serial] if usb_serial else []
    if not is_usb:
        server_env["ADB_USB"] = "0"
    child = None
    try:
        if borrowed_port is not None:
            print("Physical Android using an existing compatible local ADB server",
                  file=sys.stderr, flush=True)
        else:
            child = subprocess.Popen([str(adb), "-L", f"tcp:{port}", *options, "nodaemon", "server"], env=server_env)
            deadline = time.monotonic() + 5
            while time.monotonic() < deadline:
                if child.poll() is not None:
                    raise RuntimeError("Private ADB server exited during startup")
                try:
                    if adb_query(port, "host:version") == settings["FRUITBRIDGE_ADB_PROTOCOL"] and child.poll() is None:
                        break
                except (OSError, ValueError):
                    time.sleep(.1)
            else:
                raise RuntimeError("Private ADB server did not start")
        yield
    finally:
        # Only the daemon created by FruitBridge belongs to this session.
        if child is not None and child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
        for key, value in previous.items():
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
        for row in usb_devices(adb):
            if " usb:" in row:
                print(row)
