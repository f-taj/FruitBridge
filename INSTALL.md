# Install FruitBridge on Linux

[Español](INSTALL.es.md) · [What FruitBridge does](https://github.com/f-taj/FruitBridge/blob/main/README.md)

FruitBridge 0.3.0 puts Android on the 3D phone in PengVIn. You can set up **Virtual Android**, which runs on your PC, **your own phone over USB or Wi-Fi**, or both.

- [1. Check your PC](#1-check-your-pc)
- [2. Install the mod](#2-install-the-mod)
- [3. Set up Virtual Android](#3-set-up-virtual-android)
- [4. Set up your own phone](#4-set-up-your-own-phone)
- [5. Try it in the game](#5-try-it-in-the-game)
- [Update from 0.1](#update-from-01) · [Remove it](#remove-it) · [If something goes wrong](#if-something-goes-wrong)

## 1. Check your PC

You need Linux x86_64, and PengVIn with a game that already starts and plays. In PengVIn's **Mods** page, **VISE** must be installed and turned on.

Open a terminal and paste this:

```bash
uname -m
[ -r /dev/kvm ] && [ -w /dev/kvm ] && echo "KVM OK" || echo "KVM is missing"
for tool in ffmpeg pactl parec pacat curl unzip; do command -v $tool >/dev/null || echo "Missing: $tool"; done
command -v wl-copy >/dev/null || command -v xclip >/dev/null || echo "Missing: wl-clipboard (or xclip on X11)"
```

You want to see `x86_64` and `KVM OK`, and nothing missing.

- **KVM is missing:** turn on virtualization in the BIOS (AMD calls it SVM, Intel VT-x). If it is on already, your distribution's guide says how to let your user use `/dev/kvm`. Only Virtual Android needs it.
- **A tool is missing:** install it with your distribution's software manager. On Fedora and Nobara:

  ```bash
  sudo dnf install /usr/bin/ffmpeg /usr/bin/pactl /usr/bin/parec /usr/bin/pacat unzip wl-clipboard
  ```

Virtual Android also needs about 16 GB of free space and 3 GB of free memory.

I only tested this on Nobara. Other distributions should work if the check above passes, but I have not tried them.

## 2. Install the mod

Close the game and PengVIn first. Then choose one way.

**From PengVIn:** open **Mods → Browse**, install **FruitBridge** and turn it on. Check that it says version 0.3.0. If it still shows an older one, use the download below.

**From the download:** get `FruitBridge-PengVIn-0.3.0.tar.gz` and `SHA256SUMS` from the [releases page](https://github.com/f-taj/FruitBridge/releases/latest) into the same folder. Open a terminal in that folder and type:

```bash
sha256sum -c SHA256SUMS
tar -xzf FruitBridge-PengVIn-0.3.0.tar.gz
./FruitBridge-PengVIn-0.3.0/install.sh
```

The first line must answer `OK`. Then turn on **FruitBridge** and **VISE** in PengVIn's **Mods** page.

## 3. Set up Virtual Android

You do this once. In a terminal:

```bash
"${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge/setup-android.sh"
```

It asks you to read and accept [Google's terms](https://developer.android.com/studio/terms). Then it downloads Google's emulator, its tools and Android 16 with Google Play (2.3 GB), checks that they are Google's files and unpacks them. If the download stops, run the same command again: it goes on from there.

It also asks before it gets [scrcpy](https://github.com/Genymobile/scrcpy) 5.1. Answer yes: Virtual Android's sound has less delay with it, and a USB phone needs it.

Everything goes into `~/.local/share/fruitbridge`. You do not need Android Studio or Python.

If you have the three zip files already, give their folder: `setup-android.sh ~/Downloads`. Their names are `platform-tools_r37.0.3-linux.zip`, `emulator-linux_x64-16970787.zip` and `x86_64-36_r07.zip`.

## 4. Set up your own phone

Skip this if you only want Virtual Android.

1. If you did not run step 3, get scrcpy's tools:

   ```bash
   "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge/setup-usb.sh"
   ```

2. On the phone, open **Settings → About phone** and tap **Build number** seven times. Then turn on **USB debugging** in **Developer options**.
3. Connect the phone with a USB cable, unlock it, and accept **Allow USB debugging**.

### Without a cable

This needs Android 11 or newer, and the phone and the PC on the same network. Use your home network, not a public one.

1. Do steps 1 and 2 above, but turn on **Wireless debugging** instead of USB debugging, and allow it on your network.
2. In the game, take out the phone, open **FruitBridge** and choose **Physical Android**. On **Waiting for your phone**, press **Enter**.
3. On your phone, tap the words **Wireless debugging**, then **Pair device with pairing code**. Leave that window open.
4. Type its six digits in the game, with the number keys. With a controller, D-pad down changes the digit and A takes it. The picture comes a few seconds later.

You pair only once. After that, turn on **Wireless debugging** and choose **Physical Android**. Android turns it off by itself when you restart the phone or change networks.

### Waydroid

[Waydroid](https://waydro.id) works as your own phone too. Tried with Waydroid 1.6.3 and its Android 13, without root. You need the tools of step 1, and this once:

```bash
mkdir -p ~/.local/share/fruitbridge
echo "192.168.240.112:5555" >> ~/.local/share/fruitbridge/wireless
```

That is Waydroid's usual address. `waydroid status` shows yours. Then start Waydroid, choose **Physical Android** in the game, and on Waydroid's screen tick **Always allow from this computer** and press **Allow**. Without the tick it asks again each time Waydroid starts.

It looks like a tablet at first. This gives it the shape of a phone, from its next start on:

```bash
waydroid prop set persist.waydroid.width 576
waydroid prop set persist.waydroid.height 1024
waydroid session stop
```

If the sound is low, turn it up with key **4**. To use a phone on Wi-Fi again, close Waydroid.

### Good to know

FruitBridge uses the one phone that is connected, and a cable goes before Wi-Fi. If you have two on USB, unplug the other one. The sound goes to the PC on Android 11 or newer, and the phone itself is silent meanwhile.

What you touch in the game happens on your real phone. Keep that in mind when you share your screen.

## 5. Try it in the game

1. Start PengVIn as usual and load your game.
2. Take out the character's phone, open **FruitBridge** and choose **Virtual Android** or **Physical Android**.
3. The first start of Virtual Android takes about a minute, later ones about 20 seconds.
4. Press **8** above the letters. Move the mouse and click an app. Press **8** again to give the mouse back to the game.
5. **Tab** or **D-pad up** goes back to FruitBridge's menu, where all the keys are listed.

You do not need a Google account to check that it works.

**Video calls:** the front camera shows your character only while the phone is open. The back camera shares your game and goes on when you put the phone away. [More about the cameras](https://github.com/f-taj/FruitBridge/blob/main/README.md#cameras-in-video-calls).

**Change the keys:** pause menu → **PengVIn → Mods → FruitBridge**. Choose an action and press the new key, or a button of your controller. The cards show the one that you chose. Backspace or Delete leaves it without one.

**Notifications and calls:** while the phone is put away, they show as cards. **Page Up** opens the notification or answers the call, **Page Down** declines the call. To turn the cards off, write the line `Notifications=0` in `~/.local/share/fruitbridge/FruitBridge.ini` (make the file if it is not there).

## Update from 0.1

Install 0.3.0 as in step 2 and then run step 3. Your old files are only read:

- From the download, `install.sh` puts 0.1 and FruitBridge Supervisor in `~/.local/share/fruitbridge/previous`. To go back, close PengVIn and run `./install.sh undo` from the extracted folder.
- From **Browse**, turn off **FruitBridge Supervisor** and remove it. 0.3.0 does not need it, and it does nothing on its own.
- `setup-android.sh` uses the Android tools that you have, without downloading them again. It asks whether to **copy your Android** with its apps and accounts. Say yes to keep them. The old one stays as it is, so the copy needs as much free space as it takes.
- Keys that you changed in 0.1 stay changed.

When you are happy with 0.3.0, you can delete `~/.local/share/fruitbridge-pengvin` and `~/.local/share/fruitbridge/previous` to free their space. The first one holds your old Android, with its apps and accounts, so be sure that you copied it.

## Remove it

Remove FruitBridge in PengVIn's **Mods** page. Virtual Android with its apps and accounts stays in `~/.local/share/fruitbridge`. Delete that folder too if you do not want them any more. This cannot be undone.

## If something goes wrong

### The game stutters or slows down

Most often the graphics card has run out of memory. The game can fill it almost completely, and other programs use it too. Try this in order:

1. **Close your web browser** and any other app that uses the graphics card.
2. Lower **Texture detail** one step in the game's graphics settings.
3. Start the game again without opening Virtual Android, to see whether Android makes a difference.

With an AMD card and an AMD processor with integrated graphics, such as most Ryzen 7000 and later desktop models, Virtual Android runs on the integrated graphics and leaves the card's memory to the game. Check that they are turned on in the BIOS. Otherwise it shares the game's card and uses about 150 to 250 MB of its memory.

### Only a toolbar appears when you tap a text field

Virtual Android sees a physical keyboard. Inside Android, open **Settings → System → Keyboard → On-screen keyboard → Gboard → Physical keyboard** and turn off **Show physical keyboard toolbar**. If the keys still do not appear, turn on **Show on-screen keyboard** in **Settings → System → Keyboard → Physical keyboard**.

### Other problems

| What you see | What to do |
|---|---|
| FruitBridge is not on the in-game phone | Turn on FruitBridge and VISE in PengVIn's Mods page, and start the game again |
| **Setup required** | Run step 3 for Virtual Android, or step 4 for your own phone |
| Android never starts | Check KVM as in step 1. Close other Android emulators. The end of `~/.local/share/fruitbridge/home/emulator.log` often says why |
| The cameras show nothing | FFmpeg needs `libx264` or a working `libopenh264`. `setup-android.sh` says so when both are missing. On Fedora, turn on [RPM Fusion](https://rpmfusion.org/Configuration) and run `sudo dnf swap ffmpeg-free ffmpeg --allowerasing` |
| **Waiting for your phone** | Unlock it and accept USB debugging. Try another cable or port. On Wi-Fi, check that **Wireless debugging** is still on |
| **No phone found** while pairing | Keep the window with the code open on the phone. Both must be on the same network. Guest networks, a VPN or a firewall can keep them apart |
| **Not accepted** while pairing | Close the window with the code on the phone, open it again and type the new one |
| Clicks go to the game | Press **8** above the letters, not on the number pad |
| No microphone | Choose it under **Microphone** in FruitBridge's menu, press **F5** and allow the microphone in the Android app |
| The call sounds bad | Use Fluxer in Chrome inside Android, not its app |
| Minecraft or another game is slow or odd | Turn off **Vulkan for Android games** in the mod's settings, if you turned it on, and start PengVIn again |
| Android should use the main graphics card | Start PengVIn with `FRUITBRIDGE_ANDROID_GPU=main` |

**Logs.** This prints the end of both:

```bash
tail -n 30 "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/.pengvin/logs/"{fruitbridge,vise}.log
```

If you open an [issue](https://github.com/f-taj/FruitBridge/issues/new/choose), say your FruitBridge, PengVIn and VISE versions, your distribution and graphics card, and what you did last. Look at the lines before you share them and take out names and private folders. Never share Android's files or your account.
