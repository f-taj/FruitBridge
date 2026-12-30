# FruitBridge

## 0.3.2 for Windows (experimental)

The fixes of Linux 0.3.2, for Windows ports with VISE:

- FruitBridge no longer waits for a phone on Wi-Fi that is out of reach when it closes.
- Over Wi-Fi, FruitBridge uses only phones that you paired in the game, or whose address you wrote down. **If you paired your phone with ADB yourself, pair it once in the game.**
- **Page Up** opens a notification for 8 seconds, about as long as its card shows, instead of 12. One that arrives while the phone is out no longer keeps the key.
- Pressing **Page Up** again while a notification opens does nothing.
- Backspace no longer changes the pairing code while it is being checked.
- An error inside FruitBridge's plugin is written to VISE's log, and the plugin goes on where it can.
- The license text of Noto Sans is included.

## 0.3.2 for Linux (PengVIn)

Small fixes, most of them suggested by gw1337 in the review of the mod catalog. Thank you!

- FruitBridge has its icon in PengVIn's list of mods.
- FruitBridge no longer waits for a phone on Wi-Fi that is out of reach when it closes.
- Over Wi-Fi, FruitBridge uses only phones that you paired in the game, or whose address you wrote down. Before, it could take another phone that the same ADB had connected. **If you paired your phone with ADB yourself, pair it once in the game.**
- **Page Up** opens a notification for 8 seconds, about as long as its card shows, instead of 12. One that arrives while the phone is out no longer keeps the key.
- Pressing **Page Up** again while a notification opens does nothing.
- Backspace no longer changes the pairing code while it is being checked.
- An internal fault in FruitBridge is written to the log and no longer closes the game.
- The license text of Noto Sans is included.

Newer versions of PengVIn turn the phone with **R** only while their setting **Phone Extras** is on, and it is off at first. Key **9** turns the phone and Android without it.

## 0.3.1 for Windows (experimental)

What Linux 0.3.0 and 0.3.1 brought, for Windows ports with VISE:

- New: **your own phone over Wi-Fi**, with a pairing code that you type once in the game. A cable is still used first. Not tried with a real phone on Windows yet.
- New: **notifications and calls as cards**, for Virtual Android and for your own phone, with a picture of the key. **Page Up** opens or answers, **Page Down** declines. With a controller: **L1 (LB) + D-pad right** and **L1 + D-pad left**. The two keys can be changed in VISE's menu.
- New: the 3D phone **turns smoothly**, and the hand **holds it with the fingers** while it is on its side. Adapted from PengVIn (GPL-3.0). A setting turns the grip off.
- Fixed: in LarpCity, number keys also worked as a controller's D-pad in FruitBridge's menu.

