"""Session-scoped Linux media routes for the private PengVIn preview."""
from endpoint import tool_root, title_peer
from private_adb import usb_devices
from audio_activity import activity_meter, watch_scrcpy
import array
import collections
import contextlib
import json
import math
import os
from pathlib import Path
import socket
import struct
import sys
import subprocess
import threading
import secrets
import signal
import time


def usb_connected(adb, serial):
    return any(row.split()[:2] == [serial, "device"] and " usb:" in row for row in usb_devices(adb))


def media_ready(ready):
    path = os.environ.get("FRUITBRIDGE_MEDIA_SOCKET")
    if path:
        marker = Path(path).with_name("media-ready")
        if ready:
            marker.touch(mode=0o600, exist_ok=True)
        else:
            marker.unlink(missing_ok=True)


@contextlib.contextmanager
def physical_audio(serial):
    """Keep authorized USB audio independent of the video connection."""
    tools = tool_root() / "scrcpy-linux-x86_64-v5.1"
    activated = threading.Event()
    stopped = threading.Event()

    def run(sample):
        audio = meter = None
        meter_stop = None
        retry_at = 0

        def close_audio():
            nonlocal audio, meter, meter_stop
            if meter_stop is not None:
                meter_stop.set()
            if audio is not None and audio.poll() is None:
                audio.terminate()
                try:
                    audio.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    audio.kill()
                    audio.wait()
            if meter is not None:
                meter.join()
            audio = meter = meter_stop = None

        try:
            while not stopped.is_set():
                if not activated.wait(.25):
                    continue
                try:
                    connected = usb_connected(tools / "adb", serial)
                except (OSError, subprocess.SubprocessError):
                    connected = False
                media_ready(connected)
                if not connected or audio is not None and audio.poll() is not None:
                    if audio is not None:
                        print("Physical Android audio stopped", file=sys.stderr, flush=True)
                    close_audio()
                if connected and audio is None and time.monotonic() >= retry_at:
                    retry_at = time.monotonic() + 5
                    try:
                        # Whole-output forwarding produces a PC playback stream and
                        # avoids the per-application opt-outs of playback duplication.
                        audio = subprocess.Popen([
                            tools / "scrcpy", "-s", serial, "--no-video", "--no-window",
                            "--no-control", "--audio-source=output", "--audio-codec=raw",
                            "--require-audio",
                        ], env=dict(os.environ, ADB=str(tools / "adb"),
                                    SCRCPY_SERVER_PATH=str(tools / "scrcpy-server"),
                                    SDL_AUDIO_DRIVER="pulseaudio"),
                            stdout=subprocess.DEVNULL)
                        meter_stop = threading.Event()
                        meter = threading.Thread(target=watch_scrcpy, args=(audio, meter_stop, sample))
                        meter.start()
                        print("Physical Android audio client started", file=sys.stderr, flush=True)
                    except (OSError, subprocess.SubprocessError):
                        print("Physical Android audio client unavailable", file=sys.stderr, flush=True)
                        close_audio()
                stopped.wait(2)
        finally:
            media_ready(False)
            close_audio()

    with activity_meter() as sample:
        worker = threading.Thread(target=run, args=(sample,))
        worker.start()
        try:
            yield activated.set
        finally:
            stopped.set()
            activated.set()
            worker.join()


# Bytes of stereo 48 kHz sound that may wait for the PC: 150 ms.
LATE = 48000 * 4 * 150 // 1000


