# One FruitBridge for every game folder

The aim: the same mod everywhere, with as little as possible that belongs to one
place. Three layers:

| Layer | Folder | Shared by |
|---|---|---|
| Receiver: brings Android's pictures and sound, sends touches and keys, starts and ends Android | `receiver/` | Everything. The parts that differ between Windows and Linux are in `receiver/src/os/` |
| Script: phone app, menu, hints, touch cursor, camera for the front view | `windows/scripts/fruitbridge.luau` | Everything with VISE, on Windows and Linux |
| Plugin for Windows: keys, mouse, controller, window, pictures | `windows/plugin/` | Every game folder on Windows with VISE. It uses no address of a runner. Only the turning phone knows one build of the game, and does nothing with others |
| Mod for PengVIn: the same, through PengVIn's mod SDK | `pengvin/` | PengVIn only |

The plugin and the receiver meet at a small, fixed border: one picture of 576x1024
RGBA, and packets of 16 bytes for touches and keys (`receiver/src/input.rs`).

## What was kept, improved or written again

| Part | Decision | Why |
|---|---|---|
| Receiver main program, session, ADB, control, decoder | Written again | Three threads polled each other, test modes lived in the released program, the phone was waited for with a fixed 2 s sleep, one fixed port could be taken |
| Pictures of the USB phone and of Virtual Android | One path | Both had their own loop. Now one holds only the newest picture and sleeps until there is one |
| Colour order | RGBA everywhere | Pictures were turned to BGRA in one program and back in the other |
| Touch and key input | Written again | Looked for input 500 times a second. Now it sleeps until there is some |
| Shared memory, pipe, job objects, sound output | Improved, moved to `os/windows.rs` | The code outside no longer knows which system it runs on |
| Cameras and microphone | Written again for the receiver | FFmpeg takes the picture from the game's window, so no capture code depends on a port. The emulator reads both from pipes and never opens the PC's microphone |
| gRPC client, H.264 parser, sound speed control | Kept | Small, tested, and measured in game |
| Picture conversion in the plugin | Improved | Same bytes, a third of the time on plain app screens |
| scrcpy's own window and its libraries | Dropped from the Windows package | Never used there |
| PengVIn plugin and Python provider of 0.1 | Dropped in 0.2.0 | The receiver does their work. They are in the history, up to 0.1.7 |

## Your own phone over Wi-Fi, notifications and calls

- `receiver/src/usb.rs` waits for a phone on USB, then for a paired one on Wi-Fi. After that both are the same. `wireless.rs` finds and pairs phones with ADB's own commands (`mdns services`, `pair`, `connect`) and notices one that is gone.
- `receiver/src/notes.rs` reads notifications and calls through ADB, for both Androids. Text to the mod: title and text, or a first byte of 3 (pairing) or 4 (a call rings).
- The mod sends three more kinds of packet: open, accept, decline. The script shows the cards and takes out the phone.

## State

- **PengVIn (Linux):** 0.3.2. What was tried is in `PENGVIN-ACCEPTANCE.md`.
- **Windows:** 0.3.1. It has what the Linux version 0.3.1 has, except PengVIn's own R key. The 3D phone turns
  through VISE's own hooks (`windows/plugin/handset.hpp`), and `windows/plugin/grip.hpp` places the hand. Both are adapted from PengVIn.
- Not tried on Windows yet: a real phone over Wi-Fi, a real controller's L1 combinations, a PC without a Vulkan driver.
- Left out on Windows: first person while the phone is out. In LarpCity the game closed with "GPU device removed" in all 3 sessions with it.
- The plugin for Windows decides which keys are Android's (`takes`, as in `pengvin/src/lib.rs`). Its settings are in
  `FruitBridge.ini`, and its page in VISE's own menu (`windows/plugin/menu.hpp`) changes them.

## A new game folder on Linux

With VISE, the receiver and the script can stay as they are. What `pengvin/src` does has to be written for it:
the pictures for the phone and the large window, keys, mouse and controller, starting the receiver, and the
events that the script listens to (`fruitbridge.*`).
