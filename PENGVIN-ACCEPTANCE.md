# What was tested in 0.2.0 for PengVIn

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
- This version with a real USB phone. Only the stand-in above.
- The right stick for looking around.
- Calls longer than a few minutes, and most apps.