@contextlib.contextmanager
def playback(stub, metadata, pb):
    import grpc
    fmt = pb.AudioFormat(samplingRate=48000, channels=pb.AudioFormat.Stereo,
                         format=pb.AudioFormat.AUD_FMT_S16)
    ended = threading.Event()
    lock = threading.Lock()
    current = []

    def feed(player, waiting, arrived):
        """Hand sound to the PC. This may stall while the reader below may not."""
        with contextlib.suppress(OSError):
            while True:
                arrived.wait()
                try:
                    sound = waiting.popleft()
                except IndexError:
                    arrived.clear()
                    if not waiting:
                        continue
                    sound = waiting.popleft()
                if sound is None:
                    return
                player.stdin.write(sound)
                sample(sound)

    def pump():
        """Play until the provider ends. Either side may stop at any time: open both again."""
        told = False
        while not ended.is_set():
            call = player = feeder = None
            waiting, arrived = collections.deque(), threading.Event()
            try:
                with lock:
                    if ended.is_set():
                        return
                    call = stub.streamAudio(fmt, metadata=metadata)
                    current[:] = [call.cancel]
                    player = subprocess.Popen(["pacat", "--playback", "--raw", "--format=s16le", "--channels=2",
                                               "--rate=48000", "--latency-msec=60", "--client-name=FruitBridge",
                                               "--stream-name=Virtual Android"],
                                              # A normal pipe alone holds a third of a second.
                                              stdin=subprocess.PIPE, bufsize=0, pipesize=8192)
                    current.append(player.terminate)
                feeder = threading.Thread(target=feed, args=(player, waiting, arrived))
                feeder.start()
                for packet in call:
                    if not feeder.is_alive():
                        raise BrokenPipeError
                    # After a stall, skip to the present: sound that is late once
                    # would stay late for the rest of the session.
                    if sum(map(len, tuple(waiting))) > LATE:
                        waiting.clear()
                    waiting.append(packet.audio)
                    arrived.set()
            except (grpc.RpcError, OSError) as error:
                if not ended.is_set() and not told:
                    told = True
                    print("Android sound interrupted: " + type(error).__name__, file=sys.stderr, flush=True)
            finally:
                with lock:
                    current.clear()
                if call is not None:
                    call.cancel()
                if player is not None:
                    player.terminate()
                    player.wait(timeout=5)
                    if feeder is not None:
                        waiting.append(None)
                        arrived.set()
                        feeder.join()
                    with contextlib.suppress(OSError):
                        player.stdin.close()
            ended.wait(1)

    with activity_meter() as sample:
        worker = threading.Thread(target=pump)
        worker.start()
        try:
            yield
        finally:
            ended.set()
            with lock:
                for stop in current:
                    stop()
            worker.join()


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


def pulse_snapshot():
    return json.loads(subprocess.check_output(["pactl", "-f", "json", "list"],
                                              text=True, timeout=2))


def process_route(devices, pid, kind, field, device_kind, name):
    expected = {device["index"] for device in devices[device_kind] if device["name"] == name}
    routes = [stream[field] for stream in devices[kind]
              if str(stream["properties"].get("application.process.id")) == str(pid)]
    return bool(routes) and all(route in expected for route in routes)


def verify_input_route(pid, sink, devices=None):
    devices = pulse_snapshot() if devices is None else devices
    if not process_route(devices, pid, "source_outputs", "source", "sources", sink + ".monitor"):
        raise RuntimeError("Emulator capture is not on the owned monitor")


def verify_microphone_pipe(recorder, sender, source, sink, devices=None):
    if recorder.poll() is not None or sender.poll() is not None:
        raise RuntimeError("Microphone audio process exited")
    devices = pulse_snapshot() if devices is None else devices
    return (process_route(devices, recorder.pid, "source_outputs", "source", "sources", source)
            and process_route(devices, sender.pid, "sink_inputs", "sink", "sinks", sink))


class MicrophoneLevel:
    """Tell the game overlay that the microphone is on and how loud it arrives.

    This listens to the private route that Android records from, not to the PC
    microphone, and keeps only one level from 0 to 9. The file exists only while
    the microphone is on.
    """
    def __init__(self, control_path):
        self._path = Path(control_path).with_name("mic-level")
        self._meter = self._worker = None
        self._path.unlink(missing_ok=True)

    def start(self, sink):
        self._meter = subprocess.Popen(["parec", "--raw", "--rate=8000", "--channels=1", "--format=s16le",
                                        "--latency-msec=50", "--device=" + sink + ".monitor",
                                        "--client-name=FruitBridge"], stdout=subprocess.PIPE)
        self._worker = threading.Thread(target=self._run, args=(self._meter.stdout,))
        self._worker.start()

    def _run(self, stream):
        with self._path.open("wb", buffering=0) as state:
            while len(block := stream.read(1600)) == 1600:
                samples = array.array("h", block)
                power = sum(v * v for v in samples) / len(samples) / 32768**2
                level = round((10 * math.log10(power + 1e-12) + 60) / 5)
                os.pwrite(state.fileno(), b"%d" % min(9, max(0, level)), 0)

    def stop(self):
        if self._meter is not None:
            self._meter.terminate()
            self._meter.wait(timeout=5)
            self._worker.join()
            self._meter.stdout.close()
            self._meter = self._worker = None
        self._path.unlink(missing_ok=True)


