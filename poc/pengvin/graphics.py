"""Choose the graphics processor that draws Virtual Android."""
import os
from pathlib import Path


def integrated_graphics(root=Path("/sys/bus/pci/devices")):
    """Run Android on an AMD integrated GPU when the game has its own AMD card.

    A game that fills the card's memory stutters if Android takes part of it.
    Set FRUITBRIDGE_ANDROID_GPU=main to keep Android on the main card.
    """
    if os.environ.get("FRUITBRIDGE_ANDROID_GPU") == "main":
        return {}
    integrated, cards = [], 0
    for device in root.iterdir():
        try:
            if (device / "driver").resolve().name != "amdgpu" or not any((device / "drm").glob("renderD*")):
                continue
            # Integrated graphics only reserve a little system memory.
            if int((device / "mem_info_vram_total").read_text()) < 3 << 30:
                integrated.append(device)
            else:
                cards += 1
        except (OSError, ValueError):
            continue
    if len(integrated) != 1 or not cards:
        return {}
    vendor, model = ((integrated[0] / name).read_text().strip().removeprefix("0x") for name in ("vendor", "device"))
    return {"DRI_PRIME": "pci-" + integrated[0].name.replace(":", "_").replace(".", "_"),
            "MESA_VK_DEVICE_SELECT": f"{vendor}:{model}!",
            "MESA_VK_DEVICE_SELECT_FORCE_DEFAULT_DEVICE": "1"}
