"""Private USB preview: decode scrcpy's raw H.264 socket directly to tight RGBA."""
import secrets
import signal
import socket
import subprocess as sp
import sys
import time
import threading
import direct_touch
from contextlib import ExitStack
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[2] / "build/pengvin/scrcpy-linux-x86_64-v5.1"


def stop(child):
    if child.poll() is None:
        child.terminate()
        try:
            child.wait(timeout=2)
        except sp.TimeoutExpired:
            child.kill()
            child.wait()


def interrupted(signum, frame):
    raise SystemExit(0)


def capture(serial, touch=False):
    adb = [str(TOOLS / "adb")]
    rows = sp.check_output(adb + ["devices", "-l"], text=True).splitlines()
    if not any(row.split()[:2] == [serial, "device"] and " usb:" in row for row in rows):
        raise SystemExit("Selected USB device is absent or unauthorized")
    adb += ["-s", serial]
    sid = f"{secrets.randbits(31):08x}"
    remote = "/data/local/tmp/fruitbridge-scrcpy-5.1.jar"
    sp.run(adb + ["push", str(TOOLS / "scrcpy-server"), remote], stdout=sys.stderr, check=True)
    with ExitStack() as stack:
        port = int(sp.check_output(adb + ["forward", "tcp:0", "localabstract:scrcpy_" + sid]))
        stack.callback(sp.run, adb + ["forward", "--remove", f"tcp:{port}"], timeout=3, stdout=sp.DEVNULL)
        server = sp.Popen(adb + ["shell", f"CLASSPATH={remote}", "app_process", "/",
            "com.genymobile.scrcpy.Server", "5.1", f"scid={sid}", "tunnel_forward=true",
            "audio=false", f"control={str(touch).lower()}", "raw_stream=true", "send_dummy_byte=true",
            f"send_stream_meta={str(touch).lower()}", f"send_frame_meta={str(touch).lower()}",
            "clipboard_autosync=false", "power_on=false",
            "max_size=1024", "max_fps=30", "video_codec=h264", "cleanup=false"],
            stdin=sp.DEVNULL, stdout=sys.stderr)
        stack.callback(stop, server)
        deadline = time.monotonic() + 10
        while server.poll() is None and time.monotonic() < deadline:
            stream = socket.create_connection(("127.0.0.1", port), timeout=2)
            try:
                if stream.recv(1) == b"\x00":
                    break
            except (ConnectionResetError, TimeoutError):
                pass
            stream.close()
            time.sleep(.08)
        else:
            raise SystemExit("No H.264 stream from selected device")
        stack.callback(stream.close)
        stream.setblocking(True)
        if touch:
            control = stack.enter_context(socket.create_connection(("127.0.0.1", port), timeout=1))
            pointer = direct_touch.Pointer(control)
            stack.callback(pointer.resize, None)
        decoder = sp.Popen(["ffmpeg", "-hide_banner", "-loglevel", "error", "-f", "h264",
            "-threads", "1", "-flags", "low_delay", "-fpsprobesize", "0", "-probesize", "32", "-analyzeduration", "0",
            "-i", "pipe:0", "-an", "-vf",
            "scale=512:'if(gt(iw,ih),max(2,trunc(512*ih/iw/2)*2),1024)',pad=512:1024:0:(oh-ih)/2",
            "-fps_mode", "passthrough", "-pix_fmt", "rgba", "-f", "rawvideo", "pipe:1"], stdin=sp.PIPE if touch else stream)
        stack.callback(stop, decoder)
        if touch:
            stopping = threading.Event()
            reader = threading.Thread(target=pointer.read_events, args=(stopping,))
            reader.start()
            stack.callback(reader.join)
            stack.callback(stopping.set)
            direct_touch.copy_video(stream, decoder, pointer)
            decoder.stdin.close()
        return decoder.wait()


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, interrupted)
    sys.exit(capture(sys.argv[1], "--direct-touch" in sys.argv[2:]))
