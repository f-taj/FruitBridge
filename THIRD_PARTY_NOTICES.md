# Third-party notices

This is about the Linux package for PengVIn. The Windows package has [its own](windows/NOTICES.md). FruitBridge's own code: Copyright (c) 2026 ftaj, GPL-3.0-or-later, text in `LICENSE`.

In the package:

| Part | Terms and source |
|---|---|
| PengVIn mod SDK (`pengvin-mod`) and `vise-bridge`, linked into `libfruitbridge.so` | GPL-3.0-or-later, and MIT for the headers that come from VISE. PengVIn contributors. Source: [pengvin-mod](https://git.gtahub.st/pengvin-community/pengvin-community-mods/src/commit/f58d381fc7feef11a93ff18288a7ea825ea3aca4/sdk/pengvin-mod), [vise-bridge](https://git.gtahub.st/pengvin-community/pengvin-community-mods/src/commit/f58d381fc7feef11a93ff18288a7ea825ea3aca4/vise-bridge) |
| VISE headers, and the phone-folder lifecycle adapted in `scripts/fruitbridge.luau` | MIT, Copyright (c) 2026 letilav0, text below. [Source](https://github.com/letilav0/VISE) |
| Pocket-iOS 1.1.12 (`1da299c`) by FaZeBuns, `src/victory-mods/phone_bridge.rs`, adapted in `pengvin/src/handset.rs` | GPL-3.0-or-later, itself a change to LarpCity (`larpcity/larp`, GPL-3.0-or-later). The changes are listed at the top of `handset.rs`. [Source](https://github.com/FaZeBuns) |
| Letters with accents, Greek and Cyrillic on the cards (`fruitbridge-letters.png`), a picture made from Noto Sans | SIL Open Font License 1.1, Copyright The Noto Project Authors. [Source](https://github.com/notofonts/latin-greek-cyrillic) |
| Rust's standard library | MIT or Apache-2.0. [Source](https://github.com/rust-lang/rust) |
| Icon | Supplied by ftaj, made with AI. ftaj confirmed its use in FruitBridge |

Not in the package. The setup scripts get them from their owners after asking, or your system has them:

| Part | Terms and source |
|---|---|
| scrcpy 5.1, its server and ADB | Apache-2.0, and the notices of the Android SDK Platform-Tools. [Release](https://github.com/Genymobile/scrcpy/releases/tag/v5.1) |
| Android Emulator, Platform-Tools and Android 16 with Google Play | [Google's terms](https://developer.android.com/studio/terms). See [Virtual Android](VIRTUAL_ANDROID.md) |
| FFmpeg, PulseAudio or PipeWire tools, wl-clipboard, xclip | From your distribution, each under its own license |

ReVIctory was read as a reference, see [credits](CREDITS.md). None of its files are here. All game and platform names belong to their owners. If you pass FruitBridge on, keep these notices and offer the source, as the licenses ask.

## VISE

```
MIT License

Copyright (c) 2026 letilav0

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
