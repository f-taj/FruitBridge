# What was tested in 0.2 and 0.3 for PengVIn

One PC: Nobara 44, Ryzen 7 7700 with its integrated graphics, Radeon RX 9070 XT, Wayland. PengVIn `d0a98a4987b6`, VISE 0.9.7-pengvin.2 and 0.9.7-pengvin.9, Android Emulator 37.3.10, Android 16 with Google Play, revision 7. The records of 0.1 are in the history of this file.

## In the game

| What | Result |
|---|---|
| Picture and touch on the phone, menu, large window, typing, paste | Work. About 50 pictures a second while Android moves, the game at 50 to 73 fps, no frame over 50 ms |
| Turning by hand and with apps, on the 3D phone and in the large window | Works, both ways |
| The 10 hotkeys in PengVIn's settings | Listed. A changed key works, the old one does nothing, and FruitBridge's menu shows the new one |
| Front camera, phone open, on foot and in a car | Shows the character. Mouse look works, less far in a car |
| Front camera, phone put away | Plain picture |
| Back camera, phone open and put away | Shares the game, and goes on |
| Microphone in a call in Chrome, with another app in front | Heard. Confirmed by ftaj in a real call |
| Car radio when getting in while Android plays | Goes off |
| Text message from another mod, shown as a card | Works |
| Minecraft in the large window | Playable |
| USB mode with a stand-in phone: picture on the 3D phone, large window, typing | Works |
| The Supervisor of 0.1 left installed and on | Starts its idle helper and disturbs nothing |

## New in 0.3.0

A second Virtual Android, reached over Wi-Fi debugging, stood in for a phone.

| What | Result |
|---|---|
| In the game: pairing with Android's real six digits, typed on the phone | Paired and connected. The digits choose no weapon, Backspace deletes one |
| In the game: pairing with no phone that shows a code | Says so, and a code can be typed again |
| In the game, over Wi-Fi: picture, card of a text message, Page Up with the phone put away | Work. The phone comes out with that conversation open |
| In the game, over Wi-Fi: Page Up while a call rings | Android answers it |
| In the game, Virtual Android: the same card, Page Up on it and on a call, Page Down on a call | Work |
| Without the game, over a stand-in cable: picture, a text message told and opened, a call told and declined, clean end | Work |
| In the game: cards with keys, arrows, combinations and controller buttons, accents and Cyrillic | Drawn right. Emoji are left out. Other alphabets use the game's own card, not tried |
| In the game, with a made-up controller: LB + X opens a message, RB + B declines a call | Work. The card changes between key and button with what is used |
| In the game, over Wi-Fi: a real phone with Android 17, used by ftaj | Works |
| The release package, played by ftaj with that phone over Wi-Fi and with Virtual Android | ftaj reports that everything works |
| In the game: Page Up on a card while the game films an idle player | Works. Before, no phone came out |
| In the game: Waydroid 1.6.3 (Android 13, no root), its address written in `wireless`. Picture, touch, turning, large window, card, Page Up | Work, at 66 fps. Page Up opened the list of notifications: the test notification had no app to open |
| Without the game: sound from Waydroid, and volume keys | Whole, and Waydroid does not play it a second time |
| Without the game: Waydroid closed and opened again | Connects again by itself, if "Always allow" was ticked |
| In the game, with a made-up PlayStation controller | The cards show its own buttons once one of them was pressed |
| In the game: twelve notifications at once, then a call | The two newest show, the call goes above them, and the game does not stall |
| In the game: a video call of a web page with itself, front camera | Worst frame about 20 ms, 30 to 39 before. 30 pictures a second reach Android, 16 before. The page gets 16 |
| Wrong code | Refused, and nothing is remembered |
| The phone stops answering | Noticed after about 12 s, the connection ends |

## New in 0.3.1

PengVIn 0.3.3 (`04279a08b53d`) and VISE 1.1.0, with Virtual Android.

| What | Result |
|---|---|
| In the game: R with Android on the phone, several times | The phone and Android turn together, both ways |
| In the game: the phone put away on its side and taken out again | Android is still the right way round |
| In the game: key 9 by itself, and 9 before R | Work. 9 after R turns only Android, and a second 9 puts it right |
| In the game: Virtual Android started with the phone on its side | Comes up on its side |
| In the game: Enter on FruitBridge in the home screen of a phone on its side, then R | Opens, and turns |
| In the game: Page Up on a card with the phone on its side, then R | Opens, and turns |
| In the game, with a made-up controller: A there, then the right stick pressed | Opens at once, but the phone does not turn until it is put away and taken out again |
| In the game, with a made-up controller: right stick pressed on the home screen, then A with the phone upright | Turns, and opens |
| 60 starts of PengVIn with 0.3.1, and 30 with 0.3.0 | All loaded. In 13 earlier starts with 0.3.1, 2 stopped while the mods loaded. With a fourth mod in the list, an empty one too, it happens more often, and without VISE it did not happen |
| Not tested in 0.3.1 | Calls, and a real phone |

