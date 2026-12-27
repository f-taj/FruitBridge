# FruitBridge

Real Android on the 3D iFruit phone: your own phone over USB or Wi-Fi, or a Virtual Android with Google Play that runs on your PC. By ftaj. Thanks to [Pocket-iOS](https://github.com/FaZeBuns) by FaZeBuns for the idea and for the phone that turns sideways, and to [vice-real-phone](https://github.com/bwcon/vice-real-phone) by bwcon for the idea of keys for notifications and calls.

[Full guide](https://github.com/f-taj/FruitBridge/blob/main/INSTALL.md) · [Guía en español](https://github.com/f-taj/FruitBridge/blob/main/INSTALL.es.md) · [What it does](https://github.com/f-taj/FruitBridge)

## Set it up once

Close PengVIn, open a terminal and run one of these.

**Virtual Android** (and your own phone). It asks you to accept Google's terms and downloads 2.3 GB from Google. You need virtualization (KVM) and about 16 GB of free space:

```bash
"${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge/setup-android.sh"
```

**Only your own phone.** Then turn on USB debugging on the phone, connect it, and accept the question on its screen. Without a cable: [pair it over Wi-Fi](https://github.com/f-taj/FruitBridge/blob/main/INSTALL.md#without-a-cable) (Android 11 or newer, same network).

```bash
"${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge/setup-usb.sh"
```

Your system also needs `ffmpeg` (with `libx264` or `libopenh264`, for the cameras), `parec`, `pacat`, `pactl`, and `wl-clipboard` or `xclip`.

Then turn on **FruitBridge** and **VISE**, start PengVIn, take out the phone and open **FruitBridge**.

## Updating from 0.1

**FruitBridge Supervisor is not needed any more.** You can remove it. `setup-android.sh` uses the Android tools that you have, and asks whether to copy your Android with its apps and accounts. The old one stays as it is.

## Cameras in video calls

- The **front** camera shows your character only while the phone is open. When you put it away, people see a plain picture.
- The **back** camera shares the title's screen, menus included, and goes on when you put the phone away.

The microphone and the sound of the call go on in both cases.

## Keys

| Key | What it does |
|---|---|
| **Tab** or **D-pad up** | FruitBridge's menu, with all the keys |
| **8** | Touch cursor. Left button: touch, right: back, wheel: home |
| **F12** | Virtual Android in a large window with your keyboard, mouse and controller. Again, or both sticks for 4 seconds, to leave |
| **F5** | Microphone on or off. Always off at the start. Choose which one in FruitBridge's menu |
| **Page Up** | Open the notification that the card shows, or answer the call |
| **Page Down** | Decline the call |
| **R** or **right stick pressed** | Turn the phone and Android sideways (PengVIn's own key, from 0.3.3) |
| **9** | Turn Android by hand |
| **3 / 4**, **5 / 6 / 7** | Volume, previous / play / next |

Change them in **PengVIn → Mods → FruitBridge**.

Android's notifications and calls show in the title with their text while the phone is put away. If you stream, turn them off: write the line `Notifications=0` in `~/.local/share/fruitbridge/FruitBridge.ini` (make the file if it is not there).

FruitBridge's own code: GPL-3.0-or-later. See `LICENSE` and the `notices` folder.
