# Privacy and local data

The reviewed PengVIn launcher creates a private temporary directory under XDG_RUNTIME_DIR. It passes Unix socket paths to the game and starts the selected helper on demand. Microphone selection uses Unix sender credentials. The USB helper enumerates ADB devices, checks the configured USB serial and communicates with the authorized device, including staging the scrcpy server. Virtual Android uses a separate loopback-only ADB server. Physical Android can reuse an existing local server after checking its protocol, avoiding USB ownership conflicts. Commands target the selected authorized USB serial. FruitBridge stops only its own servers. Do not expose ADB, emulator control or game sockets to a network.

The virtual helper starts its managed emulator with token-protected gRPC and -no-metrics. The AVD stores files, apps, account tokens and settings outside the mod package. Its apps, Google services when installed, PengVIn and the operating system follow their own network and privacy settings. The physical device stays under its owner's settings.

Video frames, touch coordinates and audio travel through local processes. PC recording starts muted and requires F5 in virtual mode. Selecting a source alone does not activate capture. Hiding the phone can leave audio and an explicitly enabled microphone active. Mute before leaving a private conversation. The reviewed runtime does not implement an analytics uploader or intentionally save calls or screenshots. The emulator writes local timestamped diagnostic logs. Runtime failures, ADB and the host can record identifiers, paths and device names. A crashed process may leave files or host crash dumps.

An approved scrcpy download connects to GitHub and its release delivery service, which can see ordinary network request metadata. The installer has no terms-acceptance reporting endpoint. The local receipt identifies a backup directory. The installer preserves serial configuration, guest storage and backups when uninstalled. Keep them private. Never submit a disk image, full environment, account data or unreviewed log archive with a bug report.

The local ROM importer reads the selected ZIP and checks its size, SHA256, SDK metadata and partitions. It works in private staging, deletes the staged ZIP, and retains the installed image and separate writable Android storage under the user data directory. It links the user-selected local SDK and uses the specified Python interpreter to generate controller bindings. It never opens a Google account or sends the filename, digest, image or account details. Visiting the linked official documentation is a separate browser action.

The installer has no Google authentication input or credential store. Any later Google sign-in occurs inside Android. The guest may persist session tokens and account data on its private writable disk. Do not publish or share that disk, including after uninstall. The ROM importer uses local file operations and the user-specified SDK/Python tools; use trusted tools. Separate explicit dependency downloads have their own network requests.

Browse setup uses a local manifest of helper files and stores its receipt and runtime under the per-user FruitBridge data directory. The catalog package contains no selected ROM, serial, credentials or session sockets.

## Android cameras

When an app inside Virtual Android opens the rear camera, it receives the whole game picture, including menus and overlays. The front camera receives a view of your character while the handset is open. Pictures are captured only while an Android app has a camera open, stay in memory and are not recorded by FruitBridge. The receiving app handles them under its own terms. Turn this off with **Game view as Android camera** in the mod's settings.

**Keep calls in the Android background** is off by default. When enabled, it relaxes Android's rule that silences apps after they leave the foreground. It applies only while the virtual microphone is on and is undone when you mute it. During that time other recently used Android apps could also keep microphone access.

## Microphone level and repair

While the virtual microphone is on, FruitBridge measures how loud the sound reaching Android is. It keeps one digit from 0 to 9 in a small file in the private runtime directory, for the on-screen indicator. No sound is stored. It also checks which rate Android's microphone input uses. If that input stalls, it asks Android to reopen it, only while the microphone is on. The app's permission and your mute setting do not change.

## Large window

In the large window, your keyboard, mouse and controller input goes to Android, so the open Android app receives what you type and press. FruitBridge creates a virtual controller inside Android for this and removes it when you leave. Input is not recorded.
