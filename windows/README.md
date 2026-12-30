# FruitBridge for Windows (experimental)

Android on the in-game phone, on Windows. Use your own phone over USB or Wi-Fi, or an Android 16 with Google Play that runs on your PC.

**This is experimental.** It has been played in one game folder only, LarpCity 1.4-rc.3 with VISE 0.9.8 on an AMD card. The files use nothing that belongs to one port, so other Windows ports with VISE should work, but nobody has tried them yet. Please say in an [issue](https://github.com/f-taj/FruitBridge/issues) which one you use.

[Español](LEEME.md)

## What you need

- Windows 11 and a port that has **VISE 0.9.8 or newer**.
- **Virtual Android:** virtualization turned on in the BIOS, the Windows feature **Windows Hypervisor Platform**, about 16 GB of free space and 3 GB of free memory.
- **Your own phone:** Android 11 or newer for the best result, and a USB cable with USB debugging, or [Wi-Fi](#your-phone-without-a-cable).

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

## Your phone without a cable

This is new on Windows and **has not been tried with a real phone here yet**. On Linux I use it with mine. It needs Android 11 or newer, and the phone and the PC on the same home network. Windows may ask whether ADB may use the network: allow it on private networks.

1. On the phone, turn on developer options and **Wireless debugging**, and allow it on your network.
2. In the game, open **FruitBridge** and choose **Physical Android**. On **Waiting for your phone**, press **Enter**.
3. On the phone, tap the words **Wireless debugging**, then **Pair device with pairing code**. Leave that window open.
4. Type its six digits in the game, with the number keys.

You pair only once. FruitBridge uses only phones that you paired in the game, or whose address you wrote down: if you paired yours with ADB yourself, pair it once here. A cable is used first when there is one.

## Keys

| Key | What it does |
|---|---|
| **Up / Down, Enter** | Choose in the FruitBridge menu |
| **Tab** or **D-pad up** | Back to the menu |
| **8** | Touch cursor on or off. Left button: touch. Right button: back. Wheel button: home |
| **Mouse** or **right stick** | While an app uses a camera: look around. With the touch cursor or the large window, hold the right button and move |
| **9** | Turn Android's screen, and back |
| **F12** | Android in a large window that takes your keyboard, mouse and controller. Press it again, or hold **L3 + R3** for 4 seconds, to leave |
| **Ctrl + V** | In the large window: paste what you copied on the PC |
| **F5** | PC microphone on or off, for Virtual Android |
| **3 / 4** | Volume down / up |
| **5 / 6 / 7** | Previous / play or pause / next |
| **Page Up**, or **L1 (LB) + D-pad right** | Open the notification on the card, for 8 seconds, or answer the call |
| **Page Down**, or **L1 (LB) + D-pad left** | Decline the call |

These keys are Android's only while they do something. Without Android the game gets them. To choose others, open VISE's menu, then **Extensions & Custom Menus → FruitBridge → Keys**: choose a row and press the new key. **Esc** leaves it as it is and **Backspace** leaves it without a key. If another row had that key, the two change places. They are also under `[Keys]` in `plugins\FruitBridge\FruitBridge.ini`.

## What it does

| | Virtual Android | Your own phone |
|---|---|---|
| Picture on the 3D phone, touch, Back and Home | Yes | Yes |
| Volume and playback keys, also with the phone put away | Yes | Yes |
| Sound on the PC | Yes | Yes, from Android 11 on. The phone itself is silent meanwhile |
| Large window, keyboard and controller | Yes | Yes |
| Cameras: the back one shares the game's picture, the front one shows your character | Yes | No |
| PC microphone | Yes | No |
| Copy and paste with the PC | Yes | Yes |
| Android's notifications and calls as cards in the game | Yes | Yes |
| Calls and texts that other VISE mods send to the in-game phone | Yes | No |

**Landscape apps** turn the 3D phone sideways in the character's hand, with both kinds of Android. If you turn that off in VISE's menu, or with a build of the game other than 1.0.2.1, they open in a window at the side of the screen instead.

The turn is smooth, and the hand takes the phone by its end with the fingers. **Hold the turned phone with the fingers** in the same menu turns the second part off.

**Cameras.** Open any camera or video call app. The back camera shares the game as you see it. Android turns sideways for it. With the front one, the game's camera turns to your character and Android moves to the right side of the screen. Leave the app to go back.

**Microphone.** It is always off at the start. Choose which one to use with **Microphone** in FruitBridge's menu. If that one is not connected, no other is opened. While it is on, **MIC ON** stays on the screen, also with the phone put away.

**Notifications** show the text of your messages in the game. If you stream, turn them off in VISE's menu, under **Extensions & Custom Menus → FruitBridge**. Brightness is there too. Both are also in `plugins\FruitBridge\FruitBridge.ini`.

**Minecraft and some other games** use OpenGL, because Vulkan can freeze all of Android in the emulator. To try Vulkan, turn it on in the same menu and start Android again (experimental).

**Car radio.** If Android is heard when you get into a car, the radio goes off once. You can turn it on again.

## What does not work yet

- Sound comes later than the picture: about 0.4 seconds from a touch to its sound in Chrome. Most of it is inside Android. Bluetooth headphones add their own.
- Copying in Android the very same text that it had before does not reach the PC.
- Not tried yet on Windows: a real phone over Wi-Fi, notifications and calls of a real phone, and the L1 combinations with a real controller (I tried them with LarpCity's emulated one).
- Recording a video inside Android can lose its sound when the PC is busy.
- Games, calls and protected apps depend on the app.

## If something goes wrong

- **The whole game closes with "GPU device removed".** This happens on some AMD cards with LarpCity alone, also without FruitBridge. I do not know yet whether FruitBridge makes it more frequent. While testing 0.2.2 it closed 3 of the first 4 times, about a minute and a half after the start, and then not once in 9 more starts and an hour of play. With 0.3.1 it happened only in tests with the game's camera in first person, 3 times in 3 sessions. In that view, expect it. With 0.3.2 it happened in 2 of 2 sessions in the normal view, after 3 to 5 minutes, and about a minute after the second one, with the game already closed, the PC restarted by itself. I do not know the cause. Save your work in other programs before you play. The line `LARP_RT_WHOLE=1` in LarpCity's `user.env` may help, but the closes happened with it. After such a crash, LarpCity starts in Safe Mode without mods: close the game normally and start it again.
- **"Setup required".** A file is missing. Run the installer again, or `setup-android.ps1` for Virtual Android.
- **"VISE is too old".** Update VISE.
- **Virtual Android never starts.** See `virtual.log` in `plugins\FruitBridge`, and `emulator.log` in `plugins\FruitBridge\android\home`. Look at them before you share them: they can name your user folder.

## Privacy

Pictures, sound and touches stay on your PC. Nothing is recorded and FruitBridge sends nothing anywhere. The microphone is opened only between two presses of F5. The cameras film only the game's window, only while an Android app uses them. What you copied on the PC reaches Android only when you press Ctrl + V in the large window. What you copy in Android goes to the PC's clipboard only while Android is shown in the game. Android's apps and Google's services follow their own rules.

FruitBridge is independent of the game's developer and publisher, of the ports, VISE and Google. Code: GPL-3.0-or-later. See [NOTICES](NOTICES.md).
