# Third-party notices

This inventory distinguishes the reviewed Linux package from the wider private development history. The package's notices directory contains upstream texts verbatim and per-crate metadata copied from the locked registry sources. Those texts apply to their components. FruitBridge's original code is licensed under GPL-3.0-or-later (Copyright (c) 2026 ftaj).

| Component | Role, verified evidence and terms |
|---|---|
| PengVIn mod SDK and vise-bridge, mod-browser afd530f9 | Linked Rust code. pengvin-mod inherits GPL-3.0-or-later. vise-bridge declares GPL-3.0-or-later AND MIT for its Rust bridge and VISE-origin headers. See notices/PengVIn-GPL-3.0.txt and notices/VISE-MIT.txt. The corresponding SDK and bridge source is available in the PengVIn catalog repository. |
| VISE | Upstream MIT, Copyright (c) 2026 letilav0. API/header dependency, host UI library, and adaptation of the phone-folder lifecycle in fruitbridge_bars.luau. The VISE MIT notice is supplied with the adapted code. [Upstream](https://github.com/letilav0/VISE) |
| Rust registry crates | Cargo.lock records name, version and registry checksum. The notices subdirectories give upstream authors as declared, repository, terms and verbatim available notices, including unicode-ident's Unicode data terms. Lockfile entries include build/optional dependencies. |
| Genymobile scrcpy 5.1 | External official archive, Apache-2.0 project with additional components including ADB. Digest pinned from upstream Linux instructions. Downloaded separately. The project license does not relicense every component. [Release](https://github.com/Genymobile/scrcpy/releases/tag/v5.1) |
| FFmpeg, PulseAudio utilities, PipeWire, Python, Linux desktop tools | System dependencies. FFmpeg licensing varies with build options. No system binaries are bundled. [FFmpeg](https://ffmpeg.org/legal.html) · [PulseAudio](https://gitlab.freedesktop.org/pulseaudio/pulseaudio) · [PipeWire](https://gitlab.freedesktop.org/pipewire/pipewire) |
| Android SDK, system images, protocol and Python bindings | Locally supplied virtual Android components. Google SDK terms and image-specific terms apply. grpcio and grpcio-tools use Apache-2.0, protobuf uses BSD-3-Clause, with separate bundled dependency terms. No wheels, SDK, ROM or generated bindings included. [SDK terms](https://developer.android.com/studio/terms) |
| Pocket-iOS, ReVIctory | Inspiration and reference as described in CREDITS. No identified incorporated files in this package. Pocket-iOS's MIT top-level license has supplemental file/third-party notices. |
| FruitBridge icon | Owner-supplied asset and resized derivative. AI-generated; ftaj confirmed use in FruitBridge. No license granted here for third-party marks or artwork. |

The GPL, MIT and other upstream notices remain intact. The private source register also covers the historical Windows stack, references and lab tools. Their presence in that register does not make them dependencies of this package.

The FruitBridge source and catalog recipes identify the linked SDK revisions. Preserve the corresponding source and applicable notices when distributing binaries. The user-supplied image and locally installed tools keep their own terms. See [component inventory](VIRTUAL_ANDROID.md).

Visible credit to ftaj is appreciated. The MIT notice applies to the VISE-origin code, including the adapted phone-folder lifecycle and headers; other linked code retains its applicable license. The upstream bridge's Cargo manifest refers to a THIRD-PARTY.md file that was absent at the inspected revision. The available original VISE notice is included verbatim.
