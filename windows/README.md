# FruitBridge for Windows (experimental preview)

Android on the in-game phone, on Windows. Use your own phone over USB, or an Android 16 with Google Play that runs on your PC.

**This is an early preview.** It has been played in one game folder only, LarpCity 1.4-rc.3 with VISE 0.9.8 on an AMD card. The files use nothing that belongs to one port, so other Windows ports with VISE should work, but nobody has tried them yet. Please say in an [issue](https://github.com/f-taj/FruitBridge/issues) which one you use.

[Español](LEEME.md)

## What you need

- Windows 11 and a port that has **VISE 0.9.8 or newer**.
- **Virtual Android:** virtualization turned on in the BIOS, the Windows feature **Windows Hypervisor Platform**, about 16 GB of free space and 3 GB of free memory.
- **Your own phone:** Android 11 or newer for the best result, a USB cable, and USB debugging.

## Install

1. Close the game. Extract the zip anywhere, for example in Downloads.
2. In the extracted folder, right-click an empty place and choose **Open in Terminal**. Then type, with your own game folder:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\install.ps1 -Game "C:\Games\My port"
   ```

3. For Virtual Android, also type:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\setup-android.ps1 -Game "C:\Games\My port"
   ```

   It asks you to accept Google's terms, downloads three files from Google (2.4 GB), checks them and unpacks them. The files are not part of FruitBridge.
4. Start the game, take out the phone and open **FruitBridge**.

`install.ps1` keeps the version you had before in `FruitBridge-previous`. To remove FruitBridge, use the same command with `-Remove`. Your settings and Android's data stay.

## Keys

| Key | What it does |
|---|---|
| **Up / Down, Enter** | Choose in the FruitBridge menu |
| **Tab** or **D-pad up** | Back to the menu |
| **8** | Touch cursor on or off. Left button: touch. Right button: back. Wheel button: home |
| **Mouse** or **right stick** | While an app uses a camera: look around. With the touch cursor or the large window, hold the right button and move |
| **F12** | Virtual Android in a large window that takes your keyboard, mouse and controller. Press it again, or hold **L3 + R3** for 4 seconds, to leave |
| **Ctrl + V** | In the large window: paste what you copied on the PC |
| **F5** | PC microphone on or off, for Virtual Android |
| **3 / 4** | Volume down / up |
| **5 / 6 / 7** | Previous / play or pause / next |

## What it does

| | Virtual Android | Your phone over USB |
|---|---|---|
| Picture on the 3D phone, touch, Back and Home | Yes | Yes |
| Volume and playback keys, also with the phone put away | Yes | Yes |
| Sound on the PC | Yes | No, it stays on the phone |
| Large window, keyboard and controller | Yes | No |
| Cameras: the back one shares the game's picture, the front one shows your character | Yes | No |
| PC microphone | Yes | No |
| Copy and paste with the PC | Yes | No |
| Android's notifications in the game | Yes | No |
| Calls and texts that other VISE mods send to the in-game phone | Yes | No |

**Cameras.** Open any camera or video call app. The back camera shares the game as you see it. With the front one, the game's camera turns to your character and Android moves to the right side of the screen. Leave the app to go back.

**Microphone.** It is always off at the start. While it is on, **MIC ON** stays on the screen, also with the phone put away.

**Notifications** show the text of your messages in the game. If you stream, set `Notifications=0` in `plugins\FruitBridge\FruitBridge.ini`. Brightness is there too.

**Minecraft and some other games** use OpenGL, because Vulkan can freeze all of Android in the emulator. To try Vulkan, put `GameVulkan=1` under `[Virtual]` in the same file and start Android again (experimental).

## What does not work yet

- The 3D phone does not turn sideways. Landscape apps show small, or use the large window.
- Copying in Android the very same text that it had before does not reach the PC.
- The microphone has only been tried with a generated sound, not with a voice in a call.
- Recording a video inside Android can lose its sound when the PC is busy.
- Games, calls and protected apps depend on the app.

## If something goes wrong

- **The whole game closes with "GPU device removed".** This happens on some AMD cards with LarpCity alone, also without FruitBridge. On my PC it has not come back since I added the line `LARP_RT_WHOLE=1` to LarpCity's `user.env`, in a little over an hour of play. That is a good sign, not a promise. After such a crash, LarpCity starts in Safe Mode without mods: close the game normally and start it again.
- **"Setup required".** A file is missing. Run the installer again, or `setup-android.ps1` for Virtual Android.
- **"VISE is too old".** Update VISE.
- **Virtual Android never starts.** See `virtual.log` in `plugins\FruitBridge`, and `emulator.log` in `plugins\FruitBridge\android\home`. Look at them before you share them: they can name your user folder.

## Privacy

Pictures, sound and touches stay on your PC. Nothing is recorded and FruitBridge sends nothing anywhere. The microphone is opened only between two presses of F5. The cameras film only the game's window, only while an Android app uses them. What you copied on the PC reaches Android only when you press Ctrl + V in the large window. What you copy in Android goes to the PC's clipboard. Android's apps and Google's services follow their own rules.

FruitBridge is independent of the game's developer and publisher, of the ports, VISE and Google. Code: GPL-3.0-or-later. See [NOTICES](NOTICES.md).