The look of the cards comes from [vice-real-phone](https://github.com/bwcon/vice-real-phone) by bwcon, and the first version of the turn from Pocket-iOS by FaZeBuns. Thank you!

## 0.3.1 for Linux (PengVIn)

For PengVIn 0.3.3, which turns the phone sideways in your character's hand with **R** (or the right stick pressed).

- **Android turns with the phone.** Before, R turned only the phone, and Android's picture stayed on its side. Key 9 still turns Android by itself.
- Fixed: with the phone sideways, FruitBridge did not open from the phone's home screen.
- The touch cursor follows the phone when it is sideways.

An older PengVIn works as before, without that key.

Known limit: if you open FruitBridge with a controller from the home screen of a phone on its side, the phone does not turn until you put it away and take it out again. With the keyboard it turns.

## 0.3.0 for Linux (PengVIn)

- New: **your own phone without a cable.** Physical Android also works over Wi-Fi, with Android's wireless debugging (Android 11 or newer). You type the phone's pairing code once, in the game. A cable is still used first when there is one. Also asked for in [#10](https://github.com/f-taj/FruitBridge/issues/10).
- Waydroid works as your own phone too, without root: [how](INSTALL.md#waydroid).
- New: **notifications of your own phone** show as cards in the game, as those of Virtual Android do.
- New: **Page Up** takes out the phone and opens the notification that the card shows. Also while the game films an idle player.
- New: an incoming call shows a card while it rings. **Page Up** answers it, **Page Down** declines it. A call from an app is opened, and you answer it on its screen.
- The cards are new: the message, and below it a picture of the key that opens it. They show the key or the controller button that you chose, combinations too, and change with what you are using. With a PlayStation controller they show its own buttons. In **PengVIn → Mods → FruitBridge** each action takes a key and a controller button.
- Notifications that Do Not Disturb silences in Android do not show in the game.
- If a phone on Wi-Fi goes out of reach, FruitBridge notices in about 12 seconds and looks for it again.
- A sign that the microphone is on always shows, also over FruitBridge's menu.
- An app that updates a notification quietly, such as one that shows progress, no longer makes a new card each time.
- 12 hotkeys that you can change, instead of 10.
- Smoother video calls: the game no longer stutters while an app uses a camera, and Android gets up to 30 pictures a second from it instead of about 16. A web page in Virtual Android's Chrome still gets 16, a limit of the emulator's camera.

The idea of keys for notifications and incoming calls, and the look of the cards, come from [vice-real-phone](https://github.com/bwcon/vice-real-phone) by bwcon. Thank you!

## 0.2.2 for Linux (PengVIn)

- New: **Microphone** in FruitBridge's menu lets you choose which one to use, as in 0.1.7. The choice is kept.
- Removed: **Call me**. Calls and texts from other mods still arrive.

From gw1337's review, thank you again:

- Fixed: when a USB phone was unplugged while the game's phone was put away, keys 3 to 7 stayed Android's.
- Fixed: the first text copied in Virtual Android after each start did not reach the PC.
- Changed: what you copy in Virtual Android reaches the PC's clipboard only while Android is shown in the game, as with a USB phone.
- The guides say how to turn off Android's notifications in the game.

## 0.2.1 for Linux (PengVIn)

Two faults of 0.2.0, found by gw1337 while reviewing it. Thank you!

- Fixed: the cameras did not work where FFmpeg comes without `libx264`, as on a stock Fedora. `libopenh264` is used there again, as in 0.1.7. If FFmpeg has neither, the setup and the log say so.
- Fixed: after choosing an Android that was not set up or not connected, the volume and playback keys (3 to 7) were kept from the game until it was closed. The same happened with the microphone key (F5). They are now Android's only while it runs.

## 0.2.0 for Linux (PengVIn)

Written again to share its code with the Windows version. Both look and work nearly the same.

- One mod instead of two. FruitBridge Supervisor, Python and Android Studio are not needed any more. `setup-android.sh` gets Google's files after you accept Google's terms, or uses those of 0.1 again, and offers to copy your Android with its apps and accounts.
- New: copy and paste between the PC and Android.
- New: a USB phone has the large window too, with your PC's keyboard, mouse and controller.
- New: Android's notifications show in the game while the phone is put away.
- New: calls and texts from other mods reach Virtual Android. "Call me" in the menu asks for a call.
- Cameras in video calls: the front camera shows your character only while the phone is open. When you put it away, people see a plain picture. The back camera shares the game's screen and goes on when you put the phone away.
- New: while an app uses a camera, the mouse or the right stick looks around. While the mouse is Android's, hold its right button.
- Virtual Android's sound has less delay, which was heard most in games, and the delay no longer grows while an app plays. Apps that do not let their sound be recorded keep the longer way.
- Calls in a browser keep the microphone in the background without a setting, also when it is switched on after you left the browser.
- Minecraft and 12 other games use OpenGL: with Vulkan, opening Minecraft again could freeze all of Android. The experimental setting **Vulkan for Android games** starts the emulator in another way: Minecraft was then opened 12 times in a row without a freeze, but ran no faster. It applies when you start the game again.
- Works on a PC whose graphics driver has no Vulkan. The emulator's own software Vulkan stands in.
- The right mouse button is Back and the wheel button is Home while the touch cursor is on.
- Android powers off cleanly when the game closes, also when it crashes.
- Changed: the microphone list is gone. The input chosen in your desktop's sound settings is used.
- Changed: the notice about a shared graphics card and the switch for the cameras are gone.
- Still there: a USB phone's sound on the PC, the 3D phone that turns sideways, the car radio that goes off for Android, and 10 hotkeys that you can change.

## 0.2.2 for Windows (experimental)

The same as Linux 0.2.2:

- Less sound delay, the microphone in the background, OpenGL for Minecraft, and software Vulkan for a PC without a driver.
- A USB phone has sound on the PC, the large window, keyboard, controller and clipboard.
- **Microphone** in the menu lets you choose which one to use. "Call me" is gone.
- Landscape apps turn the 3D phone sideways, with Virtual Android and with a USB phone. Adapted from Pocket-iOS by FaZeBuns (GPL-3.0-or-later). A setting returns to the window at the side, which is also used with unknown builds of the game. Key 9 turns Android by hand, a USB phone too. The back camera turns it by itself.
- The keys can be changed in VISE's menu, by pressing the new one, and in `FruitBridge.ini`. They are Android's only while they do something, and the game does not see them then.
- Brightness, notifications and Vulkan for games are in VISE's menu too.
- After a moment in which the PC was too busy, the sound goes back to its usual short delay sooner.
- If Android fails to start twice in a row, the phone says so and waits until you choose it again.
- The car's radio goes off when you get in while Android is heard.
- Fixed: with the game's picture standing still, a camera showed nothing and Android took longer to power off.

## 0.2.0 for Windows, preview 1 (experimental)

A first version for Windows ports with VISE. The Linux version stays at 0.1.7.

- Your phone over USB, or Virtual Android, on the 3D phone: picture, touch, volume and playback keys.
- Large window (F12) for Virtual Android with keyboard, mouse and controller.
- Cameras: the front one shows your character, the back one what is ahead. Look around with the mouse or the right stick.
- PC microphone (F5), off until you turn it on. The emulator cannot open it by itself.
- New: copy and paste between the PC and Android.
- New: Android's notifications show in the game while the phone is put away.
- New: calls and texts that other VISE mods send to the in-game phone reach Virtual Android. "Call me" in the menu asks for a call.
- An installer that keeps the previous version, and a setup that gets Google's Android files after you accept Google's terms.

## 0.1.7

- Fix Virtual Android freezing in Chrome while the emulator kept about two CPU cores busy, which took them from the game. It continued after returning to the Android home screen. FruitBridge now turns off the emulator's deferred Vulkan submission; Vulkan itself stays available to apps.
- Run Virtual Android on an AMD integrated GPU when the game uses its own AMD card, so Android no longer takes video memory from the game. Set `FRUITBRIDGE_ANDROID_GPU=main` to keep it on the main card.
- Show a short notice while Virtual Android starts if it has to share the game's graphics card, with the advice to close the browser or other apps if the game stutters.
- Keep the microphone key working, with the microphone off, if a cleanup step fails.
- Start camera capture requests from a high number, away from those of other mods.

## 0.1.6

- Experimental: the 3D phone turns sideways in the character's hand when Android is in landscape, on Virtual and Physical Android. Adapted from Pocket-iOS by FaZeBuns (GPL-3.0-or-later). A setting returns to the floating window, which is also used on unknown game builds.
- Physical Android fills the phone in landscape instead of showing a narrow band.
- Open the large window with F12 by default instead of 0. Bindings you changed are kept.
- Fix Virtual Android closing after boot when FFmpeg offers neither libx264 nor libopenh264. It starts without cameras.
- Never send a rear camera picture as a front camera one, and collect game captures only while an Android camera needs one.
- Finish every cleanup step when the virtual microphone is muted, even if one fails.

## 0.1.5

- Set up FruitBridge with any installed VISE version. The installer no longer stops on releases newer than 0.9.1.
- Add `install.py get-image`, which opens Google's official Android image download and verifies the file. The importer finds it in Downloads by itself.
- Experimental: Virtual Android's rear camera shows the game. Its front camera switches to a selfie view of the character, with Android in a floating window on the right.
- Virtual Android turns sideways by itself while an app uses the rear camera, and back when it closes. Press 9 to override it.
- Virtual Android apps that turn the screen sideways, such as full-screen video, open in a small landscape window on the right. Press 9 to rotate by hand.
- Press 0 in Virtual Android for a large centred window that takes the keyboard, mouse and controller away from the game. Android sees a real controller. Leave with 0, or by holding both sticks for 4 seconds.
- Experimental, off by default: keep calls recording after leaving the app inside Android, only while the virtual microphone is on.
- Reopen Android's microphone by itself when a short pause in the emulator leaves it silent during a call. The call stays open.
- Show on screen when the virtual microphone is on, and how loud it reaches Android. Only a level is measured; no audio is kept.
- Show a notice when an Android app has opened the microphone at a low rate. Android then gives every other app the same low quality until that app stops recording.
- Minecraft was playable in the large window with a controller. Game compatibility remains experimental.
- Known limitation: the front camera occasionally shows solid magenta. Reopen the camera.
- Known limitation: apps built on stock WebRTC force 8 kHz audio when they detect an emulator. For Fluxer calls, use Fluxer in Chrome, which records at 48 kHz.

## 0.1.4

- Forward physical Android audio using scrcpy whole-output PCM, with independent playback and reconnection while video is suspended.
- Verify the selected virtual microphone, emulator input and playback endpoints before enabling the guest microphone. Monitor the route during calls and mute if it changes.
- Register touch cursor and mode-menu hotkeys alongside media and microphone actions. Consume keyboard chords only when the corresponding provider or screen is ready.
- Explicitly configure full network speed and zero simulated latency, and verify guest HTTP connectivity.
- Reduce Android screen brightness and add a persistent brightness setting for both providers.
- Reuse an existing compatible local ADB server for physical USB devices already attached to the PC, without restarting it.
- Release handset input and video during the game pause menu while keeping the Android provider and audio running.

- Owner confirmed Subway Surfers was playable in Virtual Android. Game compatibility remains experimental.
- Calls remain experimental. Document the tested Fluxer web Direct input configuration and Chrome background limitations.

## 0.1.3

- Declare GPL-3.0-or-later for FruitBridge's original code and include third-party notices.
- Use configurable host media and microphone actions that do not consume game input.
- Isolate each provider's ADB server and use lifetime-bound PipeWire audio devices.
- Release the supervisor lifetime pipe without blocking title shutdown.
- Report failed virtual startup in the phone instead of repeatedly restarting the guest.
- Avoid cloning each rendered video frame just to draw the touch cursor.
- Streamline the catalog recipes and setup files.

## 0.1.2

- Use a physical USB phone or persistent Virtual Android with Google Play on the game's own phone.
- Includes touch controls, provider selection, background audio, microphone selection and persistent Android userdata.
- Full installer with English and Spanish guides and separate Android setup.

- Split the catalog UI and title-scoped supervisor into separate mods.
- Start the supervisor through PengVIn’s manifest-authorized program helper so Android and ADB can use the host network while the game stays isolated.
- Add focused top-row volume and music controls (3 through 7) for the current Android provider, including when the handset is hidden.
- Route supervisor termination signals through provider shutdown and socket cleanup.
