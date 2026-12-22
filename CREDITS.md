# Credits

**ftaj** (GitHub account **f-taj**) conceived this personal project, directed AI-assisted implementation from the beginning, chose its behavior and performed the in-game tests. FruitBridge's selector, provider supervision, frame transport integration and PengVIn phone presentation are project work, with the adaptations called out below.

**FaZeBuns and Pocket-iOS-GTA6 contributors** inspired the idea of integrating a phone into the game. From 0.1.6, the rotation of the 3D phone for landscape apps (`handset.rs`) is adapted from their `src/victory-mods/phone_bridge.rs`: the game function it hooks, the rotation and its offsets. That file is a change to **LarpCity** (`larpcity/larp`) and is licensed GPL-3.0-or-later. No Pocket-iOS artwork is included. [Pocket-iOS-GTA6](https://github.com/FaZeBuns/Pocket-iOS-GTA6)

**letilav0 and VISE contributors**, and **PengVIn and mod SDK contributors**, provide the host APIs and bridge. FruitBridge adapts the installed VISE phone-folder target attachment and restoration sequence and uses its drawing API. Input action identifiers were consulted in VISE scripts. The native plugin links PengVIn mod and bridge crates. These are concrete implementation dependencies. [VISE](https://github.com/letilav0/VISE) · PengVIn (`rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b`)

**Genymobile, scrcpy contributors, FFmpeg contributors, ADB/AOSP contributors, PipeWire and PulseAudio contributors** provide the external video, control and audio infrastructure. Google's Android Emulator and gRPC tooling support the private virtual lab. **ReTerryDavis and ReVIctory contributors** provided a historical render-target reference. [scrcpy](https://github.com/Genymobile/scrcpy) · [FFmpeg](https://ffmpeg.org/) · [ReVIctory](https://github.com/ReTerryDavis/ReVIctory)

The icon was supplied by ftaj. The 256-pixel derivative preserves the original composition and transparent exterior. ftaj confirms the AI-generated artwork may be used in FruitBridge. Keep the original and its transparent derivative unchanged. The archive contains no game fonts, screenshots, game executable or ROM. All game and platform names identify their respective projects. See [third-party notices](THIRD_PARTY_NOTICES.md).

If you fork or reuse FruitBridge, a visible credit to ftaj is appreciated whenever practical. It is a courtesy. Use, modification and redistribution carry only the obligations of the applicable licenses, including preservation of required copyright and license notices.

The proposed PengVIn mod recipe follows the community mod catalog staging layout. Its checkout and the relevant upstream releases are recorded in the [source register](https://github.com/f-taj/FruitBridge/blob/main/docs/source-register.md).