@contextlib.contextmanager
def mic_control(stub, metadata, pb, input_sink, emulator_pid, background=lambda keep: None, recording_rate=lambda: None, repair=lambda on: None):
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
    level = MicrophoneLevel(path)

    def report(message):
        print("Virtual microphone: " + message, file=sys.stderr, flush=True)
        with contextlib.suppress(OSError, subprocess.SubprocessError):
            subprocess.run(["notify-send", "-t", "1800", "FruitBridge", message], timeout=2)

    def run(control):
        recorder = sender = None
        enabled = False
        kept = False

        def mute():
            nonlocal sender, recorder, enabled, kept
            try:
                if enabled:
                    try:
                        gate(False)
                    except (grpc.RpcError, RuntimeError):
                        os.kill(os.getpid(), signal.SIGTERM)
                    enabled = False
                for child in (recorder, sender):
                    if child is not None and child.poll() is None:
                        child.terminate()
                for child in (recorder, sender):
                    if child is not None:
                        try:
                            child.wait(timeout=5)
                        except subprocess.TimeoutExpired:
                            child.kill()
                            child.wait()
            finally:
                recorder = sender = None
                enabled = False
                restore, kept = kept, False
                # Each step runs even if an earlier one fails.
                try:
                    level.stop()
                finally:
                    try:
                        repair(False)
                    finally:
                        if restore:
                            background(False)

        source_path = Path(os.environ.get("FRUITBRIDGE_SOURCE_FILE", path + ".source"))
        previous = None
        selected_device = None
        next_check = next_rate = 0
        limited = False
        try:
            while not stopping.is_set():
                try:
                    source = source_path.read_text() if source_path.is_file() else ""
                    if recorder is not None and source != previous:
                        mute()
                        report("Microphone selection changed; muted")
                    previous = source
                    if recorder is not None and (recorder.poll() is not None or sender.poll() is not None):
                        mute()
                        report("Microphone disconnected")
                    if enabled and time.monotonic() >= next_check:
                        next_check = time.monotonic() + 2
                        try:
                            devices = pulse_snapshot()
                            verify_input_route(emulator_pid, input_sink, devices)
                            if not verify_microphone_pipe(recorder, sender, selected_device, input_sink, devices):
                                raise RuntimeError("Microphone routing changed")
                        except (OSError, RuntimeError, subprocess.SubprocessError, ValueError, KeyError) as exc:
                            print("Virtual microphone route lost: " + type(exc).__name__, file=sys.stderr, flush=True)
                            mute()
                            report("Microphone disconnected; select an input again")
                    if enabled and time.monotonic() >= next_rate:
                        next_rate = time.monotonic() + 6
                        rate = recording_rate()
                        if rate is not None and (rate < 32000) != limited:
                            limited = not limited
                            if limited:
                                print(f"Android input opened at {rate} Hz by the first recording app", file=sys.stderr, flush=True)
                                report(f"An Android app opened the microphone at {rate // 1000} kHz, which limits every call. End that call first.")
                    try:
                        msg, creds, _, _ = control.recvmsg(16, socket.CMSG_SPACE(12))
                    except TimeoutError:
                        continue
                    if not creds or creds[0][:2] != (socket.SOL_SOCKET, socket.SCM_CREDENTIALS):
                        continue
                    game_pid, uid, _ = struct.unpack("3i", creds[0][2])
                    if not title_peer(game_pid, uid):
                        continue
                    if msg in (b"toggle", b"toggle-keep") and recorder is None:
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
                            # Both host streams must actually be connected to the chosen
                            # endpoints before enabling the guest's microphone.
                            deadline = time.monotonic() + 2
                            while not verify_microphone_pipe(recorder, sender, device, input_sink):
                                if time.monotonic() >= deadline:
                                    raise RuntimeError("Selected microphone route did not become ready")
                                time.sleep(.1)
                            verify_input_route(emulator_pid, input_sink)
                            selected_device = device
                            enabled = True
                            gate(True)
                            level.start(input_sink)
                            repair(True)
                            if msg == b"toggle-keep":
                                kept = True
                                background(True)
                            next_check = next_rate = time.monotonic() + 2
                            limited = False
                            print("Virtual microphone enabled on verified route", file=sys.stderr, flush=True)
                            report("Microphone on")
                        except (OSError, ValueError, RuntimeError, KeyError, grpc.RpcError, subprocess.SubprocessError) as exc:
                            print("Virtual microphone unavailable: " + type(exc).__name__, file=sys.stderr, flush=True)
                            mute()
                            report("Microphone unavailable; check recording input and permissions")
                    elif msg in (b"toggle", b"toggle-keep", b"mute"):
                        mute()
                        report("Microphone muted")
                except Exception as exc:
                    # Keep the microphone key working, and never stay open after a surprise.
                    print("Virtual microphone error: " + type(exc).__name__, file=sys.stderr, flush=True)
                    try:
                        mute()
                    except Exception as again:
                        print("Virtual microphone cleanup error: " + type(again).__name__, file=sys.stderr, flush=True)
                    stopping.wait(.2)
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
def media_controls(dispatch, *, announce_ready=True):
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
        if announce_ready:
            media_ready(True)
        try:
            yield
        finally:
            media_ready(False)
            done.set()
            worker.join()
            Path(path).unlink(missing_ok=True)
