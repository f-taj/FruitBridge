# FruitBridge for PengVIn

![FruitBridge app icon](assets/fruitbridge-icon-256.png)

Use a USB Android phone or a persistent local Android directly on the 3D iFruit handset. I'm ftaj. I vibe-coded this personal project with AI assistance from day one, made the design decisions and tested it in game. My autistic needs apparently included a phone inside a phone. Thanks to [Pocket-iOS](https://github.com/FaZeBuns/Pocket-iOS-GTA6) for the idea.

[Español](README.es.md) · [Installation](INSTALL.md) · [Published 0.1.0](https://github.com/f-taj/FruitBridge/releases/tag/v0.1.0) · [Changelog](CHANGELOG.md)

## Installing for the first time?

**0.1.1 is designed as a full installation.** Once released, you can start directly with that version even if you have never installed FruitBridge. Under **Releases → Assets**, choose the PengVIn installer archive and `SHA256SUMS`, extract the archive and open `INSTALL.md`. Obtain the Android image with Google Play separately. Choose the source archive if you want to build FruitBridge yourself.

For now, [0.1.0 is the available download](https://github.com/f-taj/FruitBridge/releases/tag/v0.1.0). If you already have an Android profile and plan to move to 0.1.1, follow the [upgrade route](INSTALL.md#start-here) to keep your data.

**For developers:** [standalone build instructions](docs/pengvin-release-build.md), [catalog recipe](docs/pengvin-catalog-request.md) and [contributing](CONTRIBUTING.md).

## Features

- Choose Physical Android or Virtual Android in a single native app. Navigate with the touch cursor.
- Keep virtual apps and playback running when the handset is put away. Choose a PC microphone and explicitly unmute it for virtual input.
- Keep Android apps and files across game restarts. Supply your own unrooted Android 16 API 36 Google Play x86_64 revision 7 ZIP.

## Installation and requirements

**0.1.1 is an untested development revision.** The proposed GTAHub Browse integration stages the plugin and a setup folder. After installation, close PengVIn, follow the installed README to configure the supervisor, then use **FruitBridge (PengVIn)** from the desktop menu. This starts the same game and enabled mods. The standalone installer is a separate route. [Step-by-step guide](INSTALL.md)

The 0.1.0 reference used Nobara Linux x86_64, PengVIn bd66bedcb0c3-fe183255, VISE 0.8.0, a Ryzen 7 7700 and RX 9070 XT. VISE is required. ViceHook was present in that run and is not a declared dependency. Virtual Android needs accessible KVM, host graphics, Android Emulator and ADB, the Python transport and a PulseAudio-compatible session. Physical Android needs an authorized USB phone, the pinned scrcpy transport and FFmpeg. [Recorded results](PENGVIN-ACCEPTANCE.md) · [Image requirements and terms](VIRTUAL_ANDROID.md)

## Configure physical USB

When installing both modes, omit `--skip-physical` and obtain the pinned tools through the installer.

On your own Android phone enable Developer options and USB debugging, connect a data-capable cable and accept the computer's ADB authorization on the phone. Run the following in Bash to select the device. The serial stays in a private local file. Choose only the authorized physical USB entry.

   ```bash
   "${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/runtime/build/pengvin/scrcpy-linux-x86_64-v5.1/adb" devices -l
   read -rp 'Selected USB serial: ' serial
   cfg="${XDG_CONFIG_HOME:-$HOME/.config}/fruitbridge"
   (umask 077 && mkdir -p "$cfg" && printf '%s\n' "$serial" > "$cfg/usb-serial")
   ```

## Controls

| Where | Input | Action |
|---|---|---|
| Mode menu | Up/down arrows or D-pad, Enter or bottom face button | Highlight and select |
| Android view | Tab or D-pad up | Return to the mode menu |
| Microphone list | Tab or top face button | Back |
| Android view | 8, top number row | Toggle the touch cursor |
| Focused live Android view | 3 / 4, top number row | Volume down / up |
| Virtual Android | F5 | Toggle selected PC microphone while visible. While hidden it can only mute. |

## Troubleshooting and limitations

- **No phone image.** Start the FruitBridge launcher, check mod enablement and USB authorization. Verify that the serial still matches the connected USB device. On reconnect the waiting page can appear until a fresh frame arrives.
- **Virtual Android never starts.** Check that the selected lab exists, KVM and host graphics work, and its emulator and control ports are free. Import your local Play image first or reuse the prepared profile.
- **Audio or microphone issues.** Check desktop audio routing and the selected recording source. Calls in the native Fluxer app can sound low-quality. In a PengVIn test, the other person’s voice was clear, but the microphone audio they received was distorted and cut out. Google account login, DRM, app compatibility and gaming performance vary.
- **Spotify on Virtual Android.** Sign-in failed in the native Spotify app on the emulator profiles tested. There is no confirmed fix for the app. The owner was able to use the [Spotify web player](https://open.spotify.com/) in Chrome inside Android.
- **Stutter or crash.** Include the PengVIn build, GPU driver and the last action taken. A prior AMD session reported device loss. Attribution and release-build frame-time impact remain unverified.

Send a sanitized report with FruitBridge version, PengVIn/VISE versions, OS, hardware, selected mode, settings, reproduction steps and relevant log excerpts. I can fix things more easily when I can reproduce them. See [contributing](CONTRIBUTING.md), [privacy](PRIVACY.md), [credits](CREDITS.md) and [third-party notices](THIRD_PARTY_NOTICES.md).

FruitBridge is independent of Rockstar Games, PengVIn, VISE, Google and Pocket-iOS. Visible credit to ftaj is appreciated. The project license decision and third-party notice review remain open.
