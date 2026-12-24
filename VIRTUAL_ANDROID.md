# Virtual Android

Virtual Android uses a persistent local Android device. The tested Linux profile is the stock Android 16 (API 36) Google Play x86_64 system image, revision 7. Obtain the image and SDK tools separately, then follow [INSTALL.md](INSTALL.md) or [INSTALL.es.md](INSTALL.es.md). FruitBridge checks the local ZIP before creating the guest. No image, Google apps, SDK executable or game files are included.

## Components and terms

| Component | Source and use |
|---|---|
| Android system image | Google LLC's Android SDK system image package `system-images;android-36;google_apis_playstore;x86_64`, revision 7. [Android 16 setup](https://developer.android.com/about/versions/16/get) and [AVD Manager](https://developer.android.com/studio/run/managing-avds). |
| Google Play, Play services, Google Apps and launcher | Proprietary packages supplied by the selected image. [Google Mobile Services](https://www.android.com/gms/) and [Google Play terms](https://play.google.com/intl/en_us/about/play-terms/). |
| Android Emulator | The tested emulator is Linux x86_64 37.3.10, build 16970787. Install separately with the official SDK tools. Its package has individual component licenses and notices. [Emulator source](https://android.googlesource.com/platform/external/qemu/). |
| ADB | The guest uses ADB for boot, identity, media controls and shutdown. The selected SDK supplies ADB. USB mode uses the ADB supplied with scrcpy 5.1. Virtual Android starts its own loopback server. Physical Android can reuse an existing compatible local server. [ADB source](https://android.googlesource.com/platform/packages/modules/adb/) and [scrcpy](https://github.com/Genymobile/scrcpy). |
| Emulator controller bindings | Generated locally from the SDK's emulator_controller.proto, attributed to the Android Open Source Project under Apache-2.0. Python packages grpcio and grpcio-tools (Apache-2.0), protobuf (BSD-3-Clause), typing-extensions (PSF-2.0) are separately obtained using the pinned wheel manifest. |
| Host tools | Python, KVM, graphics drivers, PipeWire and its PulseAudio compatibility tools. Obtain them from your Linux distribution. |

The [Android SDK agreement](https://developer.android.com/studio/terms) limits the SDK license to Android application development (§3.1); individual open-source components retain their own licenses (§3.5). Google Mobile Services has separate licensing. Review the applicable terms for your intended use. Local selection does not establish usage or redistribution rights. FruitBridge does not accept SDK terms on your behalf or distribute Google software.

## Local setup and data

Use the original compatible ZIP supplied by you. The importer checks the pinned size and SHA256, package metadata and expected partitions. It generates an AVD and keeps writable user data separate from the mod. The official documentation link opens in your browser; the ROM is never downloaded by FruitBridge. The installer can explicitly fetch pinned Python wheels with your confirmation and SHA256 verification.

Keep the guest data private. Sign-in takes place inside Android, and the guest stores its account data as appropriate. The installer neither requests nor saves Google credentials. Uninstall preserves the guest data.

## Validation

A fresh unrooted API 36 guest opened inside the in-game phone and responded to touch. Play Store and Play services were present. The account-add flow opened, without entering credentials. Authenticated sign-in, Play downloads and app-specific compatibility have not been fully validated. See [PENGVIN-ACCEPTANCE.md](https://github.com/f-taj/FruitBridge/blob/main/PENGVIN-ACCEPTANCE.md) for recorded results.
