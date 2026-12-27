# Sources consulted for FruitBridge on PengVIn

| Source and revision | Role and terms |
|---|---|
| PengVIn community mod catalog (`pengvin-community/pengvin-community-mods`), main 9fc127a46835c16fa93ab171a62799c9c949a87a | Community maintainers. catalog.json, build.sh, the-contractor/Cargo.toml and SDK manifests establish the source and staging format. The generated overlay retains and extends upstream catalog/build files. The SDK declares GPL-3.0-or-later; vise-bridge declares GPL-3.0-or-later AND MIT. Preserve upstream notices and review file-specific terms before distribution. |
| PengVIn (`rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b`), bd66bedc | PengVIn contributors. apps/pengvin/src/mod_browser.rs defines standalone Cargo invocation, runtime assets, package and install receipt. Technical reference. |
| [VISE v0.9.1](https://github.com/letilav0/VISE/releases/tag/v0.9.1) and [ViceHook v0.25.0](https://github.com/0x000NULL/vicehook/releases/tag/v0.25.0) | Upstream releases reported by the official GitHub release APIs. catalog snapshot ships 0.9.0 and 0.20.0 respectively. FruitBridge uses VISE events and drawing APIs and links the PengVIn bridge. No ViceHook API dependency was identified. No runtime validation of the newer versions. VISE MIT notice retained. ViceHook release metadata is a reference only. |
| FruitBridge historical baseline | ftaj. Commit c82ed59131cee99453a7c346f7bc6deb90b10f9e. Published native archive SHA256 ffd39f88af5511bc2199e3233e55dfec6eea60f336ce0dfbf1b773b337c023ca. Published source archive SHA256 20f8c6509ae755414b7028cac2018fc5af9365116ea2d73a2e05d6d0e8afce6f. Baseline only. |

Gboard physical keyboard toolbar: Zebra Technologies, support article 000033863 (October 22, 2025), confirms the Gboard physical keyboard setting on its devices. Technical reference only; no code or assets incorporated. [Support article](https://support.zebra.com/article/000033863)

For the 0.1.2 launcher fix, reviewed pengvin-mod/src/programs.rs, pengvin-loader/src/mods/programs.rs, pengvin-linux/src/programs.rs and apps/pengvin/src/title.rs at PengVIn bd66bedc. These document the supported ABI 1.4 program helper and manifest-declared network access. Technical reference; no additional upstream implementation copied.

Shutdown follow-up: reviewed PengVIn bd66bedc crates/pengvin-win32/src/psm.rs and apps/pengvin/src/run/child.rs. These establish the title suspend/exit deadlines and final process group termination. Technical reference for early retirement of the private IPC directory. No runtime source incorporated or changed.

Refreshed catalog source at 2edb51e24b39f2df41ab52ca84e1fa1e042b99a0 for the 0.1.2 submission. Both standalone Cargo recipes compiled against its adjacent SDK. The source change uses the same catalog staging format and upstream notices. Reference: PengVIn community mod catalog, main; current public fork is managed independently of the FruitBridge repository.


## Catalog review updates

- ftaj approved GPL-3.0-or-later for original FruitBridge code. The full license text comes from the inspected PengVIn repository LICENSE (GNU GPL v3, FSF 2007). VISE's MIT text remains verbatim.
- PengVIn community catalogue, `f3ec0e14786e1981fb9481d2fe420dad84fb577f`: SDK action API, native host program API and packaging layout consulted. [Repository](https://git.gtahub.st/pengvin-community/pengvin-community-mods).
- PipeWire developers, pw-cli manual (1.6.12), accessed 2026-12-21. Reference for interactive client-owned nodes. No external code copied. [Manual](https://docs.pipewire.org/page_man_pw-cli_1.html). The runtime uses locally installed PipeWire tools.
- Google LLC Android SDK License Agreement §§3.1, 3.4 and 3.5, reviewed 2026-12-21. [Terms](https://developer.android.com/studio/terms). No SDK component is bundled.


## PengVIn audio and input update

- Genymobile and scrcpy contributors, v5.1 [audio documentation](https://github.com/Genymobile/scrcpy/blob/v5.1/doc/audio.md), Apache-2.0 project with component notices. Consulted whole-output forwarding, raw PCM and Android API requirements. Local scrcpy 5.1 help confirmed the flags. No new upstream code incorporated.
- Google LLC, [Android Emulator command line](https://developer.android.com/studio/run/emulator-commandline) and [networking](https://developer.android.com/studio/run/emulator-networking), consulted 2026-12-22. Reference for explicit no-delay/full-speed options. No SDK package redistributed.
- PengVIn community catalog d89d9d2, SDK actions and input APIs. Consulted configurable action bindings, key edge dispatch and backward-compatible host tables. No external source code copied.

- Fluxer team, [official noise suppression help](https://fluxer.com/help/noise-suppression), and [voice diagnostics](https://fluxer.com/help/report-a-voice-problem), consulted 2026-12-22. Reference for Direct input and voice-processing cutoffs. No external app code incorporated and no diagnostic data sent to Fluxer.

- Google Android developers, [foreground service microphone requirements](https://developer.android.com/develop/background-work/services/fgs/service-types), reviewed 2026-12-22. Used to explain Android's while-in-use recording access and app-specific background behavior. No guest permission or policy changes.

- PengVIn catalog d89d9d2, VISE native definitions and the ExtendedShops pause-state call site, consulted 2026-12-22. Verified the implemented MISC::_GET_PAUSE_STATE_FLAGS native (0x720E1FEEB8C2F549); adapted no external code. Used the existing FruitBridge event and screen lifecycle.
- AOSP ADB host protocol, local adb 37.0.4 (protocol 1.0.41) and existing server responses, 2026-12-22. Queried host:version and host:devices-l over loopback without invoking server restart; no third-party code copied.

- Compatibility follow-up, 2026-12-22: locally installed PengVIn main `2aba0df3a036603e61fdfbdd8408781f5c2bd4c9` (Radicle `rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b`, GPL-3.0-or-later), VISE 0.9.5 ([upstream](https://github.com/letilav0/VISE), MIT notice retained) and ViceHook 0.28.1 ([upstream](https://github.com/0x000NULL/vicehook), optional runtime test component). Local manifests and the PengVIn SDK ABI and mod state definitions were consulted for deployment of the published 0.1.4 binaries. No new third-party code or assets were incorporated.

- Android virtual microphone stall, 2026-12-22: read the public [emulator virtio-snd device](https://android.googlesource.com/platform/external/qemu/+/refs/heads/emu-master-dev/hw/audio/virtio-snd.c), the [goldfish audio HAL](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/main/hals/audio/) (`device_port_source.cpp`, `stream_in.cpp`, `talsa.cpp`), the Shell manifest and `IAudioService.aidl` at android-16.0.0_r2 (The Android Open Source Project). Used to explain why capture never recovers after an overrun and to number the two capture-preset calls for build 13818094. Technical reference only; no code copied.

## Pocket-iOS landscape rotation (adapted)

[FaZeBuns, Pocket-iOS](https://github.com/FaZeBuns) at `1da299c` (1.1.12), `src/victory-mods/phone_bridge.rs`, GPL-3.0-or-later (a change to `larpcity/larp`). `pengvin/src/handset.rs`, and `windows/plugin/handset.hpp` after it, adapt its hook on the attached-entity matrix function at RVA `0x04FAA1E0`, the quarter turn and the offsets. Not taken: its pool search for the phone, input, camera or artwork. The reference-to-entity lookup at RVA `0x004372D0` is documented by VISE (MIT) in `plugins/vise-menu/src/scarlett_runtime.cpp`; only the address was used.

## PengVIn turn and grip of the 3D phone (adapted)

PengVIn (Radicle `rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b`, GPL-3.0) at commit `6e797634`: `crates/pengvin-runtime/src/phone/turn.rs`, `phone/grip.rs` and `phone/grip/hands.rs`. `windows/plugin/handset.hpp` and `windows/plugin/grip.hpp` adapt the smooth turn, the method, addresses and fitted grips of the hand. Written in C++ for FruitBridge, with VISE's hooks and both directions. `windows/tests/grip_test.cpp` checks it.

## Windows port

- Google LLC, Android Emulator 37.3.10 for Windows, `emulator/lib/emulator_controller.proto` from the locally installed SDK, consulted 2026-12-23. Reference for method names, field numbers and units of `getScreenshot`, `streamScreenshot`, `streamAudio`, `sendTouch` and `sendKey`. The small client in `receiver/src/grpc.rs` was written for FruitBridge; neither the schema nor generated code is included.
- HTTP/2 ([RFC 9113](https://www.rfc-editor.org/rfc/rfc9113)), HPACK ([RFC 7541](https://www.rfc-editor.org/rfc/rfc7541)) and the public gRPC over HTTP/2 description. Specifications only.
- Microsoft, Win32 documentation for low-level mouse and keyboard hooks, raw input, `waveOut`, job objects and named pipes. Reference only.
- VISE 0.9.8 (letilav0, MIT): the public plugin ABI, `picture_rgba` and the `ui_kit_draw` script library shipped with VISE. The phone-folder lifecycle in `windows/scripts/fruitbridge.luau` is adapted, as its header says.
- Behaviour measured here with emulator 37.3.10, not taken from documentation: it closes gRPC connections after more than a minute without calls; an open `streamAudio` delays its power-off unless the stream is cancelled; it starts its own ADB server, which looks at USB unless `ADB_USB=0`; its shared-memory screenshots keep returning the first picture on Windows.
- Android Emulator source (AOSP, branch emu-master-dev), consulted 2026-12-24: `audio/audio.c`, `audio/wavaudio.c` (LGPL/MIT-style QEMU notices), `audio/audio_forwarder.c`, `hw/audio/virtio-snd.c`, `android-qemu2-glue/main.cpp`. Reference for `QEMU_AUDIO_DRV`, `QEMU_WAV_IN_PATH` and why `injectAudio` only works while Android already records. No code copied.
- FFmpeg 9.1 documentation of its `gfxcapture` source (`ffmpeg -h filter=gfxcapture`), consulted 2026-12-24, for `camera.rs`.
