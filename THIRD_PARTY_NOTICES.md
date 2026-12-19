# Third-party notices and release gates

This inventory distinguishes the reviewed Linux package from the wider private development history. The package's notices directory contains upstream texts verbatim and per-crate metadata copied from the locked registry sources. Those texts apply to their components. They do not select a license for ftaj's original work.

| Component | Role, verified evidence and terms |
|---|---|
| PengVIn mod SDK and vise-bridge, mod-browser afd530f9 | Linked Rust code. pengvin-mod inherits GPL-3.0-or-later. vise-bridge declares GPL-3.0-or-later AND MIT for its Rust bridge and VISE-origin headers. See notices/PengVIn-GPL-3.0.txt and notices/VISE-MIT.txt. Resolve file-specific notices and corresponding source delivery before binary distribution. |
| VISE | Upstream MIT, Copyright (c) 2026 letilav0. API/header dependency, host UI library, and adaptation of the phone-folder lifecycle in fruitbridge_bars.luau. Confirm the mod-browser script's exact notice chain. [Upstream](https://github.com/letilav0/VISE) |
| Rust registry crates | Cargo.lock records name, version and registry checksum. The notices subdirectories give upstream authors as declared, repository, terms and verbatim available notices, including unicode-ident's Unicode data terms. Lockfile entries include build/optional dependencies. |
| Genymobile scrcpy 5.1 | External official archive, Apache-2.0 project with additional components including ADB. Digest pinned from upstream Linux instructions. Downloaded separately. The project license does not relicense every component. [Release](https://github.com/Genymobile/scrcpy/releases/tag/v5.1) |
| FFmpeg, PulseAudio utilities, PipeWire, Python, Linux desktop tools | System dependencies. FFmpeg licensing varies with build options. No system binaries are bundled. [FFmpeg](https://ffmpeg.org/legal.html) · [PulseAudio](https://gitlab.freedesktop.org/pulseaudio/pulseaudio) · [PipeWire](https://gitlab.freedesktop.org/pipewire/pipewire) |
| Android SDK, system images, protocol and Python bindings | Private virtual lab only. Google SDK terms and image-specific terms apply. grpcio and grpcio-tools use Apache-2.0, protobuf uses BSD-3-Clause, with separate bundled dependency terms. No wheels, SDK, ROM or generated bindings included. [SDK terms](https://developer.android.com/studio/terms) |
| Pocket-iOS, ReVIctory | Inspiration and reference as described in CREDITS. No identified incorporated files in this package. Pocket-iOS's MIT top-level license has supplemental file/third-party notices. |
| FruitBridge icon | Owner-supplied asset and resized derivative. AI-generated; ftaj confirmed use in FruitBridge. No license granted here for third-party marks or artwork. |

The GPL, MIT and other upstream notices remain intact. The private source register also covers the historical Windows stack, references and lab tools. Their presence in that register does not make them dependencies of this package.

The proposed GitHub source export for f-taj excludes third-party software components. The private native test build links SDK code and must remain separate from any approved public artifact. The externally obtained SDK image, Play services, Play Store and Pixel Launcher retain their respective terms. The user-supplied image never becomes part of the repository or a release attachment. [Component and terms inventory](VIRTUAL_ANDROID.md)

At mod-browser revision afd530f9, vise-bridge/Cargo.toml points to THIRD-PARTY.md but the checkout has no tracked file by that name. The adapted upstream script is vise/scripts/vise_phone_folder.luau. The missing notice chain and the corresponding source for the linked SDK remain open before public binary distribution. GPL-3.0-or-later is a candidate for the original code pending rights review and owner approval. Visible credit to ftaj is appreciated.
