"""Session-scoped Linux media routes for the private PengVIn preview."""
from endpoint import tool_root, title_peer
from audio_activity import activity_meter, watch_scrcpy
import contextlib
import json
import os
from pathlib import Path
import socket
import struct
import subprocess
import threading
import secrets
import signal
import time


@contextlib.contextmanager
def physical_audio(serial):
    tools = tool_root() / "scrcpy-linux-x86_64-v5.1"
    audio = None
    retry = 0

    worker = None
    stopped = threading.Event()
    def connect():
        nonlocal audio, retry, worker
        if audio is not None and audio.poll() is None or time.monotonic() < retry:
            return
        retry = time.monotonic() + 3
        rows = subprocess.check_output([tools / "adb", "devices", "-l"], text=True, timeout=3)
        if any(row.split()[:2] == [serial, "device"] and " usb:" in row for row in rows.splitlines()):
            if worker is not None:
                worker.join()
            audio = subprocess.Popen([tools / "scrcpy", "-s", serial, "--no-video", "--no-window",
                                      "--no-control", "--audio-dup", "--require-audio"],
                                     env=dict(os.environ, ADB=str(tools / "adb"),
                                              SCRCPY_SERVER_PATH=str(tools / "scrcpy-server")),
                                     stdout=subprocess.DEVNULL)
            worker = threading.Thread(target=watch_scrcpy, args=(audio, stopped, sample))
            worker.start()
    try:
        with activity_meter() as sample:
            try:
                yield connect
            finally:
                stopped.set()
                if worker is not None:
                    worker.join()
    finally:
        if audio and audio.poll() is None:
            audio.terminate()
            audio.wait(timeout=5)


@contextlib.contextmanager
def playback(stub, metadata, pb):
    import grpc
    fmt = pb.AudioFormat(samplingRate=48000, channels=pb.AudioFormat.Stereo,
                         format=pb.AudioFormat.AUD_FMT_S16)
    call = stub.streamAudio(fmt, metadata=metadata)
    player = subprocess.Popen(["pacat", "--playback", "--raw", "--format=s16le", "--channels=2",
                               "--rate=48000", "--latency-msec=60", "--client-name=FruitBridge",
                               "--stream-name=Virtual Android"], stdin=subprocess.PIPE)

    def pump():
        try:
            for packet in call:
                player.stdin.write(packet.audio)
                sample(packet.audio)
        except (grpc.RpcError, BrokenPipeError):
            pass
        finally:
            call.cancel()

    with activity_meter() as sample:
        worker = threading.Thread(target=pump)
        worker.start()
        try:
            yield
        finally:
            call.cancel()
            player.terminate()
            player.wait(timeout=5)
            worker.join()
            with contextlib.suppress(BrokenPipeError):
                player.stdin.close()


@contextlib.contextmanager
def private_audio_devices():
    # QEMU's hidden Qt binary uses Pulse for input and output. Keep its output
    # separate from its microphone. FruitBridge forwards its gRPC output once.
    # PipeWire owns each node for as long as its creating client is connected.
    # Even a forced process-group exit releases both private audio devices.
    with contextlib.ExitStack() as stack:
        sinks = []
        client = subprocess.Popen(["pw-cli"], stdin=subprocess.PIPE,
                                  stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, text=True)
        def close():
            if client.poll() is None:
                client.terminate()
                client.wait(timeout=3)
            client.stdin.close()
        stack.callback(close)
        for direction in ("input", "discard"):
            name = "fruitbridge_" + direction + "_" + secrets.token_hex(6)
            client.stdin.write("create-node adapter { factory.name = support.null-audio-sink "
                               f"node.name = {name} media.class = Audio/Sink "
                               "audio.position = [ FL FR ] object.linger = false }\n")
            client.stdin.flush()
            sinks.append(name)
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline and client.poll() is None:
            rows = subprocess.check_output(["pactl", "list", "short", "sinks"], text=True, timeout=2)
            if all(name in rows for name in sinks):
                yield sinks
                return
            time.sleep(.1)
        raise RuntimeError("Could not allocate private PipeWire audio routes")


def verify_input_route(pid, sink):
    def devices(kind):
        return json.loads(subprocess.check_output(["pactl","-f","json","list",kind], text=True, timeout=2))
    expected = {s["index"] for s in devices("sources") if s["name"] == sink+".monitor"}
    routes = [s["source"] for s in devices("source-outputs")
              if str(s["properties"].get("application.process.id")) == str(pid)]
    if not routes or not all(source in expected for source in routes):
        raise RuntimeError("Emulator capture is not on the owned monitor")


