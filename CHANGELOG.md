# FruitBridge for PengVIn

## 0.1.2 (development)

- Split the catalog UI and title-scoped supervisor into separate mods.
- Start the supervisor through PengVIn’s manifest-authorized program helper so Android and ADB can use the host network while the game stays isolated.
- Add focused top-row volume and music controls (3 through 7) for the current Android provider, including when the handset is hidden.
- Route supervisor termination signals through provider shutdown and socket cleanup.

## 0.1.1 (unreleased)

- Add a standalone PengVIn mod catalog source recipe, package layout and per-user supervisor setup.
- Detect missing provider setup when entering Android. Preserve the normal PengVIn mod selection.
- Restore the bug report template missing from the published tag. Refresh English and Spanish guides.
- Compile, install and game checks for this revision are pending.

## 0.1.0

First local packaging candidate for PengVIn. Version comes from the PengVIn mod manifest.

- Packages the native iFruit tile and unchanged circular FruitBridge icon, physical USB video and touch, and the optional private persistent virtual provider.
- Includes the mode selector, device picker, virtual microphone toggle, volume keys, background playback and the existing radio-off request during Android playback.
- Revises the mode menu, microphone list and waiting pages with ivory, charcoal, sage focus, clear labels and the actual controls.
- Adds a per-user review installer, verified physical transport download, rollback, dependency notices and archive checksums.

The candidate imported an original Android 16 Play revision 7 ZIP into fresh userdata. Play Store, Play services and Pixel Launcher were present at first boot. The owner confirmed image and touch in PengVIn. Three consecutive game runs exited normally. The local ROM import also succeeded with networking disabled. Full Google authentication, independent clean-OS testing and reconnect presentation remain unverified. The first release requires a viable virtual backend and an approved project license. ftaj confirmed project use of the AI-generated icon.
