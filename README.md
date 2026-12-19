# FruitBridge for PengVIn

I'm ftaj. FruitBridge is my personal open-source project, vibe-coded from day one with AI assistance. I chose what to build, made the decisions and tested it in the game. My autistic needs apparently included using a real Android phone inside a fictional phone. [Pocket-iOS](https://github.com/FaZeBuns/Pocket-iOS-GTA6) gave me the idea of putting a working phone there. I'm learning programming as I go. Reproducible bug reports are welcome.

**Private review build for PengVIn on Linux.** Virtual Android with Google Play Store preinstalled is required for the first public release. The private installer accepts an owner-supplied local ROM. Its public installation path is still blocked. See [the component inventory and proposed backend](VIRTUAL_ANDROID.md). Publication and the final project license are pending. FruitBridge is independent of Rockstar Games, PengVIn, VISE, Pocket-iOS, Google and the other projects mentioned. None sponsors or endorses it. This package targets PengVIn only. Interest in LarpCity. Larp-More-Better or Vodka can be discussed separately.

[Leer en español](README.es.md). For a local install, use **FruitBridge-PengVIn-0.1.0-review.tar.gz**. The **source-review.tar.gz** archive is for code review and rebuilding. Start with the installation guide for the local Google Play image: [English](INSTALL.md) · [Español](INSTALL.es.md). The intended GitHub maintainer is **f-taj**. A visible credit to ftaj on forks is appreciated whenever practical. 

Contact: Fluxer **Ftaj#4162** Discord **ftaj_**

## What works today

Open FruitBridge in the game's native iFruit menu and select a provider. Physical Android uses an authorized USB phone, scrcpy H.264 and FFmpeg. Virtual Android uses a persistent local development guest and shared-memory image capture. Both display on the 3D handset and accept touch input. A separate microphone picker selects the PC input for the virtual guest. Physical Android uses its own microphone. Virtual audio and ongoing calls can continue while the handset is put away. Choosing another provider can end the guest session. Its disk retains installed apps and data.

The development machine runs Nobara Linux on a Ryzen 7 7700 with a Radeon RX 9070 XT and 32 GB of RAM. The Linux preview was exercised with PengVIn build bd66bedcb0c3-fe183255, VISE 0.8.0, ViceHook installed, a USB Vivo and a private Android 16 emulator profile. The reference virtual configuration uses KVM, hardware graphics, two virtual CPUs, 3072 MiB of RAM and 512 × 1024 video targeting 30 FPS. The target is not a measured game frame rate. The owner confirmed virtual image and touch. Three consecutive interactive runs exited normally. See [tested results and limitations](PENGVIN-ACCEPTANCE.md). The native binary references glibc symbols through GLIBC_2.34 and the system C++ runtime. See BUILD.md in the archive for rebuilding.

## Install the review package

Use your existing compatible PengVIn installation and enable VISE in its mod manager. Use the same ViceHook setup as the tested system. The installer expects the executable under `$XDG_DATA_HOME/PengVIn/current/pengvin` and mods under `$XDG_DATA_HOME/PengVIn/mods`. XDG data defaults to `~/.local/share`. Close the game. Install Python 3.11 or newer, FFmpeg, and the PulseAudio-compatible utilities `pactl`, `pacat` and `parec` through your distribution. A working desktop audio session is required. Desktop notifications use `notify-send` when available.

1. Verify the archive against its accompanying SHA256SUMS with `sha256sum -c SHA256SUMS`. Extract it, enter the extracted directory and run `python3 install.py verify`.
2. Run `python3 install.py install`. This prompts before retrieving the official pinned scrcpy 5.1 archive. Alternatively supply the previously downloaded official archive with `--scrcpy-archive /path/to/archive.tar.gz`. The installer checks its upstream digest. Declining the download leaves physical mode unconfigured. No root privileges are needed.
3. On your own Android phone enable Developer options and USB debugging, connect a data-capable cable and accept the computer's ADB authorization on the phone. Run the following in Bash to select the device. The serial stays in a private local file. Choose only the authorized physical USB entry.

   ```bash
   "${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/runtime/build/pengvin/scrcpy-linux-x86_64-v5.1/adb" devices -l
   read -rp 'Selected USB serial: ' serial
   cfg="${XDG_CONFIG_HOME:-$HOME/.config}/fruitbridge"
   (umask 077 && mkdir -p "$cfg" && printf '%s\n' "$serial" > "$cfg/usb-serial")
   ```

4. Enable FruitBridge in PengVIn's mod manager. Launch **FruitBridge (PengVIn)** from the desktop application menu. This launcher starts the provider supervisor. Opening the ordinary game launcher alone does not supply the Android sockets.

An existing plugin, runtime or launcher at the destination requires explicit `--replace-existing`. Backups remain under the per-user `fruitbridge-pengvin` data directory. Run `python3 install.py uninstall` with the game closed to restore previous entries and archive removed files. Device configuration, external guest data and backups survive removal. Uninstall first when replacing this review bundle.

**Import your own virtual Android image (Linux private review).** Use your own SDK with Android Emulator and ADB, and a trusted local Python environment containing grpcio, grpcio-tools and protobuf. Close the game before installing the mod. From the extracted private build directory run:

```sh
python3 install.py import-rom --android-sdk /path/to/sdk --python /path/to/venv/bin/python
python3 install.py install --skip-physical --virtual-lab "${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/virtual/android36-play-r7"
```

The first command opens a local file chooser. Alternatively add `--rom /path/to/image.zip`. Only the original API 36 Google Play x86_64 revision 7 SDK ZIP matches this build. Omit `--skip-physical` for both providers. The installer creates independent userdata and never downloads the ROM, installs Google apps separately or requests root. Uninstall preserves the guest. See [image requirements, local data handling and the official source](VIRTUAL_ANDROID.md).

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
- **Virtual Android never starts.** Check that the selected lab exists, KVM and host graphics work, and its emulator and control ports are free. The installer does not provision a guest.
- **Audio or microphone issues.** Check desktop audio routing and the selected recording source. Calls in the native Fluxer app can sound low-quality. In a PengVIn test, the other person’s voice was clear, but the microphone audio they received was distorted and cut out. Google account login, DRM, app compatibility and gaming performance vary.
- **Spotify on Virtual Android.** Sign-in failed in the native Spotify app on the emulator profiles tested. There is no confirmed fix for the app. The owner was able to use the [Spotify web player](https://open.spotify.com/) in Chrome inside Android.
- **Stutter or crash.** Include the PengVIn build, GPU driver and the last action taken. A prior AMD session reported device loss. Attribution and release-build frame-time impact remain unverified.

Send a sanitized report with FruitBridge version, PengVIn/VISE versions, OS, hardware, selected mode, settings, reproduction steps and relevant log excerpts. I can fix things more easily when I can reproduce them. See [contributing](CONTRIBUTING.md), [privacy](PRIVACY.md), [credits](CREDITS.md) and [third-party notices](THIRD_PARTY_NOTICES.md).
