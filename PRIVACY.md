# Privacy

FruitBridge sends nothing anywhere and records nothing. Pictures, sound, touches and keys go only between the game, FruitBridge and your Android, all on your PC, over your USB cable or over your own network.

- **Microphone.** It is opened only between two presses of F5, or of the key that you chose. **MIC ON** stays on the screen meanwhile, also with the phone put away. While it is on, Android apps that already record may go on after you leave them. This ends when the app closes its call or Android powers off.
- **Cameras.** The game's picture is taken only while an Android app uses a camera, and only the game's window. The back camera sends all of it, menus and messages included, also with the phone put away. The front camera shows your character, only while the phone is open.
- **Copy and paste.** What you copied on the PC reaches Android only when you press Ctrl + V in the large window. What you copy in Android goes to the PC's clipboard, but only while Android's screen is shown in the game.
- **Notifications.** The notifications of Virtual Android and of your own phone, with their text, and who is calling, show in the game while the phone is put away. Think of it when you stream or share your screen. To turn them off, write the line `Notifications=0` in `~/.local/share/fruitbridge/FruitBridge.ini` (make the file if it is not there).
- **Your own phone.** Its screen and its sound come to the PC while you use Physical Android. What you touch happens on the real phone. To open a notification, FruitBridge reads the text on the phone's screen once, and deletes that file from the phone right after.
- **Wi-Fi.** The connection is ADB's own, encrypted, between your phone and your PC. Use it only on a network that you trust, and turn off **Wireless debugging** on the phone when you do not play. The names of paired phones are in `~/.local/share/fruitbridge/wireless`. To forget your PC, open **Wireless debugging** on the phone, choose it under **Paired devices** and tap **Forget**.
- **Downloads.** `setup-android.sh` and `setup-usb.sh` ask first and then connect to Google and to GitHub, which see an ordinary download.
- **Files.** Virtual Android, with the accounts that you add, stays in `~/.local/share/fruitbridge` until you delete it. Do not share that folder. The logs are in PengVIn's folder and in `home/emulator.log`. Read them before you share them: they can name your user folder.

Android's apps, Google's services, PengVIn and the game follow their own rules.
