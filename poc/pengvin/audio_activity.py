"""Publish only the time of recent Android playback, never audio samples."""
import contextlib
import json
import mmap
import os
import select
import struct
import subprocess
import threading
import time


@contextlib.contextmanager
def activity_meter():
    path = os.environ.get("FRUITBRIDGE_AUDIO_CLOCK")
    if not path:
        yield lambda pcm: None
        return
    with open(path, "r+b") as handle, mmap.mmap(handle.fileno(), 8) as clock:
        last = 0
        def sample(pcm):
            nonlocal last
            now = time.monotonic_ns()
            if now-last < 150_000_000:
                return
            values = memoryview(pcm)[:len(pcm)//2*2].cast("h")
            if any(abs(v) >= 64 for v in values[::4]):
                struct.pack_into("=Q", clock, 0, now)
                last = now
        try:
            yield sample
        finally:
            struct.pack_into("=Q", clock, 0, 0)


def watch_scrcpy(audio, stop, sample):
    def devices(kind):
        return json.loads(subprocess.check_output(["pactl", "-f", "json", "list", kind], timeout=2))
    while not stop.is_set() and audio.poll() is None:
        try:
            stream = next(s for s in devices("sink-inputs") if
                          str(s["properties"].get("application.process.id")) == str(audio.pid))
            sink = next(s for s in devices("sinks") if s["index"] == stream["sink"])
            # Name both the sink monitor and the individual owned playback stream.
            with subprocess.Popen(["parec", "--device="+sink["name"]+".monitor",
                                   "--monitor-stream="+str(stream["index"]), "--raw", "--rate=8000",
                                   "--channels=1", "--format=s16le", "--latency-msec=60"],
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL) as monitor:
                try:
                    while not stop.is_set() and audio.poll() is None:
                        if select.select([monitor.stdout], [], [], .25)[0]:
                            pcm = os.read(monitor.stdout.fileno(), 4096)
                            if not pcm:
                                break
                            sample(pcm)
                finally:
                    monitor.terminate()
        except (StopIteration, KeyError, ValueError, OSError, subprocess.SubprocessError):
            pass
        stop.wait(1)
