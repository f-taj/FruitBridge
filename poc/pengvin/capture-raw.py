"""Private USB preview: decode scrcpy's raw H.264 socket directly to tight RGBA."""
from endpoint import tool_root
from private_adb import usb_devices
import secrets
import signal
import socket
import subprocess as sp
import sys
import time
import threading
import direct_touch
from touch import WIDTH, HEIGHT
from contextlib import ExitStack
from pathlib import Path

TOOLS = tool_root() / "scrcpy-linux-x86_64-v5.1"


# The mod always takes a picture of one upright size. A landscape one is stored on its side,
# and the first pixel's alpha says so: 254 for landscape, 255 for upright.
FILTER = (f"scale='if(gt(iw,ih),{HEIGHT},{WIDTH})':'if(gt(iw,ih),{WIDTH},{HEIGHT})',format=rgba,"
          "drawbox=x=0:y=ih-1:w=1:h=1:color=0x000000FE:t=fill:replace=1:enable='gt(w,h)',"
          "transpose=clock:passthrough=portrait")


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
    rows = usb_devices(adb[0])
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
            FILTER,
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
