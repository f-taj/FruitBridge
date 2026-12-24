# FruitBridge for PengVIn

![FruitBridge mode selector on the phone outside the Ocean View Hotel at night](https://raw.githubusercontent.com/f-taj/FruitBridge/8f2e100873cc3ad940cbb5ecbd9713416918e94e/assets/banner/fruitbridge.png)

Use a USB Android phone or a persistent local Android directly on the 3D in-game phone. I'm ftaj. I designed FruitBridge and tested it in game. My autistic needs apparently included a phone inside a phone. Thanks to [Pocket-iOS](https://github.com/FaZeBuns) for the idea.

[Español](README.es.md) · [Download](https://github.com/f-taj/FruitBridge/releases/latest) · [Installation guide](INSTALL.md) · [New in 0.1.7](#new-in-017) · [Quick start](#quick-start) · [Controls and hotkeys](#controls-and-hotkeys) · [Screenshots](#screenshots-from-pengvin) · [Changelog](CHANGELOG.md)

## Now on Windows too (experimental preview)

FruitBridge runs on Windows ports that have VISE. I play it in LarpCity; other ports should work with the same files but have not been tried. It is a separate, early version: [download](<https://github.com/f-taj/FruitBridge/releases/tag/v0.2.0-windows-preview.1>) · [guide](https://github.com/f-taj/FruitBridge/blob/windows-preview/windows/README.md).

| **Selfie camera** | **Back camera** |
|---|---|
| [![The front camera of Virtual Android showing the character](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/selfie-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/selfie-camera.jpg) | [![The back camera of Virtual Android showing what is ahead of the character](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/rear-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/rear-camera.jpg) |
| **On the 3D phone** | **Large window with your controller** |
| [![Virtual Android on the 3D phone](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/phone.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/phone.jpg) | [![Virtual Android in a large window over the game](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/large-window.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/large-window.jpg) |

**New there first:** copy and paste between the PC and Android, Android's notifications in the game, and calls and texts from other mods. They come to Linux in the next update, when both versions become one.

[![An Android message shown as a card in the game](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/notification.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/notification.jpg)

## New in 0.1.7

- **Less stutter in the game with Virtual Android.** On PCs with an AMD card and AMD integrated graphics, such as most Ryzen 7000 and later desktop models, Android now runs on the integrated graphics and leaves the card's memory to the game.
- **A notice when Android shares the game's card.** It appears while Virtual Android starts. If the game stutters, close your browser or other apps that use the graphics card. [More steps](INSTALL.md#the-game-stutters-or-slows-down).
- **Fixed:** animated pages in Chrome could freeze and leave the emulator using about two CPU cores, even after going back to the Android home screen.
- **Fixed:** the microphone key could stop working if a cleanup step failed.

## New in 0.1.6

- **The 3D phone turns sideways** (experimental). When an Android app goes landscape, the phone turns in your character's hand and the picture fills it. It works for Virtual and Physical Android. The rotation is adapted from [Pocket-iOS](https://github.com/FaZeBuns) by FaZeBuns. To get the small floating window back, turn off **Turn the 3D phone for landscape apps** in Settings → PengVIn → Mods → FruitBridge.
- **The large window now opens with F12** instead of 0, so you can type zeros in Android. A key you assigned yourself is kept.
- **Fixed:** Virtual Android closed right after starting when FFmpeg had no H.264 encoder. It now starts without the cameras.

[![Minecraft on the 3D phone turned sideways](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-game.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-game.jpg)

| **YouTube, Virtual Android** | **YouTube, USB phone** |
|---|---|
| [![A full-screen video on the 3D phone, Virtual Android](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-video.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-video.jpg) | [![A USB phone in landscape on the 3D phone](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-usb.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-usb.jpg) |

> **Thank you, from the heart, to FaZeBuns and everyone behind [Pocket-iOS](https://github.com/FaZeBuns).** I had been racking my brain over landscape mode, trying to work out why it would not work. Their code showed me the way, and they shared it openly for others to learn from. The phone turns in FruitBridge because of them. If you like this feature, please visit their project and give it a star.

## New in 0.1.5

**FruitBridge is still experimental.** Read [what does not work yet](#what-does-not-work-yet) before you install it. Everything in this table is for **Virtual Android**.

**The FruitBridge menu.** Pick Physical Android, Virtual Android or your microphone. The default keys are listed on the same screen.

<a href="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/fruitbridge-menu.jpg"><img src="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/fruitbridge-menu.jpg" alt="FruitBridge 0.1.7 menu with modes and default keys" width="480"></a>

[![Minecraft in the large Android window over the game](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/large-window.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/large-window.jpg)

**Large window (F12).** Minecraft with a controller, inside Virtual Android.

| **Selfie camera** | **Rear camera, sideways by itself** |
|---|---|
| [![Android front camera showing the character, with Android in a floating window](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/selfie-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/selfie-camera.jpg) | [![The 3D phone turned sideways, with Android's rear camera showing the game](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/rear-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/rear-camera.jpg) |

**Portrait apps stay on the handset**

<a href="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/portrait-video.jpg"><img src="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/portrait-video.jpg" alt="YouTube in portrait on the in-game phone" width="420"></a>

| New | Key | How it works |
|---|---|---|
| **Large window with your controls** | **F12** | Opens Android in a large centred window. Your keyboard, mouse and controller go to Android and stop moving the game. Android sees a real controller. Works in portrait and landscape. Press **F12** again to leave, or hold **both sticks (L3 + R3) for 4 seconds**. |
| **Landscape apps** | **9** | The 3D phone turns sideways for full-screen video and other landscape apps. Press **9** to rotate by hand, and again to go back. |
| **Selfie camera** (very experimental) | none | Made for video calls. Open an Android app that uses the front camera. It sees your character, and Android moves to a floating window on the right so you can keep using it. |
| **Rear camera** (very experimental) | none | Made for video calls. The rear camera shows the game, like a screen share. Android turns sideways by itself while it is open. |
| **Microphone indicator** | **F5** | Shows **MIC ON** with a level, **MIC ON - NO SOUND** or **MIC OFF** on screen. |
| **Calls in the background** | setting | Turn on **Keep calls in the Android background** to leave the calling app without losing your microphone. It is off by default. |
| **Microphone repair** | automatic | If the emulator stalls and the call goes silent, FruitBridge reopens the microphone without hanging up. |

Setup also works with whichever VISE version you have installed, and `install.py get-image` takes you to Google's official Android image and checks the file.

**About the cameras:** I designed them mainly for video calls, so people see your character or your game instead of an empty picture. They are still very experimental.

**Games:** I played Minecraft in the large window with my controller and it worked perfectly. Subway Surfers was playable in 0.1.4.

**Calling on Fluxer? Use the browser.** Open Fluxer in Chrome inside Android instead of the Fluxer app. The app limits sound to 8 kHz on emulators, so you sound bad to everyone. End any call in the app first, or it lowers the browser's quality too.

### What does not work yet

- **The native Fluxer app sounds bad.** FruitBridge cannot change that. Other calling apps built the same way may do it too.
- **Spotify's app** failed to sign in on the emulator. The [web player](https://open.spotify.com/) works in Chrome.
- **The front camera can show solid magenta** once in a while. Close the camera and open it again. I have not found the cause.
- **The selfie view** can still look odd in some poses.
- **Cameras, the large window, the rotate key (9) and the PC microphone** do not work with Physical Android. Its landscape apps do turn the 3D phone.
- **Games, calls and DRM apps** depend on the app. I have only tested a few.
- **Not checked for 0.1.7:** frame times measured one by one, the integrated graphics on any PC other than mine, and three game restarts in a row.

## Installing for the first time?

**FruitBridge is available as a full installer.** You can install it directly on a PC that has never had FruitBridge. Under **Releases → Assets**, choose the PengVIn installer archive and `SHA256SUMS`, extract the archive and open `INSTALL.md`. Obtain the Android image with Google Play separately. Choose the source archive if you want to build FruitBridge yourself.


If you don't have too much experience with Linux, I suggest you use an AI agent to help you with the installation. It will make things much more easier.

**For developers:** [standalone build instructions](docs/pengvin-release-build.md), [catalog recipe](docs/pengvin-catalog-request.md) and [contributing](CONTRIBUTING.md).

## What FruitBridge can do

| Feature | How it works |
|---|---|
| Physical Android | Mirror your connected USB phone and control its real apps from the in-game phone. |
| Virtual Android | Use a persistent Android 16 system with Google Play from a locally supplied compatible image. Apps, accounts, settings and files stay in its Android profile. |
| Touch controls | Move the mouse over the virtual cursor, click, hold and drag to interact with Android. |
| Audio and media | Play Android audio on the PC, change volume, and control music with the in-game phone open or stowed. Physical audio requires Android 11+. |
| PC microphone | Select a recording input and explicitly enable it in Virtual Android. |
| Background operation | Stowing the in-game phone or opening the pause menu suspends video while the active Android provider and audio continue running. |
| Vehicle radio | Turn off the vehicle radio on entry when recent Android audio playback is detected. |
| Customization | Rebind the mod hotkeys and adjust Android screen brightness. |

## Installation and requirements

1. Install **FruitBridge**, **FruitBridge Supervisor** and **VISE**. Use the [latest release](https://github.com/f-taj/FruitBridge/releases/latest) for a complete standalone installation, or choose FruitBridge in PengVIn's **Mods → Browse** when the version is available there.
2. Complete the one-time Android setup in the [English installation guide](INSTALL.md) or [Spanish installation guide](INSTALL.es.md). You supply the compatible Android image for virtual mode. USB-only users can skip the virtual image and emulator setup.
   **Android image:** Virtual Android needs one file from Google, [x86_64-36_r07.zip](https://dl.google.com/android/repository/sys-img/google_apis_playstore/x86_64-36_r07.zip) (1.92 GB, [terms](https://developer.android.com/studio/terms)). It is not included. `python3 install.py get-image` opens the official download and checks it for you.
3. Check that all three mods are enabled and start PengVIn from its normal launcher. The supervisor starts the selected Android provider on demand.
4. When updating a Browse installation, update both FruitBridge components together. Keep the prepared Android profile and tools.

**Requirements.** Linux x86_64 and a compatible PengVIn/VISE build. Physical mode uses an authorized USB Android, scrcpy and FFmpeg. Virtual mode uses KVM, host graphics, Android Emulator, ADB, Python and PipeWire with PulseAudio compatibility. The tested image is Android 16, API 36, Google Play x86_64, revision 7. ViceHook is optional. The image and game files are obtained separately.

**Tested with 0.1.7:** PengVIn `2aba0df3a036-bbd0d97f`, VISE 0.9.5 and ViceHook 0.29.2, reusing my prepared Android profile. VISE 0.9.7 has not been tested.

The original reference configuration was Nobara Linux, PengVIn bd66bedcb0c3-fe183255, VISE 0.9.1, Ryzen 7 7700 and RX 9070 XT. [Recorded tests](PENGVIN-ACCEPTANCE.md) · [Android image requirements and terms](VIRTUAL_ANDROID.md).

## Quick start

### Use Physical Android

1. Prepare scrcpy and save your authorized USB device using the [USB setup instructions](INSTALL.md#physical-android-use-your-own-phone).
2. Connect and unlock your phone. Accept USB debugging if Android asks. You can leave the device connected before starting the game.
3. Open the character's phone, select **FruitBridge**, then **Physical Android**.
4. When the live screen appears, press **8** to enable the touch cursor. Move the mouse, left-click to tap, or hold and drag to swipe. Press **8** again to return mouse control to the game.

On Android 11 or newer, the phone's audio is redirected to the PC during capture. The physical phone supplies its own microphone. If you use Android Studio or another ADB client, FruitBridge can reuse its compatible local server. See the [ADB access guide](INSTALL.md#optional-access-android-through-adb) for advanced troubleshooting.

### Use Virtual Android

1. Prepare the compatible Android image and tools using the [installation guide](INSTALL.md).
2. Open the in-game phone, choose **FruitBridge → Virtual Android** and wait for the Android screen. First boot may take a little longer.
3. Press **8** to enable touch. Open apps, use the Android Home/Back gestures and install apps from your chosen image's app store when supported.
4. Press **Tab** or **D-pad up** to return to FruitBridge's mode selector. Changing to Physical Android may shut down the virtual guest. Its data is retained.

Virtual Android uses full network speed and zero simulated latency. The actual internet speed depends on the host connection, VPN and online service.

### Music, calls and background use

- Start music inside Android. You can stow the in-game phone and continue playing. Use the volume and playback hotkeys while the Android provider is active and the game is focused.
- For a PC microphone, return to the FruitBridge selector and open **Microphone**. Choose your recording input, return to **Virtual Android**, and press **F5** to enable it. Allow the Android app's microphone permission when requested. Press **F5** again to mute. Selecting a microphone alone does not enable capture.
- For Fluxer calls, use Fluxer in Chrome instead of its app. Set **Voice & video → Voice processing → Direct input**. The owner confirmed continuous audio in both directions with the in-game phone stowed. Leaving the calling app inside Android can end microphone capture unless **Keep calls in the Android background** is on in the mod's settings. Calls are still experimental.
- If you open the game's pause menu, FruitBridge releases handset controls and suspends video. When you return, the Android screen resumes if the phone is still open.

## Controls and hotkeys

These are the default bindings. Use the number keys in the top keyboard row.

| Key or button | Function |
|---|---|
| Up/down arrows or D-pad up/down | Move through the FruitBridge selector or microphone list. |
| Enter or bottom face button (Xbox A / PlayStation Cross) | Select the highlighted option. |
| Tab or D-pad up | Return from an Android screen to the mode selector. |
| Tab or top face button (Xbox Y / PlayStation Triangle) | Leave the microphone list. |
| **8** | Toggle the Android touch cursor and release it again to control the game. |
| Left mouse button (touch cursor enabled) | Tap, or hold and move to swipe or drag. |
| **3** | Android volume down. |
| **4** | Android volume up. |
| **5** | Previous track. |
| **6** | Play/pause. |
| **7** | Next track. |
| **9** | Rotate the Virtual Android screen. Press again to return to the app's own orientation. |
| **F12** | Open Virtual Android in a large window that takes your keyboard, mouse and controller. Press again, or hold both sticks for 4 seconds, to leave. |
| **F5** | Toggle the Virtual Android microphone when visible. Mute it while the in-game phone is stowed. |
| Normal phone back/stow control | Close the phone while keeping the selected Android provider running. |

Media controls work even with the in-game phone stowed. Keyboard shortcuts only consume input when the corresponding FruitBridge action is available. The pause menu retains its usual controls.

### Change hotkeys

**Where to find them:** Settings → PengVIn → Mods → FruitBridge.

[![FruitBridge in the PengVIn Mods menu](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mods-menu.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mods-menu.jpg)

| **All 10 hotkeys can be changed** | **Settings: brightness, cameras, phone rotation and background calls** |
|---|---|
| [![FruitBridge hotkey list](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/hotkeys.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/hotkeys.jpg) | [![FruitBridge settings](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mod-settings.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mod-settings.jpg) |

1. Open the game's pause menu and go to **Settings → PengVIn → Mods → FruitBridge**.
2. Select the action you want to change, such as **Android play / pause**, **Virtual Android microphone**, **Toggle Android touch cursor** or **Return to FruitBridge mode menu**.
3. Press the desired key combination or controller buttons when the capture prompt appears. **Esc** cancels the capture. **Backspace** or **Delete** removes the binding.
4. Return to the game. The in-phone selector shows the default bindings, so use your assigned keys after customizing them.

The menu's standard arrow/D-pad navigation and mouse touch gestures use their normal controls. See the [complete hotkey instructions](INSTALL.md#configure-fruitbridge-hotkeys).

### Adjust display brightness

Open **Settings → PengVIn → Mods → FruitBridge → Android screen brightness (%)**. The default is **75%**, adjustable from **35% to 100%** in 5% increments. The setting is saved and affects both physical and virtual Android images.

## Screenshots from PengVIn

<a href="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg"><img src="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg" alt="FruitBridge mode selector" width="360"></a>

FruitBridge mode selector.

| FruitBridge in the phone menu | Connected USB phone |
|---|---|
| [![FruitBridge in the phone menu](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-menu.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-menu.jpg) | [![Connected USB phone](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg) |

<details>
<summary>View the other six screenshots</summary>

| Virtual Android home screen | Virtual Android app drawer |
|---|---|
| [![Virtual Android home screen](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-home.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-home.jpg) | [![Virtual Android app drawer](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-apps.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-apps.jpg) |

| Waiting for a USB phone | Starting Virtual Android |
|---|---|
| [![Waiting for a USB phone](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-waiting.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-waiting.jpg) | [![Starting Virtual Android](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-loading.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-loading.jpg) |

| Microphone selection | Android version settings |
|---|---|
| [![Microphone selection](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/microphone.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/microphone.jpg) | [![Android version settings](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-version.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-version.jpg) |

</details>

## Troubleshooting and limitations

**Does the game stutter or slow down?** It is probably running out of video memory. Close your browser and other apps that use the graphics card. [More steps](INSTALL.md#the-game-stutters-or-slows-down).

**Only seeing a toolbar when typing in Virtual Android?** Turn off Gboard’s physical keyboard toolbar. [Steps to show the touch keyboard](INSTALL.md#gboard-only-shows-a-toolbar-when-you-tap-a-text-field).

**Android games:** I played Minecraft in the large window (**F12**) with a controller, and Subway Surfers in 0.1.4. Game support is still in development and compatibility varies by title. In Physical Android mode, games run on your own phone.

- **No phone image.** Start PengVIn normally with the three required mods enabled, and check USB authorization. Verify that the serial still matches the connected USB device. On reconnect the waiting page can appear until a fresh frame arrives.
- **Virtual Android never starts.** Check that the selected lab exists, KVM and host graphics work, and its emulator and control ports are free. Import your local Play image first or reuse the prepared profile.
- **Calls are still experimental.** Check desktop audio routing and the selected recording source. Further work is needed for reliable app compatibility. Calls in the native Fluxer app sound low-quality because its WebRTC library limits audio to 8 kHz on every Android emulator. Fluxer web in Chrome records at 48 kHz. For Fluxer web, the owner confirmed continuous microphone audio after selecting **Voice & video → Voice processing → Direct input**. The call continued with the in-game phone stowed. Leaving the calling app inside Android can end microphone capture unless the experimental background calls option is on. [Fluxer voice processing help](https://fluxer.com/help/noise-suppression). Google account login, DRM, app compatibility and gaming performance vary.
- **Spotify on Virtual Android.** Sign-in failed in the native Spotify app on the emulator profiles tested. There is no confirmed fix for the app. The owner was able to use the [Spotify web player](https://open.spotify.com/) in Chrome inside Android.
- **Still stuttering, or a crash.** Include the PengVIn build, GPU driver and the last action taken. A prior AMD session reported device loss. Attribution and release-build frame-time impact remain unverified.

Send a sanitized report with FruitBridge version, PengVIn/VISE versions, OS, hardware, selected mode, settings, reproduction steps and relevant log excerpts. I can fix things more easily when I can reproduce them. See [contributing](CONTRIBUTING.md), [privacy](PRIVACY.md), [credits](CREDITS.md) and [third-party notices](THIRD_PARTY_NOTICES.md).

FruitBridge is independent of the game's developer and publisher, PengVIn, VISE, Google and Pocket-iOS. Visible credit to ftaj is appreciated. FruitBridge's original code is licensed under GPL-3.0-or-later. See [LICENSE](LICENSE) and [third-party notices](THIRD_PARTY_NOTICES.md).

## Contact

- Fluxer: `Ftaj#4162`
- Discord: `ftaj_`
