# Install FruitBridge on Linux

[Español](INSTALL.es.md) · [Project overview](https://github.com/f-taj/FruitBridge)

FruitBridge puts Android on the **3D phone inside PengVIn**. This guide sets up **Virtual Android with Google Play**. You do not need a physical phone, root access to Android, or a Google login to check that the screen and touch work.


## Start here

**Install FruitBridge 0.1.7.** Use the complete `FruitBridge-PengVIn-0.1.7-review.tar.gz` with its matching `SHA256SUMS`, or install both mods through Browse when available.

The standalone package installs FruitBridge on a PC that has never had the mod. Choose your route:

| My situation | What to do |
|---|---|
| First install, and I have the installer archive | Follow steps 1 through 8. Choose **Standalone archive** in step 5. |
| I installed FruitBridge from **Mods → Browse** | Once the catalog offers FruitBridge, use **From Browse** in step 5. Browse installs the mod; you set up Android once. |
| I already have a compatible Android profile | Keep the profile and reuse it at step 8. |

**Updating from Browse:** update both FruitBridge and FruitBridge Supervisor together. Reuse your prepared Android profile and installed tools. If setup is missing, follow the setup steps below.

**First time only:** check that the PC can run Android, prepare the tools and select the image. **Each time you play:** use the ordinary PengVIn launcher with FruitBridge, FruitBridge Supervisor and VISE enabled.

**Only connecting your own USB phone?** See [Physical Android](#physical-android-use-your-own-phone). You may skip the KVM and Python 3.14 requirements, steps 4, 6 and 7, and the virtual command in step 8; follow the USB procedure in that section. You need Python 3.11 or newer, FFmpeg, the audio tools and PengVIn.

## 1. Open a terminal and check your PC

On the tested KDE desktop, open the application menu and search for **Konsole**. On another desktop, search for **Terminal**. A terminal is a window where you paste commands. Paste each box with **Ctrl+Shift+V**, then press **Enter**. Wait for the prompt to return before pasting the next box. Start with this command to use Bash, the shell used by this guide. It normally shows a new prompt. If Bash is missing, install it from your distribution before continuing.

```bash
bash
```

Run this from any folder. It shows your distribution, CPU architecture, and whether your account can use KVM. KVM is the Linux feature that lets Android use hardware virtualization.

```bash
. /etc/os-release
printf '%s\n' "$PRETTY_NAME"
uname -m
if [[ -r /dev/kvm && -w /dev/kvm ]]; then echo "KVM OK"; else echo "Check KVM access"; fi
```

The tested machine reported **Nobara 44**, **x86_64** and **KVM OK**, with a Ryzen 7 7700, RX 9070 XT and 32 GiB RAM. Those hardware specs describe the test PC. The guest uses two virtual CPUs, 3072 MiB RAM and a growing data disk configured for 32 GiB. Allow space in your home folder for the original ZIP (1.92 GB), a temporary copy, the extracted image and your apps. Your file manager can show free space under drive properties.

If you see another architecture, stop: the candidate targets x86_64. If KVM is unavailable, check that hardware virtualization is enabled and ask your distribution for its normal user access procedure. Running FruitBridge with administrator privileges is unnecessary.

## 2. Find PengVIn and check the build

PengVIn runs the game; VISE loads FruitBridge into it. First open **PengVIn** from the desktop application menu and make sure your own game reaches a playable scene with sound. If you do not have PengVIn, use the **Install** section in the upstream README. The tested project's installation instructions use signed source from Radicle and build PengVIn locally. A current upstream install may select a newer build. We have not verified a public one-click download for this exact historical build. If you cannot obtain it, ask the maintainer before proceeding. PengVIn Radicle repository: `rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b`.

In PengVIn's **Mods** page, check that **VISE** is installed and enabled. The original reference setup had **ViceHook 0.15.0** enabled; the December 22 compatibility check used **ViceHook 0.28.1**. In the file manager, **Home** is your personal folder. On KDE press **Ctrl+H** to show hidden folders, then open `.local → share → PengVIn`. The active program is under `current`; plugins are under `mods`. If you use a custom XDG data folder, the command below finds it for you.

```bash
game="${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn"
printf 'PengVIn: %s\n' "$game"
readlink -f "$game/current"
grep '^version' "$game/mods/vise/mod.toml"
```

The output shows the active PengVIn build followed by the installed VISE version. FruitBridge 0.1.7 was used in game on `versions/2aba0df3a036-bbd0d97f` with VISE 0.9.5. The published FruitBridge 0.1.4 libraries have been confirmed in game on `versions/2aba0df3a036-90b0d47d` with VISE 0.9.5, after reinstalling both mods and reusing a prepared Android profile. The original reference is `versions/bd66bedcb0c3-fe183255` with VISE 0.9.1. ViceHook is optional. Other builds require separate validation. A missing manifest means the corresponding mod is absent from the expected folder.

**VISE version:** setup uses whichever VISE version PengVIn has installed. Keep VISE updated from PengVIn's **Mods** page. The 0.1.4 installer only accepts VISE 0.8.0, 0.9.0 and 0.9.1 and stops with `Unreviewed VISE version` on others; use a later FruitBridge package if you see that message. Close the game **and the PengVIn launcher** before installation.

## 3. Check Linux tools

**Nobara / Fedora.** In the same terminal, run the block below. Python runs the installer (3.11 or newer); the preselected Android helper downloads specifically need **CPython 3.14**. FFmpeg handles video in physical mode and is checked even for a virtual-only installation. PipeWire and its PulseAudio-compatible tools connect sound and microphone to your desktop audio session. Virtual Android uses PipeWire for temporary audio devices.

```bash
python3 --version
python3.14 --version
for tool in ffmpeg pactl pacat parec pw-cli; do command -v "$tool" || echo "Missing: $tool"; done
pactl info
```

Look for both Python versions, five program paths and audio server information. If `pactl info` cannot connect, log into your normal desktop and check that audio works there. For missing programs, use your distribution's graphical software manager, or use DNF below **only on Nobara/Fedora**. It asks the system package manager for the programs by filename. Review its proposed changes. Your Linux password may be requested and will not appear as you type. If your repositories cannot provide Python 3.14 or propose removing your multimedia stack, cancel and ask for help. Run the checks again after installing.

```bash
sudo dnf install /usr/bin/python3.14 /usr/bin/ffmpeg /usr/bin/pactl /usr/bin/pacat /usr/bin/parec /usr/bin/pw-cli
```

**In-game cameras.** Virtual Android's cameras also need an H.264 encoder in FFmpeg. This command should print `libx264` or `libopenh264`:

```bash
ffmpeg -hide_banner -encoders 2>/dev/null | grep -oE 'libx264 |libopenh264 '
```

If it prints nothing, install a FFmpeg build that includes one of them. The rest of FruitBridge does not need it.

**Other distributions.** Only Nobara was tested end to end. Use your distribution's software manager to find those same executables and Python's `venv` support. Package names, KVM permissions and audio setup vary. Run the read-only checks above; continue only when they pass and your PengVIn build runs the game. Fedora package availability also depends on the release and enabled repositories.

## 4. Get the Android tools and your Google Play image

These are two different downloads. **Android SDK tools** are programs on your PC. **The system image** is the ZIP that contains the Android phone's operating system.

1. If you already have Android Studio, open **Tools → SDK Manager**. Otherwise, use Google's Linux setup instructions to install Android Studio. In SDK Manager, note the **Android SDK Location**. Under **SDK Tools** check **Android Emulator** and **Android SDK Platform-Tools** (contains ADB). Review Google's terms and apply the installation yourself. The emulator tested was **37.3.10**. A newer version has not been validated here. [Android Studio](https://developer.android.com/studio) · [SDK Manager](https://developer.android.com/studio/intro/update)
2. Read the terms before downloading the image. Google publishes this image for SDK use. Using your own copy does not establish permission for every use inside a game. If the terms do not cover your use, stop here. [Google SDK terms](https://developer.android.com/studio/terms)
3. **Get the image.** You need exactly one file, published by Google: **[x86_64-36_r07.zip](https://dl.google.com/android/repository/sys-img/google_apis_playstore/x86_64-36_r07.zip)** (1.92 GB, Android 16 / API 36 / Google Play / x86_64 / revision 7). Click the link, or run `python3 install.py get-image` in step 6: it shows the terms, opens Google's download in your browser and checks the finished file. Save it in Downloads and **keep it zipped**. FruitBridge does not include, host or download the image itself. An extracted AVD from Android Studio, a Google APIs image without Play, a Pixel factory image or a ZIP you created yourself will not work. [Google image catalog](https://dl.google.com/android/repository/sys-img/google_apis_playstore/sys-img2-3.xml)

## 5. Verify and open the FruitBridge package

### From Browse

Once FruitBridge is listed, open **Mods → Browse**, install **FruitBridge** with its VISE and FruitBridge Supervisor dependencies, then close the launcher. Check that all three are present in Mods.

Open a terminal and run this block. On success continue at step 6. The archive instructions below are only for the standalone package.

```bash
cd "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge-supervisor/setup" && python3 install.py verify
```

### Standalone archive

In your file manager, put **FruitBridge-PengVIn-0.1.7-review.tar.gz** and its matching **SHA256SUMS** together in an empty folder. This is the mod archive; you **will** extract this one. Right-click an empty spot in that folder and choose the option to open a terminal there. On KDE Dolphin you can also press **F4** to open a terminal panel in the current folder. Use Bash as in step 1.

Run this in the folder containing **both files**. It checks that the archive matches the maintainer's checksum.

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Continue only if the installable archive name is followed by **OK**. If a file is missing, check the folder and names. If verification fails, get a matching, intact pair from the maintainer. Do not install that copy.

Use the file manager's extract action on the **FruitBridge .tar.gz**. Open the extracted folder that contains **install.py**, **mod**, **supervisor** and **runtime** together. Open a terminal **in that folder** as above. Keep this terminal open through step 8. Run the following to verify the extracted files. Success is silent and returns you to the prompt. If Python says it cannot find install.py, open the correct folder; if it reports a checksum mismatch, extract the verified archive again into a new empty folder.

```bash
python3 install.py verify
```

## 6. Prepare the Android helper

A Python virtual environment is a private folder for the mod's helper programs. It does not replace Linux's Python. In the **install.py terminal**, run the following. Success normally prints nothing. If Python reports that venv or pip is missing, install the venv/pip support for Python 3.14 through your distribution and repeat.

```bash
python3.14 -m venv "$HOME/.local/share/fruitbridge-tools-venv"
```

Next, in the same terminal, request the four helper packages. Read each source and license link. Type **ACCEPT** and press Enter for each file you choose to download. An accepted file should show **Verified:** or **Already verified:**. Enter alone skips a file. All four are needed for this setup. If a download fails, check your connection and retry; stop if a checksum still fails.

```bash
python3 install.py fetch-virtual-wheels
```

Install those verified files into the helper environment. This command looks only in the local download cache. Expect `Successfully installed` or `Requirement already satisfied`. If it says no matching distribution was found, check that you used Python 3.14 on x86_64 and accepted all four downloads.

```bash
"$HOME/.local/share/fruitbridge-tools-venv/bin/python" -m pip install --no-index   --find-links "${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/downloads/cp314-linux-x86_64"   grpcio==1.86.1 grpcio-tools==1.86.1 protobuf==7.37.1 typing-extensions==4.16.0
```

If you have not downloaded the Android image yet, this opens Google's official download and verifies the file:

```bash
python3 install.py get-image
```

## 7. Choose your Android ZIP

If you already have a prepared android36-play-r7 profile, keep it and skip to step 8.

In the same terminal, run the following block. At **Android SDK Location:** paste the full folder path from SDK Manager (starts with `/`, no quotation marks) and press Enter. The block saves that location in this terminal only and checks for the emulator, ADB and the controller schema. Expect an emulator version, an Android Debug Bridge version and **Schema OK**. If any is missing, return to SDK Manager, check the tools and re-enter the SDK folder. Do not select the ZIP as the SDK location.

```bash
read -r -p "Android SDK Location: " fb_sdk
```

Now check the three files using that folder.

```bash
"$fb_sdk/emulator/emulator" -version
"$fb_sdk/platform-tools/adb" version
if [[ -r "$fb_sdk/emulator/lib/emulator_controller.proto" ]]; then echo "Schema OK"; else echo "Missing schema"; fi
```

Now start the importer in that same terminal. It uses **x86_64-36_r07.zip** from your Downloads folder automatically; if the file is elsewhere, a window opens so you can select it. The importer reads the file locally and checks its size (1,924,689,206 bytes), SHA256, Android version, architecture, Play tag, revision and partitions. It then prepares fresh storage. Wait for **Profile prepared** before continuing.

```bash
python3 install.py import-rom --android-sdk "$fb_sdk" --python "$HOME/.local/share/fruitbridge-tools-venv/bin/python"
```

**Only if the file picker fails:** in the same terminal use the block below instead. At the prompt, paste the full path to the ZIP, including its filename, without quotes. In Dolphin you can select the ZIP and use its copy-location action. Expect the same **Profile prepared** message. If a new terminal was opened, repeat the SDK location check first. If the image is rejected, compare it with step 4. If the profile already exists, reuse it in step 8; keep its data.

```bash
read -r -p "ZIP: " fb_rom
```

Then run the importer with the selected path.

```bash
python3 install.py import-rom --rom "$fb_rom" --android-sdk "$fb_sdk" --python "$HOME/.local/share/fruitbridge-tools-venv/bin/python"
```

## 8. Install FruitBridge and try it in the game

With the game and launcher closed, run this command in the setup folder opened in step 5. The standalone package installs both mods and the tools. If you installed both mods through Browse, this only configures the tools and Android profile. For both Android modes, omit `--skip-physical` and follow the Physical Android section.

```bash
python3 install.py install --skip-physical --virtual-lab "${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/virtual/android36-play-r7"
```

Expect **Setup complete. Enable FruitBridge, FruitBridge Supervisor and VISE. Launch PengVIn normally.** If it reports an existing installation, stop and read the rollback section below. If it reports missing tools or that VISE is not installed, fix the named requirement and retry.

1. Open PengVIn's launcher and enable **FruitBridge**, **FruitBridge Supervisor** and **VISE** in Mods.
2. Start the game from the normal launcher. The supervisor uses PengVIn's program helper with network permission for Android.
3. Load a playable scene and open the character's phone using your usual game control. Open **FruitBridge**, highlight **Virtual Android** with the arrow keys or D-pad, and confirm with **Enter** or the bottom face button. **Starting Virtual Android** / **Waiting for first frame** can appear during the first boot.
4. When Android appears on the 3D handset, press **8 on the top number row** to enable the touch cursor. Move the mouse and left-click a harmless Android icon. If the app opens, both the picture and touch work. Press **8** again to release the cursor; **Tab** or **D-pad up** returns to the FruitBridge mode menu. You can stop here without signing in to Google.

## Physical Android: use your own phone

This mode shows the **live screen of your USB-connected Android phone** inside the in-game phone. Tapping an app on the in-game handset opens it on your real phone. Your accounts, apps, files and changes stay on that device. Keep this in mind when sharing your screen. Physical-only mode needs no ROM, Google Play installation on the PC, KVM or emulator.

1. **Install the USB tools.** For a fresh install, close PengVIn and open a terminal in the `install.py` folder from step 5. For **physical only**, run `python3 install.py install`. For **both modes**, prepare the virtual profile first and use the step 8 command without `--skip-physical`. When offered scrcpy 5.1, review the source and type `DOWNLOAD` if you agree. The installer verifies the archive and installs the tools for your user. If you already installed virtual-only mode, follow this guide's uninstall instructions before reinstalling both modes; keep your Android profile.
2. **Authorize your phone.** Enable Developer options in Android Settings (on many phones, tap **Build number** seven times). Enable **USB debugging** in Developer options. Unlock your phone, connect a data-capable USB cable and accept **Allow USB debugging** if you recognize the PC.
3. **Select the device.** Run the block below in a Bash terminal. The first command lists USB devices through an existing compatible local ADB server or a temporary FruitBridge server after you press Enter. You can leave the phone connected before opening FruitBridge. Find your phone's row with status `device` and a `usb:` field. When prompted, paste only the identifier in the first column of that row and press Enter. The remaining commands save the selection in a private per-user file. If you see `unauthorized`, cancel with Ctrl+C, unlock the phone and accept the prompt. If no USB row appears, check the cable and port before retrying.

```bash
python3 "${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/runtime/poc/pengvin/private_adb.py"
read -rp 'USB serial: ' serial
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/fruitbridge"
(umask 077 && mkdir -p "$cfg" && printf '%s\n' "$serial" > "$cfg/usb-serial")
```

**USB audio:** on Android 11 or newer, FruitBridge forwards audio with scrcpy’s whole-output capture. The PC plays the phone’s audio and local handset playback is redirected during capture. Music can continue when the phone is stowed. Android may restrict capture of particular apps or calls. The phone supplies its own microphone.

4. **Open your phone in the in-game phone.** Enable FruitBridge, FruitBridge Supervisor and VISE, launch PengVIn normally and choose **the in-game phone → FruitBridge → Physical Android**. Press **8** on the top number row, click Settings and check that it opens on your real phone too. Press **8** again to release the cursor.

## Optional: access Android through ADB

Virtual Android starts a separate ADB server on a private loopback port. Physical Android first checks for an existing compatible local ADB server and reuses it, including when the phone is already attached. If none is available, FruitBridge starts its own USB server. The USB detection command uses the same rules. FruitBridge closes only servers it starts; an external server keeps running.

For advanced troubleshooting while FruitBridge is running, open Android in the in-game phone, then open a Linux terminal and run:

```bash
ps -u "$(id -un)" -o pid,args | grep '[a]db -L tcp:.*nodaemon server'
```

Find the FruitBridge process whose path contains `fruitbridge-pengvin/runtime/build/pengvin`. For Virtual Android the path contains `virtual-lab`; for Physical Android it contains `scrcpy-linux-x86_64-v5.1`. Copy the number after `-L tcp:`. The number changes between sessions. If there is no matching server, open the selected Android provider first. If several match, identify the correct provider before continuing.

For **Virtual Android**, run the following block in the same terminal. Paste the port when prompted. It should list `emulator-5584` as a device. The last command checks whether Android has completed booting and should print `1`.

```bash
read -rp 'FruitBridge ADB port: ' fb_adb_port
fb_adb="${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/runtime/build/pengvin/virtual-lab/sdk/platform-tools/adb"
"$fb_adb" -H 127.0.0.1 -P "$fb_adb_port" devices -l
"$fb_adb" -H 127.0.0.1 -P "$fb_adb_port" -s emulator-5584 shell getprop sys.boot_completed
```

For **Physical Android**, use the ADB executable from scrcpy instead. If the supervisor log says it reused an existing compatible server, use that server's port (normally 5037); it may not appear in the private-process listing above.

```bash
read -rp 'FruitBridge ADB port: ' fb_adb_port
fb_adb="${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/runtime/build/pengvin/scrcpy-linux-x86_64-v5.1/adb"
"$fb_adb" -H 127.0.0.1 -P "$fb_adb_port" devices -l
```

Use the serial of your own authorized phone for any further ADB command. If an incompatible ADB server holds the USB device, close or release that application's device before reconnecting. Use these commands only while the matching FruitBridge server is running. FruitBridge stops its own server when the provider ends. Avoid running `adb kill-server` against the system ADB server or exposing the port to the network.

## If something goes wrong

### The game stutters or slows down

The most common cause I found is the graphics card running out of video memory. The game can fill it almost completely, and other programs use it too. Try this in order:

1. **Close your web browser**, above all with many tabs open, and any other app that uses the graphics card, such as chat apps, video players or launchers.
2. Lower **Texture detail** one step in the game's graphics settings.
3. Return to Physical Android, or close the game and start it again without opening Virtual Android, to see whether Android makes a difference.

**Which card Android uses:** with an AMD card and an AMD processor with integrated graphics, such as most Ryzen 7000 and later desktop models, Virtual Android runs on the integrated graphics and leaves the card's memory to the game. Otherwise it shares the game's card, uses about 150 to 250 MB of its memory, and shows a notice while it starts. If your processor has integrated graphics but you see the notice, check that they are enabled in the BIOS.

### Supervisor reports "Network is unreachable"

In PengVIn, open **Mods** and ensure FruitBridge, FruitBridge Supervisor and VISE are enabled. If the supervisor log still reports that network access is unavailable, use **Choose folder** (or **Change folder**) to explicitly select the mod directory shown in step 2, then launch again. The tested command-line equivalent, for a standard install, is:

```bash
"${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/current/pengvin" run --set "title.mods=${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods"
```

This selects the existing mod directory for the run. It does not change the title's network isolation. Use the graphical launcher normally once the folder is configured.

### Gboard only shows a toolbar when you tap a text field

Virtual Android can detect a physical keyboard. If a small toolbar appears instead of the keys, change these settings **inside Virtual Android**:

1. Open **Settings → System → Keyboard → On-screen keyboard → Gboard → Physical keyboard**. You can also open Gboard settings from the gear on its toolbar, if visible.
2. Turn off **Show physical keyboard toolbar**. The label can vary with the Gboard version.
3. If the keys still do not appear, go back to **Settings → System → Keyboard → Physical keyboard** and turn on **Show on-screen keyboard**. This second setting belongs to Android.
4. Return to an app and tap a text field again. The full touch keyboard should appear.


| Symptom | What to do |
|---|---|
| The installer cannot find PengVIn or VISE | Compare the folder and manifest versions in step 2. Close all PengVIn windows before installing. |
| Android waits forever or the phone is blank | Enable all three mods, check KVM and the SDK tools, allow the first boot to finish and make sure another emulator is not using ports 5584/5585 or 8566. Close only a competing instance you recognize. |
| Android appears but clicks affect the game | Focus the game window, wait for a live Android frame and toggle the cursor with the top-row **8**. |
| The image is rejected | Obtain the original revision 7 ZIP. Renaming, unpacking or recompressing another image cannot make it compatible. |
| No microphone in Virtual Android | Select the correct PC recording input in FruitBridge’s Microphone menu, return to Android and use the microphone hotkey. Allow microphone permission in the Android app. Check the supervisor log for route errors. |
| Fluxer microphone cuts out | In Fluxer web, open **Voice & video → Voice processing → Direct input**. This was confirmed to keep microphone audio continuous. Keep Chrome in the foreground inside Android; you can stow the in-game phone and keep the call running. Switching to another Android app can interrupt Chrome microphone capture. [Fluxer voice settings](https://fluxer.com/help/noise-suppression). |
| Calls sound poor in the native Fluxer app | Its emulator-specific 8 kHz audio path can reduce quality. Use the confirmed web configuration. |
| Spotify rejects sign-in in Virtual Android | The native app did not work on the emulator profiles tested. Open Chrome **inside Android** and use the [Spotify web player](https://open.spotify.com/). This worked in the owner’s tests. |

### Configure FruitBridge hotkeys

Open the game's **Settings → PengVIn → Mods → FruitBridge** and select the action you want to reassign. When prompted, press a key combination or controller buttons. Esc cancels the capture. Backspace or Delete removes the binding. Reassign volume, previous/play-pause/next, the virtual microphone, touch cursor, screen rotation, large window and mode menu. The in-phone controls show the defaults. Keyboard chords assigned to FruitBridge are intercepted while the corresponding Android action is available; otherwise they remain available to the game. Opening the game pause menu releases the handset input and suspends its video until play resumes. Standard phone menu navigation uses the normal arrow keys, D-pad and confirm button.

In Virtual Android, **9** on the top number row rotates the Android screen and **F12** opens the large window with your keyboard, mouse and controller. Press **F12** again, or hold both sticks for 4 seconds, to leave it. The 3D phone turns sideways with landscape apps; **Turn the 3D phone for landscape apps** in the same menu switches that off and uses a small floating window.

**Screen brightness.** In the game, open **Settings → PengVIn → Mods → FruitBridge** and change **Android screen brightness (%)**. The default is 75%, adjustable from 35% to 100% in 5% steps. The setting is saved and applies to the image of either Android provider.

**Logs and help.** In the file manager open the PengVIn folder from step 2, then `mods/.pengvin/logs`. Show hidden folders if needed. Open `fruitbridge.log` and `vise.log` in a text editor. Alternatively run this in any terminal after reproducing the issue. It prints the last 30 lines of each log. If a file is missing, check the data folder, mod enablement and whether you actually launched the game.

```bash
logdir="${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/.pengvin/logs"
tail -n 30 "$logdir/fruitbridge.log" "$logdir/vise.log"
```

For startup errors, also inspect the latest `session-*.log` under `PengVIn/mods/.pengvin/data/fruitbridge-supervisor`.

Include your FruitBridge and PengVIn versions, VISE version, distribution, GPU/driver, Android image revision, step number and exact error. Say what you expected and what happened. Share only the few relevant lines after removing private paths, device IDs, names and tokens. Never attach your ROM, game files, Google credentials or guest disk. The installer does not collect Google credentials; Android can retain account sessions in its own data. [Bug report template](https://github.com/f-taj/FruitBridge/issues/new/choose) · [Privacy](PRIVACY.md)

**Backups and rollback.** Before replacing an installation, close the game and back up important data. The guest is under `fruitbridge-pengvin/virtual/android36-play-r7` in your user data folder. Keep this backup private. An unmanaged existing installation requires an explicit decision to rerun the step 8 command with `--replace-existing`; the installer keeps backups under `fruitbridge-pengvin/previous-…`. For an already managed install, uninstall before installing a different version. To uninstall, close PengVIn, open a terminal in the extracted **install.py** folder and run the command below. Expect **Uninstalled.** The installer restores previous entries where available and keeps your guest data. If it fails, keep the backups and report the error before changing files.

```bash
python3 install.py uninstall
```

**Downloads and compatibility.** Obtain the installer, source archive and checksums from [GitHub Releases](https://github.com/f-taj/FruitBridge/releases). Step 2 identifies the PengVIn builds used for testing. Other builds require separate validation. Other Linux distributions also require independent testing.
