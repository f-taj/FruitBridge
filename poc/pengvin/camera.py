"""Feed in-game pictures to the Android Emulator's front and rear cameras.

The emulator opens a camera's video source whenever an Android app starts that
camera. Each source is a private named pipe carrying a live encoded stream, so
no kernel module, webcam device or root access is involved. Frames stay in
memory and are never recorded.
"""
import contextlib
import errno
import functools
import os
import socket
import struct
from pathlib import Path
import subprocess
import tempfile
import threading
import time

# The emulator's decoder holds back a fixed number of frames. Repeating pictures
# at this rate cut the measured delay from about 800 ms (at 30) to 235 ms.
WIDTH, HEIGHT, FPS = 640, 480, 90
FRAME = WIDTH * HEIGHT * 4
PREROLL = FPS // 2  # Frames sent immediately when a stream opens.
LEAD = .1  # Seconds the stream stays ahead of the emulator's playback clock.
FACINGS = ("back", "front")
# Shown while an app uses the camera and the game is not supplying a picture.
IDLE = bytes((24, 26, 23, 255)) * (WIDTH * HEIGHT)
CODECS = {
    "libx264": ["-preset", "ultrafast", "-tune", "zerolatency", "-g", "45", "-crf", "20"],
    # Fedora-style builds without x264. The emulator reads H.264 but not VP8.
    "libopenh264": ["-g", "45", "-b:v", "4M"],
}


@functools.cache
def codec():
    listed = subprocess.check_output(["ffmpeg", "-hide_banner", "-encoders"], text=True,
                                     stderr=subprocess.DEVNULL, timeout=5).split()
    return next((name for name in CODECS if name in listed), None)


class Camera:
    """One lens. A stream exists only while the emulator reads its pipe."""

    def __init__(self, path, changed):
        self.path, self.changed = path, changed
        self.active = False
        self._latest = None
        self._stop = threading.Event()
        os.mkfifo(path, 0o600)
        self._worker = threading.Thread(target=self._run)

    def start(self):
        self._worker.start()

    def close(self):
        self._stop.set()
        self._worker.join()

    def submit(self, rgba):
        if len(rgba) != FRAME:
            raise ValueError("Unexpected camera frame size")
        self._latest = (time.monotonic(), rgba)

    def _set_active(self, active):
        if self.active != active:
            self.active = active
            if not active:
                self._latest = None
            self.changed()

    def _run(self):
        while not self._stop.is_set():
            try:
                # Fails with ENXIO until the emulator opens the other end.
                pipe = os.open(self.path, os.O_WRONLY | os.O_NONBLOCK)
            except OSError as error:
                if error.errno != errno.ENXIO:
                    raise
                self._stop.wait(.01)
                continue
            os.set_blocking(pipe, True)
            try:
                self._stream(pipe)
            finally:
                os.close(pipe)
                self._set_active(False)

    def _stream(self, pipe):
        name = codec()
        encoder = subprocess.Popen(
            ["ffmpeg", "-loglevel", "quiet", "-f", "rawvideo", "-pix_fmt", "rgba",
             "-s", f"{WIDTH}x{HEIGHT}", "-r", str(FPS), "-i", "-", "-an",
             "-c:v", name, *CODECS[name], "-pix_fmt", "yuv420p", "-flush_packets", "1",
             "-cluster_time_limit", "1", "-f", "matroska", "-"],
            stdin=subprocess.PIPE, stdout=pipe)
        self._set_active(True)
        # The emulator inspects the start of a stream before playing it by its
        # timestamps. Hand it that part at once: at live pace the inspection
        # itself would become a permanent delay.
        started, sent = time.monotonic(), 0
        try:
            while not self._stop.is_set() and encoder.poll() is None:
                latest = self._latest
                fresh = latest is not None and time.monotonic() - latest[0] < 1
                encoder.stdin.write(latest[1] if fresh else IDLE)
                sent += 1
                if sent >= PREROLL:
                    self._stop.wait(max(0, started + sent / FPS - LEAD - time.monotonic()))
        except BrokenPipeError:
            pass
        finally:
            encoder.kill()
            with contextlib.suppress(BrokenPipeError):
                encoder.stdin.close()
            encoder.wait()


@contextlib.contextmanager
def cameras(changed=lambda: None):
    """Yield both lenses, or None when FFmpeg offers no usable encoder."""
    try:
        available = codec()
    except (OSError, subprocess.SubprocessError):
        available = None
    if not available:
        yield None
        return
    with tempfile.TemporaryDirectory(prefix="fruitbridge-camera-", dir=os.environ["XDG_RUNTIME_DIR"]) as folder:
        lenses = {}
        try:
            for facing in FACINGS:
                lens = Camera(Path(folder) / (facing + ".mkv"), changed)
                lens.start()
                lenses[facing] = lens
            yield lenses
        finally:
            for lens in lenses.values():
                lens.close()


def emulator_arguments(lenses):
    if not lenses:
        return []
    return [part for facing, lens in lenses.items()
            for part in ("-camera-" + facing, "videofile:" + str(lens.path))]


@contextlib.contextmanager
def game_link(lenses, notify):
    """Tell the game which lens is open and accept its pictures in return."""
    from endpoint import title_peer
    path = os.environ.get("FRUITBRIDGE_CAMERA_SOCKET")
    if not lenses or not path:
        yield
        return
    stopping = threading.Event()

    def lens_state():
        # The front lens wins during the moment an app switches between both.
        return bytes([2 if lenses["front"].active else 1 if lenses["back"].active else 0])

    def serve(client):
        client.settimeout(.05)
        client.sendall(lens_state())
        data, used = bytearray(FRAME), 0
        while not stopping.is_set():
            if notify.is_set():
                notify.clear()
                client.sendall(lens_state())
            try:
                count = client.recv_into(memoryview(data)[used:])
            except TimeoutError:
                continue
            if not count:
                return
            used += count
            if used == FRAME:
                frame, used = bytes(data), 0
                for lens in lenses.values():
                    if lens.active:
                        lens.submit(frame)

    def run(listener):
        while not stopping.is_set():
            try:
                client, _ = listener.accept()
            except TimeoutError:
                continue
            with client, contextlib.suppress(OSError):
                pid, uid, _ = struct.unpack("3i", client.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))
                if title_peer(pid, uid):
                    serve(client)

    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind(path)
        listener.listen(1)
        listener.settimeout(.2)
        worker = threading.Thread(target=run, args=(listener,))
        worker.start()
        try:
            yield
        finally:
            stopping.set()
            worker.join()
            Path(path).unlink(missing_ok=True)
