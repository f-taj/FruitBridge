"""Create a private standalone listener or adopt one from the dual-mode launcher."""
from contextlib import contextmanager
import os
from pathlib import Path
import socket
import tempfile


@contextmanager
def endpoint():
    inherited = os.environ.get("FRUITBRIDGE_LISTEN_FD")
    if inherited is not None:
        with socket.socket(fileno=int(inherited)) as listener:
            yield listener
        return
    with tempfile.TemporaryDirectory(prefix="fruitbridge-", dir=os.environ["XDG_RUNTIME_DIR"]) as directory:
        with socket.socket(socket.AF_UNIX) as listener:
            path = str(Path(directory) / "video.sock")
            listener.bind(path)
            listener.listen(1)
            print(path, flush=True)
            yield listener


def tool_root():
    override = os.environ.get("FRUITBRIDGE_TOOL_ROOT")
    return Path(override) if override else Path(__file__).resolve().parents[2] / "build/pengvin"


def title_peer(pid, uid):
    """Check the local game peer and, for attached mode, its exact session."""
    title = os.environ.get("FRUITBRIDGE_TITLE_PID")
    if uid != os.getuid() or (title is not None and str(pid) != title):
        return False
    try:
        return Path(f"/proc/{pid}/exe").resolve(strict=True).name == "pengvin"
    except OSError:
        return False
