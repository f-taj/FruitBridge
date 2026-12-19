"""Forward scrcpy 5.1 video packets and route touch using the encoder's current size."""
import os
import select
import struct
import sys
import threading

from touch import map_point

EVENT = struct.Struct("!3H")
KEY = struct.Struct("!BBIII")
TOUCH = struct.Struct("!BBqiiHHHII")


class Pointer:
    def __init__(self, control):
        self.control = control
        self.size = None
        self.last = None
        self.lock = threading.Lock()

    def send(self, action, point):
        self.control.sendall(TOUCH.pack(2, action, -2, *point, *self.size,
                                        0 if action == 1 else 65535, 0, 0))

    def release(self):
        if self.last is not None:
            self.send(1, self.last)
            self.last = None

    def resize(self, size):
        with self.lock:
            self.release()
            self.size = size

    def event(self, action, x, y):
        with self.lock:
            if not self.size:
                return
            if action in (4, 5):
                code = 25 if action == 4 else 24
                self.control.sendall(KEY.pack(0, 0, code, 0, 0) + KEY.pack(0, 1, code, 0, 0))
                return
            w, h = self.size
            point = ((min(w-1, x*w//512), min(h-1, y*h//1024)) if h >= w
                     else map_point(x, y, w, h))
            if action in (1, 3) or point is None:
                if self.last and point and action == 1:
                    self.last = point
                self.release()
            elif action == 0 and self.last is None or action == 2 and self.last is not None:
                self.send(action, point)
                self.last = point

    def read_events(self, stopping):
        try:
            pending = bytearray()
            fd = sys.stdin.fileno()
            while not stopping.is_set():
                if not select.select([fd], [], [], 0.1)[0]:
                    continue
                data = os.read(fd, EVENT.size-len(pending))
                if not data:
                    break
                pending.extend(data)
                if len(pending) == EVENT.size:
                    self.event(*EVENT.unpack(pending))
                    pending.clear()
        except OSError:
            pass
        finally:
            with self.lock:
                try:
                    self.release()
                except OSError:
                    self.last = None


def copy_video(stream, decoder, pointer):
    with stream.makefile("rb") as source:
        if source.read(4) != b"h264":
            raise ValueError("Unexpected video codec")
        while len(header := source.read(12)) == 12:
            flags, size = struct.unpack("!QI", header)
            if flags >> 63:
                width = flags & 0xffffffff
                if not (0 < width <= 1024 and 0 < size <= 1024):
                    raise ValueError("Invalid session dimensions")
                pointer.resize((width, size))
            else:
                if not 0 < size <= 16*1024*1024:
                    raise ValueError("Invalid video packet size")
                packet = source.read(size)
                if len(packet) != size:
                    return
                decoder.stdin.write(packet)
                decoder.stdin.flush()
