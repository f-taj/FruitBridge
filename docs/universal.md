# One FruitBridge for every game folder

The aim: the same mod everywhere, with as little as possible that belongs to one
place. Three layers:

| Layer | Folder | Shared by |
|---|---|---|
| Receiver: brings Android's pictures and sound, sends touches and keys, starts and ends Android | `receiver/` | Everything. The parts that differ between Windows and Linux are in `receiver/src/os/` |
| VISE plugin and script: phone app, menu, touch cursor, large window | `windows/` | Every game folder on Windows with VISE. It uses no address of a game or of its runner |
| Native plugin for PengVIn | `poc/pengvin/` | PengVIn only, until it can use the layers above |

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
| gRPC client, H.264 parser, sound speed control | Kept | Small, tested, and measured in game |
| Picture conversion in the plugin | Improved | Same bytes, a third of the time on plain app screens |
| scrcpy's own window and its libraries | Dropped from the Windows package | Never used there |
| PengVIn plugin and Python provider | Kept for now | Microphone, calls, cameras, rotation and controllers live there. They move only after tests on Linux |

## State

- Windows: see the tests in `receiver`, `windows/tests` and `windows/install.ps1`.
- Linux: `receiver/src/os/linux.rs` speaks the protocol of the current PengVIn
  plugin. Its unit tests pass on Linux, but it **has never run with Android or
  the game**. It has pictures, touch, keyboard, volume and
  sound, and none of the features in the last row above.
- Only one game folder has been tested in game. Others with VISE should work with
  the same files; that is not a claim of support.
