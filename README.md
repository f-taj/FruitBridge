# FruitBridge for PengVIn

![FruitBridge mode selector on the phone outside the Ocean View Hotel at night](https://raw.githubusercontent.com/f-taj/FruitBridge/8f2e100873cc3ad940cbb5ecbd9713416918e94e/assets/banner/fruitbridge.png)

Use a USB Android phone or a persistent local Android directly on the 3D iFruit handset. I'm ftaj. I designed FruitBridge and tested it in game. My autistic needs apparently included a phone inside a phone. Thanks to [Pocket-iOS](https://github.com/FaZeBuns/Pocket-iOS-GTA6) for the idea.

[Español](README.es.md) · [Installation](INSTALL.md) · [Download FruitBridge 0.1.1](https://github.com/f-taj/FruitBridge/releases/tag/v0.1.1) · [Changelog](CHANGELOG.md)

## Installing for the first time?

**FruitBridge 0.1.1 is available as a full installer.** You can install it directly on a PC that has never had FruitBridge. Under **Releases → Assets**, choose the PengVIn installer archive and `SHA256SUMS`, extract the archive and open `INSTALL.md`. Obtain the Android image with Google Play separately. Choose the source archive if you want to build FruitBridge yourself.

If you are upgrading from 0.1.0 and already have an Android profile, follow the [upgrade route](INSTALL.md#start-here) to keep your data.

If you don't have too much experience with Linux, I suggest you use an AI agent to help you with the installation. It will make things much more easier.

**For developers:** [standalone build instructions](docs/pengvin-release-build.md), [catalog recipe](docs/pengvin-catalog-request.md) and [contributing](CONTRIBUTING.md).

## Screenshots from PengVIn

<a href="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg"><img src="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg" alt="FruitBridge mode selector (screenshot from version 0.1.0)" width="360"></a>

FruitBridge mode selector (screenshot from version 0.1.0).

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

**Starting version 0.1.1.** The current launch method is experimental. Open **FruitBridge (PengVIn)** from your Linux applications menu. This shortcut starts the supervisor, which prepares the local Android connections and then starts PengVIn with your enabled mods. If you start the game from the ordinary launcher, the FruitBridge icon can still appear in iFruit, but the game does not receive those connections and the phone can remain on the waiting screen.

In the 0.1.2 development branch, the catalog packages are **FruitBridge** (requires VISE and FruitBridge Supervisor) and **FruitBridge Supervisor**. After configuring Android, launch PengVIn normally with both enabled. Select a provider once. With PengVIn focused, use the top-row **5** for previous track, **6** for play/pause and **7** for next track, including when iFruit is put away. The Android media app must handle the command. The published 0.1.1 still uses its desktop entry.

The proposed PengVIn Browse integration stages the plugin and a setup folder. After installation, close PengVIn, follow the installed README to configure the supervisor, then use **FruitBridge (PengVIn)** from the desktop menu. This starts the same game and enabled mods. The standalone installer is a separate route. [Step-by-step guide](INSTALL.md)

The 0.1.0 reference used Nobara Linux x86_64, PengVIn bd66bedcb0c3-fe183255, VISE 0.8.0, a Ryzen 7 7700 and RX 9070 XT. VISE is required. ViceHook was present in that run and is not a declared dependency. Virtual Android needs accessible KVM, host graphics, Android Emulator and ADB, the Python transport and a PulseAudio-compatible session. Physical Android needs an authorized USB phone, the pinned scrcpy transport and FFmpeg. [Recorded results](PENGVIN-ACCEPTANCE.md) · [Image requirements and terms](VIRTUAL_ANDROID.md)

## Configure physical USB

Physical Android mirrors your actual USB phone and sends your touches back to it. Follow the [USB setup guide](INSTALL.md#physical-android-use-your-own-phone) to install scrcpy, authorize the PC and select your phone.

## Controls

| Where | Input | Action |
|---|---|---|
| Mode menu | Up/down arrows or D-pad, Enter or bottom face button | Highlight and select |
| Android view | Tab or D-pad up | Return to the mode menu |
| Microphone list | Tab or top face button | Back |
| Android view | 8, top number row | Toggle the touch cursor |
| Game focused, Android provider active | 3 / 4, top number row | Volume down / up, including with the handset stowed |
| Virtual Android | F5 | Toggle selected PC microphone while visible. While hidden it can only mute. |

## Troubleshooting and limitations

**Only seeing a toolbar when typing in Virtual Android?** Turn off Gboard’s physical keyboard toolbar. [Steps to show the touch keyboard](INSTALL.md#gboard-only-shows-a-toolbar-when-you-tap-a-text-field).

**Android games:** Game support in Virtual Android is still in development. Emulator compatibility varies by title, so I can’t guarantee that a game will launch or run correctly. In Physical Android mode, games run on your own phone.

- **No phone image.** Start the FruitBridge launcher, check mod enablement and USB authorization. Verify that the serial still matches the connected USB device. On reconnect the waiting page can appear until a fresh frame arrives.
- **Virtual Android never starts.** Check that the selected lab exists, KVM and host graphics work, and its emulator and control ports are free. Import your local Play image first or reuse the prepared profile.
- **Audio or microphone issues.** Check desktop audio routing and the selected recording source. Calls in the native Fluxer app can sound low-quality. In a PengVIn test, the other person’s voice was clear, but the microphone audio they received was distorted and cut out. Google account login, DRM, app compatibility and gaming performance vary.
- **Spotify on Virtual Android.** Sign-in failed in the native Spotify app on the emulator profiles tested. There is no confirmed fix for the app. The owner was able to use the [Spotify web player](https://open.spotify.com/) in Chrome inside Android.
- **Stutter or crash.** Include the PengVIn build, GPU driver and the last action taken. A prior AMD session reported device loss. Attribution and release-build frame-time impact remain unverified.

Send a sanitized report with FruitBridge version, PengVIn/VISE versions, OS, hardware, selected mode, settings, reproduction steps and relevant log excerpts. I can fix things more easily when I can reproduce them. See [contributing](CONTRIBUTING.md), [privacy](PRIVACY.md), [credits](CREDITS.md) and [third-party notices](THIRD_PARTY_NOTICES.md).

FruitBridge is independent of Rockstar Games, PengVIn, VISE, Google and Pocket-iOS. Visible credit to ftaj is appreciated. The project license decision and third-party notice review remain open.

## Contact

- Fluxer: `Ftaj#4162`
- Discord: `ftaj_`
