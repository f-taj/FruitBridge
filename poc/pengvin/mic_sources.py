"""Snapshot PipeWire source IDs for an in-game picker, without opening capture."""
import json
import subprocess


def sources():
    result = [("", "System default")]
    try:
        devices = json.loads(subprocess.check_output(["pactl", "-f", "json", "list", "sources"], timeout=3))
        result.extend((s["name"], s["description"]) for s in devices if not s["name"].endswith(".monitor"))
    except (OSError, subprocess.SubprocessError, ValueError, KeyError):
        pass
    return result[:64]
