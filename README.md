# FruitBridge for PengVIn

![FruitBridge mode selector on the phone outside the Ocean View Hotel at night](https://raw.githubusercontent.com/f-taj/FruitBridge/8f2e100873cc3ad940cbb5ecbd9713416918e94e/assets/banner/fruitbridge.png)

Use a USB Android phone or a persistent local Android directly on the 3D iFruit handset. I'm ftaj. I designed FruitBridge and tested it in game. My autistic needs apparently included a phone inside a phone. Thanks to [Pocket-iOS](https://github.com/FaZeBuns/Pocket-iOS-GTA6) for the idea.

[Español](README.es.md) · [Installation](INSTALL.md) · [Download FruitBridge](https://github.com/f-taj/FruitBridge/releases/latest) · [Changelog](CHANGELOG.md)

## Installing for the first time?

**FruitBridge is available as a full installer.** You can install it directly on a PC that has never had FruitBridge. Under **Releases → Assets**, choose the PengVIn installer archive and `SHA256SUMS`, extract the archive and open `INSTALL.md`. Obtain the Android image with Google Play separately. Choose the source archive if you want to build FruitBridge yourself.


If you don't have too much experience with Linux, I suggest you use an AI agent to help you with the installation. It will make things much more easier.

**For developers:** [standalone build instructions](docs/pengvin-release-build.md), [catalog recipe](docs/pengvin-catalog-request.md) and [contributing](CONTRIBUTING.md).

## Screenshots from PengVIn

<a href="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg"><img src="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg" alt="FruitBridge mode selector" width="360"></a>

FruitBridge mode selector.

| FruitBridge in the iFruit menu | Connected USB phone |
|---|---|
| [![FruitBridge in the iFruit menu](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/ifruit-menu.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/ifruit-menu.jpg) | [![Connected USB phone](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg) |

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

## Features

- Choose Physical Android or Virtual Android in a single native app. Navigate with the touch cursor.
- Keep virtual apps and playback running when the handset is put away. Choose a PC microphone and explicitly unmute it for virtual input.
- Keep Android apps and files across game restarts. Supply your own unrooted Android 16 API 36 Google Play x86_64 revision 7 ZIP.

## Installation and requirements

enable FruitBridge, FruitBridge Supervisor and VISE. Complete the one-time Android setup and start the game from the normal launcher. The supervisor requests network access for Android through the runtime API. [Step-by-step guide](INSTALL.md).

The reference build was tested on Nobara Linux x86_64, PengVIn bd66bedcb0c3-fe183255, VISE 0.9.1, a Ryzen 7 7700 and RX 9070 XT. VISE is required. ViceHook is optional. Virtual Android needs accessible KVM, host graphics, Android Emulator and ADB, the Python transport and a PipeWire session with PulseAudio compatibility. Physical Android needs an authorized USB phone, the pinned scrcpy transport and FFmpeg. [Recorded results](PENGVIN-ACCEPTANCE.md) · [Image requirements and terms](VIRTUAL_ANDROID.md) The owner confirmed physical and virtual image and touch, USB audio, configurable shortcuts, brightness and pause-menu navigation in the 0.1.4 development tests.

**0.1.4 network configuration:** the virtual emulator explicitly uses full network speed and zero simulated latency. A local HTTP connectivity test succeeded; actual internet speed still depends on the host network and services.

## Configure physical USB

Physical Android mirrors your actual USB phone and sends your touches back to it. On Android 11 or newer it can also forward the device audio to the PC while the handset is put away. Follow the [USB setup guide](INSTALL.md#physical-android-use-your-own-phone) to install scrcpy, authorize the PC and select your phone. Virtual Android uses its own local ADB server. Physical Android reuses an existing compatible local ADB server when available, or starts an owned USB server. Normal use needs no manual ADB commands. For debugging or direct access, follow the [ADB instructions](INSTALL.md#optional-access-android-through-adb).

## Default controls

| Where | Input | Action |
|---|---|---|
| Mode menu | Up/down arrows or D-pad, Enter or bottom face button | Highlight and select |
| Android view | Tab or D-pad up | Return to the mode menu |
| Microphone list | Tab or top face button | Back |
| Android view | 8, top number row | Toggle the touch cursor |
| Game focused, Android provider active | 3 / 4, top number row | Volume down / up, including with the handset stowed |
| Game focused, Android provider active | 5 / 6 / 7, top number row | Previous / play-pause / next, including with the handset stowed |
| Virtual Android | F5 | Toggle selected PC microphone while visible. While hidden it can only mute. |

Media, microphone, touch cursor and mode menu shortcuts can be reassigned in PengVIn’s **Hotkeys** tab. Keyboard chords are intercepted while the corresponding FruitBridge action is available. The game pause menu temporarily takes input ownership, while Android and its audio remain active. See [hotkey setup](INSTALL.md#configure-fruitbridge-hotkeys).

Adjust **Android screen brightness (%)** under the game's **Settings → PengVIn → Mods → FruitBridge**. The default is 75%; it applies to both Android providers.

## Troubleshooting and limitations

**Only seeing a toolbar when typing in Virtual Android?** Turn off Gboard’s physical keyboard toolbar. [Steps to show the touch keyboard](INSTALL.md#gboard-only-shows-a-toolbar-when-you-tap-a-text-field).

**Android games:** I tested Subway Surfers in Virtual Android for 0.1.4 and was able to play it. Game support is still in development and compatibility varies by title. In Physical Android mode, games run on your own phone.

- **No phone image.** Start PengVIn normally with the three required mods enabled, and check USB authorization. Verify that the serial still matches the connected USB device. On reconnect the waiting page can appear until a fresh frame arrives.
- **Virtual Android never starts.** Check that the selected lab exists, KVM and host graphics work, and its emulator and control ports are free. Import your local Play image first or reuse the prepared profile.
- **Calls are still experimental.** Check desktop audio routing and the selected recording source. Further work is needed for reliable app compatibility. Calls in the native Fluxer app can sound low-quality: previous examination found its WebRTC emulator path used 8 kHz audio. For Fluxer web, the owner confirmed continuous microphone audio after selecting **Voice & video → Voice processing → Direct input**. Keep Chrome in the foreground inside Android; the call continued with iFruit stowed. Switching to another Android app can interrupt Chrome microphone capture. [Fluxer voice processing help](https://fluxer.com/help/noise-suppression). Google account login, DRM, app compatibility and gaming performance vary.
- **Spotify on Virtual Android.** Sign-in failed in the native Spotify app on the emulator profiles tested. There is no confirmed fix for the app. The owner was able to use the [Spotify web player](https://open.spotify.com/) in Chrome inside Android.
- **Stutter or crash.** Include the PengVIn build, GPU driver and the last action taken. A prior AMD session reported device loss. Attribution and release-build frame-time impact remain unverified.

Send a sanitized report with FruitBridge version, PengVIn/VISE versions, OS, hardware, selected mode, settings, reproduction steps and relevant log excerpts. I can fix things more easily when I can reproduce them. See [contributing](CONTRIBUTING.md), [privacy](PRIVACY.md), [credits](CREDITS.md) and [third-party notices](THIRD_PARTY_NOTICES.md).

FruitBridge is independent of Rockstar Games, PengVIn, VISE, Google and Pocket-iOS. Visible credit to ftaj is appreciated. FruitBridge's original code is licensed under GPL-3.0-or-later. See [LICENSE](LICENSE) and [third-party notices](THIRD_PARTY_NOTICES.md).

## Contact

- Fluxer: `Ftaj#4162`
- Discord: `ftaj_`
