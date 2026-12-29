# FruitBridge for PengVIn

![FruitBridge mode selector on the phone outside the Ocean View Hotel at night](https://raw.githubusercontent.com/f-taj/FruitBridge/8f2e100873cc3ad940cbb5ecbd9713416918e94e/assets/banner/fruitbridge.png)

Real Android on the 3D phone in the game: your own phone over USB or Wi-Fi, or an Android with Google Play that runs on your PC. I'm ftaj. I designed FruitBridge and tested it in game. Thanks to [Pocket-iOS](https://github.com/FaZeBuns) for the idea.

[Español](README.es.md) · [Download](https://github.com/f-taj/FruitBridge/releases/latest) · [Installation guide](INSTALL.md) · [New in 0.3.0](#new-in-030) · [Cameras in video calls](#cameras-in-video-calls) · [Controls](#controls) · [What does not work yet](#what-does-not-work-yet) · [Changelog](CHANGELOG.md)

**On Windows?** There is a separate, experimental version for Windows ports with VISE, with the same functions: [download](https://github.com/f-taj/FruitBridge/releases/tag/v0.3.1-windows) · [guide](windows/README.md).

## New in 0.3.0

- **0.3.1:** with PengVIn 0.3.3, **R** turns the phone sideways in your character's hand, and Android turns with it.
- **Your own phone without a cable**, over your home Wi-Fi. You type a pairing code once, in the game. [How to](INSTALL.md#without-a-cable).
- **Your own phone's notifications** show in the game too, not only those of Virtual Android.
- **Page Up opens the notification** on the card. When someone calls, it answers, and **Page Down** declines. The card shows the key, or the controller button if you choose one.

I use it with my own phone over Wi-Fi (Android 17). [Waydroid](INSTALL.md#waydroid) works too, and is the one in the third picture below. Other phones have not been tried: if you try yours, please [tell me](https://github.com/f-taj/FruitBridge/issues). The Windows version has them since 0.3.1, except **R**. Its Wi-Fi has not been tried with a real phone yet.

| **A message** | **A call** |
|---|---|
| [![The card of a message, with the key that opens it](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/notification.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/notification.jpg) | [![The card of a call, with the keys to answer and decline](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/incoming-call.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/incoming-call.jpg) |

| **Choose a mode** | **Virtual Android** | **Your own phone** | **Pair over Wi-Fi** |
|---|---|---|---|
| [![FruitBridge's menu on the 3D phone](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/fruitbridge-menu.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/fruitbridge-menu.jpg) | [![Virtual Android's home screen](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-home.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-home.jpg) | [![Physical Android showing Waydroid](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg) | [![The screen for the pairing code](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/pairing-code.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/pairing-code.jpg) |

## New in 0.2.0

I wrote the Linux version again so that it shares most of its code with the Windows one. Both now look and work nearly the same.

- **One mod instead of two.** FruitBridge Supervisor is gone. Python, the helper packages and Android Studio are not needed any more: one script prepares Android.
- **Copy and paste** between the PC and Android.
- **Your phone over USB has the large window too**, with your PC's keyboard, mouse and controller. Tried with a second Android in place of a phone, not with a real one yet.
- **Android's notifications** show as cards in the game, with their text, while the phone is put away. If you stream, you can [turn them off](PRIVACY.md).
- **Calls and texts from other mods** reach Virtual Android.
- **The back camera shares the game's screen, the front one shows your character.** Look around with the mouse or the right stick while a camera is open.
- **Less sound delay** in Virtual Android. You notice it most in games.
- **Calls in the browser keep your microphone** when you go to another Android app, without a setting.
- **Minecraft can be opened again and again.** In 0.1.7 the second time could freeze all of Android.
- **Works without a Vulkan driver** on the PC, more slowly.

Coming from 0.1? The installer keeps your old version, and the setup offers to copy your Android with its apps and accounts. [How to update](INSTALL.md#update-from-01).

| **A video, sideways** | **A game, sideways** | **Large window with your controller** |
|---|---|---|
| [![A full-screen video on the 3D phone turned sideways](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-sideways-video.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-sideways-video.jpg) | [![Minecraft on the 3D phone turned sideways](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-sideways-game.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-sideways-game.jpg) | [![Minecraft in the large Android window over the game](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/large-window.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/large-window.jpg) |

## Cameras in video calls

Both cameras work in Virtual Android, in any app that uses them. They behave differently when you put the phone away:

| | Phone open on the screen | Phone put away |
|---|---|---|
| **Front camera** | People see your character | **It stops.** People see a plain picture until you take the phone out again |
| **Back camera** | People see your game, like a screen share | **It goes on.** You can keep playing while people watch |

So use the **front** camera to show your character while you hold the phone, and the **back** camera to share your game during the whole call. Your microphone and the sound of the call go on in both cases.

The back camera sends everything on the game's screen, menus included. While a camera is open, move the mouse or the right stick to look around. With the touch cursor or the large window, hold the right mouse button and move.

| **Front camera** | **Back camera** |
|---|---|
| [![Android front camera showing the character](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/selfie-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/selfie-camera.jpg) | [![Android's rear camera showing the game](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/rear-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/rear-camera.jpg) |

**Calling on Fluxer? Use the browser.** Open Fluxer in Chrome inside Android instead of the Fluxer app. The app limits sound to 8 kHz on emulators, so you sound bad to everyone.

## Install

1. Get FruitBridge in PengVIn's **Mods → Browse** when 0.3.2 is listed there, or download `FruitBridge-PengVIn-0.3.2.tar.gz` from the [latest release](https://github.com/f-taj/FruitBridge/releases/latest), extract it and run `./install.sh`.
2. For Virtual Android, run `setup-android.sh` once. It asks you to accept Google's terms and gets three files from Google (2.3 GB). They are not part of FruitBridge.
3. Turn on **FruitBridge** and **VISE** in PengVIn's Mods page and play as usual.

The [installation guide](INSTALL.md) has every step, also for your own phone. If you don't have much experience with Linux, an AI agent can help you with it.

**You need:** Linux x86_64, PengVIn and VISE. For Virtual Android: virtualization (KVM), about 16 GB of free space and 3 GB of free memory. For your own phone: a USB cable and USB debugging, or Android 11 or newer and the same Wi-Fi network. FFmpeg and the PulseAudio tools (`parec`, `pacat`, `pactl`) for sound, cameras and USB phones.

**Tested with:** Nobara 44, Ryzen 7 7700, RX 9070 XT, PengVIn `d0a98a4987b6`, VISE 0.9.7-pengvin.2 and pengvin.9. NVIDIA and Intel cards have not been tried. If yours works, or not, please tell me in an [issue](https://github.com/f-taj/FruitBridge/issues).

## What it does

| | Virtual Android | Your own phone |
|---|---|---|
| Picture on the 3D phone, touch, Back and Home | Yes | Yes |
| The 3D phone turns sideways for landscape apps | Yes | Yes |
| Sound on the PC, also with the phone put away | Yes | Android 11 or newer |
| Volume and playback keys, also with the phone put away | Yes | Yes |
| Car radio off when you get in while Android plays | Yes | Yes |
| Large window, keyboard and controller | Yes | Yes |
| Front and back camera | Yes | No, your phone uses its own |
| PC microphone | Yes | No, your phone uses its own |
| Copy and paste with the PC | Yes | Yes |
| USB cable or Wi-Fi | Not needed | Either |
| Android's notifications in the game, and a key to open them | Yes | Yes |
| Answer or decline a call with a key | Yes | Yes, but you talk and listen on the phone itself |
| Calls and texts from other mods | Yes | No |

Virtual Android is an Android 16 with Google Play. Its apps, accounts and files stay between sessions. It starts when you open it and powers off with the game.

**Microphone.** It is always off at the start. Press **F5** to turn it on. Choose one under **Microphone** in FruitBridge's menu. **System default** is the one from your desktop's sound settings. **MIC ON** stays on the screen while it is on, also with the phone put away.

## Controls

| Key or button | What it does |
|---|---|
| **Up / Down, Enter** | Choose in the FruitBridge menu |
| **Tab** or **D-pad up** | Back to the menu |
| **8** | Touch cursor on or off. Left button: touch. Right button: back. Wheel button: home |
| **Mouse** or **right stick** | Look around while an app uses a camera |
| **R** or **right stick pressed** | Turn the phone sideways, and Android with it. This key is PengVIn's own, from 0.3.3. If it does nothing, turn on **Phone Extras** in PengVIn's settings, or use **9** |
| **9** | Turn Android by hand, and back |
| **F12** | Android in a large window that takes your keyboard, mouse and controller. Press it again, or hold **L3 + R3** for 4 seconds, to leave |
| **Ctrl + V** | In the large window: paste what you copied on the PC |
| **F5** | PC microphone on or off, for Virtual Android |
| **Page Up** | Open the notification that the card shows, or answer the call |
| **Page Down** | Decline the call |
| **3 / 4** | Volume down / up |
| **5 / 6 / 7** | Previous / play or pause / next |

Use the number keys above the letters. **You can change all 12 hotkeys** in the pause menu: **PengVIn → Mods → FruitBridge**. The list in FruitBridge's own menu then shows your keys.

[![FruitBridge hotkey list](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/hotkeys.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/hotkeys.jpg)

The same page has three settings: the brightness of Android's screen, whether the 3D phone turns sideways (off uses a small window), and **Vulkan for Android games**. That one is experimental and off. With it, Minecraft was opened 12 times in a row here without a freeze, but it ran no faster than without it, and I have only tried it on my PC. It applies when you start the game again.

## What does not work yet

- **Calls from apps** cannot be answered with the key. It opens them, and you answer on their screen.
- **The Fluxer app sounds bad** and FruitBridge cannot change that. Use Fluxer in Chrome. Other calling apps built the same way may do it too.
- **Spotify's app** failed to sign in. The [web player](https://open.spotify.com/) works in Chrome.
- **Sound still has some delay** in Virtual Android, most of it inside Android itself: about 0.4 seconds from a tap to its sound in Minecraft. Rhythm games will feel late.
- **Copying the very same text again** in Android does not reach the PC.
- **Games, calls and protected apps** depend on the app. I have only tested a few.
- **The game can stutter** when the graphics card runs out of memory. [What to do](INSTALL.md#the-game-stutters-or-slows-down).

Something else? See [if something goes wrong](INSTALL.md#if-something-goes-wrong), or open an [issue](https://github.com/f-taj/FruitBridge/issues) with your versions, your graphics card and the last thing you did. I can fix things more easily when I can reproduce them.

## Thanks

> **Thank you, from the heart, to FaZeBuns and everyone behind [Pocket-iOS](https://github.com/FaZeBuns).** I had been racking my brain over landscape mode, trying to work out why it would not work. Their code showed me the way, and they shared it openly for others to learn from. The phone turns in FruitBridge because of them. If you like this feature, please visit their project and give it a star.

Thanks also to **bwcon**, whose [vice-real-phone](https://github.com/bwcon/vice-real-phone) gave me the idea of keys to open notifications and answer calls.

[Credits](CREDITS.md) · [Privacy](PRIVACY.md) · [Third-party notices](THIRD_PARTY_NOTICES.md) · [Contributing](CONTRIBUTING.md) · [What was tested](PENGVIN-ACCEPTANCE.md) · [Build it yourself](docs/pengvin-release-build.md)

FruitBridge is independent of the game's developer and publisher, PengVIn, VISE, Google and Pocket-iOS. Its own code is licensed under GPL-3.0-or-later. See [LICENSE](LICENSE). Visible credit to ftaj is appreciated.

**Contact:** Fluxer `Ftaj#4162` · Discord `ftaj_`