@contextlib.contextmanager
def mic_control(stub, metadata, pb, input_sink, emulator_pid):
    from google.protobuf.empty_pb2 import Empty
    import grpc
    def gate(enabled):
        stub.setMicrophoneState(pb.MicrophoneState(realAudioEnabled=enabled), metadata=metadata, timeout=2)
        if stub.getMicrophoneState(Empty(), metadata=metadata, timeout=2).realAudioEnabled != enabled:
            raise RuntimeError("Guest microphone switch did not acknowledge the change")
    gate(False)
    path = os.environ.get("FRUITBRIDGE_MIC_SOCKET")
    if not path:
        yield
        return
    stopping = threading.Event()

    def report(message):
        with contextlib.suppress(OSError, subprocess.SubprocessError):
            subprocess.run(["notify-send", "-t", "1800", "FruitBridge", message], timeout=2)

    def run(control):
        recorder = sender = None
        enabled = False

        def mute():
            nonlocal sender, recorder, enabled
            try:
                for child in (recorder, sender):
                    if child is not None and child.poll() is None:
                        child.terminate()
                for child in (recorder, sender):
                    if child is not None:
                        child.wait(timeout=5)
            finally:
                recorder = sender = None
                if enabled:
                    try:
                        gate(False)
                    except (grpc.RpcError, RuntimeError):
                        os.kill(os.getpid(), signal.SIGTERM)
                    enabled = False

        source_path = Path(os.environ.get("FRUITBRIDGE_SOURCE_FILE", path + ".source"))
        previous = None
        try:
            while not stopping.is_set():
                source = source_path.read_text() if source_path.is_file() else ""
                if recorder is not None and source != previous:
                    mute()
                    report("Microphone selection changed; muted")
                previous = source
                if recorder is not None and (recorder.poll() is not None or sender.poll() is not None):
                    mute()
                    report("Microphone disconnected")
                try:
                    msg, creds, _, _ = control.recvmsg(16, socket.CMSG_SPACE(12))
                except TimeoutError:
                    continue
                if not creds or creds[0][:2] != (socket.SOL_SOCKET, socket.SCM_CREDENTIALS):
                    continue
                game_pid, uid, _ = struct.unpack("3i", creds[0][2])
                if not title_peer(game_pid, uid):
                    continue
                if msg == b"toggle" and recorder is None:
                    try:
                        device = source or subprocess.check_output(["pactl","get-default-source"], text=True, timeout=2).strip()
                        if not device or device.endswith(".monitor"):
                            raise ValueError("A recording input is required")
                        verify_input_route(emulator_pid, input_sink)
                        recorder = subprocess.Popen(["parec", "--raw", "--rate=48000", "--channels=1",
                                                     "--format=s16le", "--latency-msec=20", "--device="+device,
                                                     "--client-name=FruitBridge"], stdout=subprocess.PIPE)
                        try:
                            sender = subprocess.Popen(["pacat", "--playback", "--raw", "--rate=48000",
                                                       "--channels=1", "--format=s16le", "--latency-msec=30",
                                                       "--device="+input_sink, "--client-name=FruitBridge"],
                                                      stdin=recorder.stdout)
                        finally:
                            recorder.stdout.close()
                        enabled = True
                        gate(True)
                        report("Microphone on")
                    except (OSError, ValueError, RuntimeError, grpc.RpcError, subprocess.SubprocessError):
                        mute()
                        report("Microphone unavailable")
                elif msg in (b"toggle", b"mute"):
                    mute()
                    report("Microphone muted")
        finally:
            mute()

    with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as control:
        control.setsockopt(socket.SOL_SOCKET, socket.SO_PASSCRED, 1)
        control.bind(path)
        control.settimeout(.2)
        worker = threading.Thread(target=run, args=(control,))
        worker.start()
        try:
            yield
        finally:
            stopping.set()
            worker.join()
            Path(path).unlink(missing_ok=True)


@contextlib.contextmanager
def media_controls(dispatch):
    """Accept volume and playback keys from the game while this provider owns the session."""
    path = os.environ.get("FRUITBRIDGE_MEDIA_SOCKET")
    if not path:
        yield
        return
    keys = {b"3": "KEYCODE_VOLUME_DOWN", b"4": "KEYCODE_VOLUME_UP",
            b"5": "KEYCODE_MEDIA_PREVIOUS", b"6": "KEYCODE_MEDIA_PLAY_PAUSE",
            b"7": "KEYCODE_MEDIA_NEXT"}
    with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as control:
        control.setsockopt(socket.SOL_SOCKET, socket.SO_PASSCRED, 1)
        control.bind(path)
        control.settimeout(.25)
        done = threading.Event()

        def listen():
            while not done.is_set():
                try:
                    msg, creds, flags, _ = control.recvmsg(2, socket.CMSG_SPACE(12))
                    for level, kind, value in creds:
                        if level != socket.SOL_SOCKET or kind != socket.SCM_CREDENTIALS:
                            continue
                        pid, uid, _ = struct.unpack("3i", value)
                        if (not flags and msg in keys and title_peer(pid, uid)):
                            dispatch(keys[msg])
                except (OSError, subprocess.SubprocessError):
                    continue

        worker = threading.Thread(target=listen, daemon=True)
        worker.start()
        try:
            yield
        finally:
            done.set()
            worker.join()
            Path(path).unlink(missing_ok=True)
