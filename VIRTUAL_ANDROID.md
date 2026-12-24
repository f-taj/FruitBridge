# Virtual Android

Virtual Android is Google's Android 16 (API 36) with Google Play in Google's own emulator, on your PC. Nothing of Google's is in FruitBridge. `setup-android.sh` downloads three files from Google after you accept [Google's terms](https://developer.android.com/studio/terms), and checks the size and the SHA-1 that Google publishes for each. See the [installation guide](INSTALL.md).

| Part | File and source |
|---|---|
| Android 16, Google Play, x86_64, revision 7 | `x86_64-36_r07.zip`. Its Google apps are proprietary |
| Android Emulator 37.3.10 for Linux, build 16970787 | `emulator-linux_x64-16970787.zip`. Its parts have their own licenses, listed in its folder |
| Platform-Tools 37.0.3 (ADB) | `platform-tools_r37.0.3-linux.zip`. Apache-2.0 and the notices in its folder |

The [Android SDK agreement](https://developer.android.com/studio/terms) limits the SDK license to Android application development (section 3.1). Read it and decide for your own use.

## How it runs

- 4 virtual processors, 3 GB of memory, a screen of 576 x 1024. Its disk grows as you use it.
- It starts when you open Virtual Android in the game and powers off with the game.
- Everything is in `~/.local/share/fruitbridge`: Google's files in `sdk`, your Android with its apps and accounts in `home`.
- The emulator is reached only from this PC, with a key that is new every time. ADB runs on a port of its own (5039) and does not touch an ADB that you use for your phone.
- With an AMD card and AMD integrated graphics, Android uses the integrated graphics. `FRUITBRIDGE_ANDROID_GPU=main` keeps it on the main card.

Keep the `home` folder private. Accounts that you add in Android are in it.
