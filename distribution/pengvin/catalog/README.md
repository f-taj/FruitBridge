# FruitBridge

Use your own Android phone or persistent Virtual Android inside the 3D in-game phone.

## First-time setup required

Installing FruitBridge in Browse also installs and enables VISE and FruitBridge Supervisor. You still need to prepare Android once before using FruitBridge in the game. If it is already set up, update both FruitBridge components and reuse the existing Android profile and tools.

1. Install FruitBridge from Browse and check that **FruitBridge**, **FruitBridge Supervisor** and **VISE** appear in Installed.
2. Close the game and launcher. Open Konsole (or Terminal) and paste this command:

```bash
cd "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge-supervisor/setup" && python3 install.py verify
```

If it returns without errors, open the matching full guide in that folder. Use [English](https://github.com/f-taj/FruitBridge/blob/main/INSTALL.md) or [Español](https://github.com/f-taj/FruitBridge/blob/main/INSTALL.es.md). The local guides are INSTALL.md and INSTALL.es.md. You can also open the setup folder in a file manager by pasting its path into the address bar. Keep the terminal in this folder.

### Choose your Android mode

- **Physical Android:** install Python 3.11+, FFmpeg and the PulseAudio-compatible tools from your distribution. Run `python3 install.py install` in the setup terminal. Review the scrcpy download prompt and type DOWNLOAD if you agree. Enable USB debugging on your phone, connect a data cable, accept the authorization prompt, and follow the Physical Android section in the guide to save the USB device selection.
- **Virtual Android:** follow the guide's KVM, PipeWire, Android SDK and Python steps. Obtain the compatible Android system image specified in the guide yourself. Import it using the local file picker, then run the step 8 setup command with the prepared profile. Keep the ZIP compressed. The image and SDK tools are separate downloads.
- **Both:** follow the Virtual Android setup and omit `--skip-physical` from step 8. Configure USB as described in the guide.

### Play

After setup, start PengVIn normally with all three mods enabled. Open the in-game phone, choose FruitBridge and select Physical Android or Virtual Android. Press 8 for touch. Physical Android forwards USB audio to the PC (Android 11+). With the game focused and an Android provider active, keys 3 and 4 control volume, 5 goes to the previous track, 6 toggles playback and 7 goes to the next track, even with the handset put away. 9 rotates Virtual Android and F12 opens or closes its large window. The 3D phone turns sideways with landscape apps, a rotation adapted from Pocket-iOS by FaZeBuns. Virtual Android's cameras need an FFmpeg with libx264 or libopenh264. Rebind the actions, and adjust Android screen brightness, in Settings → PengVIn → Mods → FruitBridge.

In Virtual Android, press **9** to rotate the screen and **F12** for a large window that sends your keyboard, mouse and controller to Android. Leave it with **F12**, or hold both sticks for 4 seconds. Apps that open the front camera see your character, and the rear camera shows the game. The cameras are meant mainly for video calls and are still very experimental. **F5** toggles the microphone.

FruitBridge is experimental. For Fluxer calls, use Fluxer in Chrome inside Android, because its app sounds bad on emulators. See [what does not work yet](https://github.com/f-taj/FruitBridge#what-does-not-work-yet).

If the game stutters or slows down, it is probably running out of video memory. Close your web browser and other apps that use the graphics card, then try a lower Texture detail.

If Android does not start, check the setup, device authorization and enabled mods.

If you already have a managed standalone installation, uninstall it with its installer before switching to Browse. Keep your Android profile. To remove the catalog version, run the setup uninstaller first, then remove the mods in Browse. Your Android userdata remains on disk.
