# FruitBridge

Use your own Android phone or persistent Virtual Android inside the 3D iFruit handset.

## First-time setup required

Installing FruitBridge in Browse also installs and enables VISE and FruitBridge Supervisor. You still need to prepare Android once before using FruitBridge in the game.

1. Install FruitBridge from Browse and check that **FruitBridge**, **FruitBridge Supervisor** and **VISE** appear in Installed.
2. Close the game and launcher. Open Konsole (or Terminal) and paste this command:

```bash
cd "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge-supervisor/setup" && python3 install.py verify
```

If it returns without errors, open the matching full guide in that folder. Use [English](https://github.com/f-taj/FruitBridge/blob/v0.1.2/INSTALL.md) or [Español](https://github.com/f-taj/FruitBridge/blob/v0.1.2/INSTALL.es.md). The local guides are INSTALL.md and INSTALL.es.md. You can also open the setup folder in a file manager by pasting its path into the address bar. Keep the terminal in this folder.

### Choose your Android mode

- **Physical Android:** install Python 3.11+, FFmpeg and the PulseAudio-compatible tools from your distribution. Run `python3 install.py install` in the setup terminal. Review the scrcpy download prompt and type DOWNLOAD if you agree. Enable USB debugging on your phone, connect a data cable, accept the authorization prompt, and follow the Physical Android section in the guide to save the USB device selection.
- **Virtual Android:** follow the guide's KVM, Android SDK and Python steps. Obtain the original Android 16 API 36 Google Play x86_64 revision 7 ZIP yourself. Import it using the local file picker, then run the step 8 setup command with the prepared profile. Keep the ZIP compressed. The image and SDK tools are separate downloads.
- **Both:** follow the Virtual Android setup and omit `--skip-physical` from step 8. Configure USB as described in the guide.

### Play

After setup, start PengVIn normally with all three mods enabled. Open iFruit, choose FruitBridge and select Physical Android or Virtual Android. Press 8 for touch. With the game focused and an Android provider active, keys 3 and 4 control volume, 5 goes to the previous track, 6 toggles playback and 7 goes to the next track, even with the handset put away.

If Android does not start, check the setup, device authorization and enabled mods. The old FruitBridge desktop entry is unnecessary in 0.1.2.

**Upgrading from 0.1.1:** uninstall the older standalone mod with its original installer before installing the catalog version. Keep the Android profile; the setup guide explains how to reuse it. For removing the catalog version, run the setup uninstaller first, then remove the mods in Browse. Your Android userdata remains on disk.