## Changed in 0.3.2

PengVIn 0.3.3 (`8462b442`) and VISE 1.2.0-pengvin.2, with a second Virtual Android made for tests. The receiver ran with a stand-in microphone and clipboard.

| What | Result |
|---|---|
| In the game: Virtual Android opens, large window, key 9 | Work |
| In the game: R with PengVIn's Phone Extras on | The phone and Android turn together, both ways |
| In the game: R with Phone Extras off, as PengVIn comes | Does nothing. Key 9 turns both |
| In the game: how long a card shows | About 7 s. Page Up at 4.6 and 4.9 s opens the conversation |
| In the game: Page Up 9.9 s after the message was sent | Does nothing, as it should |
| In the game: Page Up twice, quickly | The conversation opens once |
| In the game: a card while the game films an idle player | Hidden with the rest of the game's interface. Page Up opens the message |
| In the game: a message soon after the phone is put away | One time of three, no card came and Page Up did nothing, about a minute after Android started. Not explained, and it did not happen again |
| In the game: a call, and Page Up | Android answers it |
| Without the game, over Wi-Fi: pairing, picture, a message, a call | Work |
| Without the game, over Wi-Fi: wrong code | Refused, and nothing is remembered |
| Without the game, over Wi-Fi: the phone stops answering | Noticed after about 12 s, the connection ends |
| Not tested in 0.3.2 | A real phone, a controller, and the icon in PengVIn's list |

## Changed in 0.2.2

| What | Result |
|---|---|
| In the game: a stand-in USB phone disconnected while the game's phone is put away | Keys 3 and 6 go to the game again. Connected again, it works again |
| In the game: picking a made-up microphone, F5, and another one while it is on | Only the picked one is opened, and the pick is kept |
| In the game: F5 while Virtual Android starts | Goes to the game, no microphone is opened |
| A picked microphone that is not connected | NO MICROPHONE. No other one is opened |
| Text copied in Virtual Android | Reaches the PC while Android is shown, also the first one after a start, and not while the phone is put away |

## Changed in 0.2.1

| What | Result |
|---|---|
| Cameras with FFmpeg's `libx264`, and with it hidden so that `libopenh264` is used | The picture arrives in Android's camera app, at 17 and 16 pictures a second |
| Neither encoder | No cameras. The log and the setup say why |
| In the game: keys 3 and 6 with no USB phone connected, and 3 while Virtual Android starts | Go to the game |
| In the game: keys 3 and 4 while Virtual Android runs, also with the phone put away | Go to Android |

## Without the game

| What | Result |
|---|---|
| Sound of a tap in Minecraft, until it reaches FruitBridge | 410 ms, 482 ms through the emulator's own output. About 50 ms more until it is heard |
| 40 s of play in a Minecraft world | 56 to 60 pictures a second, no gap in the sound over 28 ms |
| Minecraft opened again and again with OpenGL | No freeze |
| The same with the experimental Vulkan | 12 of 12 without a freeze. With Vulkan and the emulator's usual start of 0.1.7, it froze at the second |
| Minecraft's menu with OpenGL and with Vulkan | 60 pictures a second with both, about the same load on processor and graphics |
| The game is killed with the microphone on | Android powers off by itself in about 7 s, nothing is left running |
| USB mode, with the Virtual Android standing in for a phone | Picture, touch, sound, volume keys, sound with the phone put away, typing, paste, copy, and the controller |
| No Vulkan driver on the PC | Android and Minecraft run on the emulator's software Vulkan, slowly |
| Install, install again, update from 0.1.7 and undo, in a separate folder | Right files each time. After undo, 0.1.7 is back unchanged |

## Not tested

- NVIDIA and Intel graphics, X11, other distributions, other PengVIn builds.
- A real phone over USB. Over Wi-Fi, more than one real phone.
- Calls from apps, and pairing with a controller.
- The right stick for looking around.
- Calls longer than a few minutes, and most apps.
