# PengVIn local acceptance record

## Historical laboratory baseline (different native binary)

Nobara Linux x86_64, Ryzen 7 7700, Radeon RX 9070 XT, 32 GiB system RAM, PengVIn bd66bedcb0c3-fe183255, VISE 0.8.0 with ViceHook installed. Native library SHA256 a80065f8f5529e210b103d14cbe5ed0a5efcfc4892c9a6b25bb5fc66b38832d3. Android 16 Play x86_64 revision 7, KVM, host graphics, 2 vCPUs, 3072 MiB, 512 × 1024 at a target of 30 updates/s.

The private candidate was installed in fresh FruitBridge data and config directories alongside a copy of the existing PengVIn configuration and save. The install created a new AVD, registered the mod and generated controller bindings from user-provided tools. The original local ZIP passed size, SHA256, metadata and partition checks. An incomplete image was rejected and left no installed guest. On a second, empty destination the import completed with external networking disabled using a Linux network namespace. Neither test was a fresh installation of Nobara, the GPU driver or PengVIn.

On first boot the scoped ADB shell was UID 2000. Play Store and Play services were system packages, and Pixel Launcher resolved as HOME. On a later boot the Play Store launch activity opened; its sign-in text was not detected by the UI check. Android's add-Google-account action opened the Google Play services authentication activities. No identifier, password, OTP or personal account was used. This tests the entry point only. Authenticated sign-in, downloads, updates, purchases and Play Integrity are unverified. See the [feature dependency matrix](VIRTUAL_ANDROID.md#which-features-depend-on-google).

## Three consecutive interactive game runs

| Run | Evidence |
|---|---|
| 1 | Clean FruitBridge setup and new guest. Owner confirmed image and touch in the in-game phone. Guest identity, Play system packages and unprivileged ADB verified. |
| 2 | Same installed binary and persisted AVD. Owner saw 60 FPS with phone stowed and again with Android visible. Store launch and Google account entry checked. |
| 3 | Same binary and AVD. Owner confirmed image and touch after reopening, then closed the game. |

All three PengVIn run records reported exit code 0. No emulator process remained after the measured game sessions. This covers startup, interaction and normal game exit on this machine. It does not establish long-session reliability, sustained interactive scrolling, app-specific call quality or stability on another build.

## In-game measurements

Same scene and camera requested. Reported configuration was 2560 × 1440, 60 FPS target and FSR frame generation configured. Same run for the two conditions. Each resource window contained 31 approximately one-second samples after the initial reading. PresentX is a game call counter logged every 500 calls; the endpoints below fall entirely within their corresponding resource window.

| Measurement | Phone stowed, guest off | Virtual Android visible |
|---|---:|---:|
| Owner's FPS counter observation | 60 | 60 |
| PresentX call rate (1,000 calls / elapsed) | 59.947/s over 16.681 s | 59.944/s over 16.682 s |
| PengVIn processes, CPU (% of one core, summed) | 659% | 603% |
| Other supervised descendants, CPU (% of one core, summed) | 0% | 26% |
| PengVIn processes, summed RSS | 2,595 MiB | 2,681 MiB |
| Other supervised descendants, summed RSS | 13 MiB | 3,599 MiB |
| GPU busy, whole discrete card | 89% | 82% |
| VRAM used, whole discrete card | 12,786 MiB | 13,972 MiB |

CPU and RSS were sampled from the supervisor's descendants, grouped by executable name. The second group includes emulator and helpers. RSS can count shared pages more than once. GPU and VRAM cover all clients of the discrete card. One capped scene does not measure available FPS headroom; the lower GPU utilization is not evidence that FruitBridge improved performance.

The screen watcher recorded approximately 30 accepted Android video updates/s. These counts measure accepted native paints. They do not measure game frame pacing or displayed/generated frames. The first external MangoHud attempt was disabled by PengVIn's launch configuration. In the third run the layer loaded with logging enabled but produced no usable CSV, including after the manual hotkey. There is no paired per-frame trace for the interactive conditions, so p95, p99, 1% lows, generated/displayed FPS and a percentage performance guarantee cannot be derived from those two rates.

## Scripted route control with per-frame evidence

PengVIn ran its built-in spin camera route twice with its native --light capture and the same saved settings. The first run had no emulator. In the second, the same FruitBridge guest was booted and identified before the game started, with no video stream requested. Both route runs finished successfully, and the managed guest shut down. This compares idle guest cost on a moving camera route; it is separate from the interactive in-game phone measurement above.

| Condition | Intervals | Mean FPS | Mean ms | p95 ms | p99 ms | 1% low FPS |
|---|---:|---:|---:|---:|---:|---:|
| Guest off | 2,206 | 55.17 | 18.13 | 20.44 | 26.43 | 27.75 |
| Guest running, capture idle | 2,215 | 55.38 | 18.06 | 20.39 | 21.58 | 41.73 |

Computed from adjacent native capture frame timestamps, using the same 40-second portion of each capture (49 to 9 seconds before its final frame). Both portions fall within the route's camera sweep. Percentiles use nearest rank; the 1% low is 1000 divided by the mean of the slowest 1% of intervals in milliseconds. These are runtime frame intervals. The calculation does not add generated frames or establish display scanout FPS. Each condition ran once, in fixed order. The tail difference cannot be attributed to Android from this pair.

## 0.1.2 launcher correction

The initial catalog split loaded both libraries through the ordinary PengVIn launcher, but Virtual Android remained on its waiting page. The supervisor and its virtual provider were running in the title's isolated user and network namespaces. No new guest boot log appeared. The title had started its programs helper in offline mode.

The corrected supervisor declares network access in mod.toml and starts its Python helper through the supported PengVIn programs API (ABI 1.4), with a lifetime pipe from the native module. The title keeps its isolated network namespace. The attached helper and provider operate in the host network namespace. The video, picker, microphone and media endpoints check the current title PID for attached sessions. The supervisor captures its own output in session-scoped private log files.

On Nobara with PengVIn bd66bedc-fe183255 and VISE 0.9.1, both catalog libraries compiled with the locked quick profile. A simulated USB check delivered previous, play/pause and next after video disconnect and the helper removed its sockets on EOF. Real ordinary launcher startup was then checked with the existing user Android 16 Play profile. The corrected host helper started, the identified guest reported sys.boot_completed=1, and the phone recorded approximately 29 to 30 accepted updates per second. The owner confirmed the Android picture and touch. The supervisor stderr log was empty at that point.

The installed library SHA256 values were:
- libfruitbridge.so: f2138f055de239ee3600c7809bcf873030ac864749d83e7f31f45bd37ad38cec
- libfruitbridge_supervisor.so: 0af9c44e4822d77596791a76410658164bcb26912dcde827503edbc8e8010658

Real background music commands, physical mode, orderly shutdown and the full restart gate remain to be validated on this correction.

### Background volume correction

Top-row 3 and 4 formerly used the visible phone's frame connection. In the next candidate they use the same authenticated provider media socket as 5, 6 and 7. The virtual provider retains its Android volume adjustment path; the physical provider sends the Android volume key to its verified USB serial. The old touch packets remain accepted for compatibility.

Both catalog crates built with Cargo quick, locked and offline. A simulated provider received all five commands in order after the video connection was closed. The real launcher session again booted the identified virtual guest and painted Android. While no further video updates were arriving, the guest's audio diagnostics recorded both ADJUST_RAISE and ADJUST_LOWER for STREAM_MUSIC, and the observed speaker index moved from 10 to 12. The owner subsequently confirmed that all five controls worked. Physical-device acceptance remains separate.

The previous host-helper session left no owned provider, emulator or audio process after exit, but its runtime directory remained when the launcher was closed. The directory was archived after verifying those processes had exited. Complete shutdown cleanup and restart acceptance remain pending.

Installed library SHA256:
- libfruitbridge.so: 3daf1794c59dda96af0c01e10461c929cc00e3e34d8accd30513228c2120ed0f
- libfruitbridge_supervisor.so: 47c501ee5eff8f901afde03d518348e1415606f80600d99f50ac89fb16038c82


### Supervisor termination follow-up

The owner confirmed all controls with the background volume candidate. After exit, its owned processes were gone, but the title-scoped socket directory was still present. A direct isolated SIGTERM test reproduced this: the previous supervisor exited with status -15 and retained the directory. The correction handles SIGTERM and SIGINT on the attached supervisor and exits its selection loop through the same provider shutdown and socket cleanup used for EOF. The providers ignore a second SIGTERM once they begin unwinding. Abrupt uncatchable termination can still leave runtime names; the session remains scoped to its own PID.

With a simulated selected USB provider, the corrected attached supervisor exited successfully and removed its session directory in each of three cases: lifetime pipe EOF, SIGTERM, and SIGINT. Only the supervisor setup scripts changed; the two installed native binary hashes are the same as the background volume candidate. Actual close of the game and launcher is still a separate acceptance check.


In the combined real test with the signal-handling candidate, the owner confirmed that both modes worked through the normal launcher. The private supervisor log recorded scrcpy on the authorized USB device; the virtual guest also booted and produced frames. All title-owned provider, supervisor and emulator processes were gone after exit. The socket directory still remained.

PengVIn bd66bedc enforces SUSPEND_DEADLINE = 1 second and EXIT_DEADLINE = 4 seconds in psm.rs and kills the title process group after title exit in run/child.rs. A graceful guest power-off can exceed those limits. The next setup-only correction closes listeners and removes the private IPC names before waiting on provider shutdown. The runtime can still interrupt an orderly emulator power-off or filesystem cleanup with SIGKILL. Userdata persistence is established over successful reboots; a guaranteed graceful shutdown under forced termination is not established. The mod does not change PengVIn's process group or network isolation.

In the isolated follow-up with a selected simulated provider, early IPC retirement took 0.040 seconds on lifetime pipe EOF and 0.200 seconds on SIGTERM; the provider exited in both cases. This validates the changed ordering. It does not extend the title's exit deadline.


### Complete 0.1.2 installer and updated catalog base

The standalone review archive now installs both native mods and shared provider tools, matching the catalog architecture. The archive contains the exact native libraries verified in the background volume and combined device tests. Its scripts include the early IPC retirement correction. An isolated install with an existing prepared Play profile and the pinned official scrcpy archive passed file verification, created both native mod directories, required no desktop shortcut, and uninstalled while retaining the Android profile. The builder also completed a separate compilation from the external catalog SDK. Rebuild hashes can differ; the rebuilt libraries are not used in the owner-tested package.

The refreshed catalog is based on community main 2edb51e24b39f2df41ab52ca84e1fa1e042b99a0. Both native crates compiled against this base with locked offline Cargo. The release packages do not establish three consecutive restarts with the final setup scripts or guarantee graceful guest shutdown if PengVIn forcibly ends the process group.

## 0.1.3 catalog review

The catalog source compiled against main at f3ec0e14786e1981fb9481d2fe420dad84fb577f. A previously isolated API 36 guest booted in 22.0 seconds with a loopback-only private ADB server, verified its emulator identity and Play Store package, and returned a 512 × 1024 screenshot. The guest powered off in 3.6 seconds outside the title. The original system ADB PID remained alive. Both temporary PipeWire sinks disappeared on owner exit, including an independent forced client termination test. The native title now releases its lifetime pipe without joining child processes. The catalog maintainer has been asked about a bounded host-managed shutdown grace period; guest power-off timing inside the launcher still needs confirmation. Previous owner validation applies to the earlier binaries.

The owner verified the 0.1.3 candidate in PengVIn bd66bedcb0c3-fe183255 with VISE 0.9.1 after a clean installation using an isolated existing API 36 profile. Image, touch and media controls worked. Fifteen five-second samples reported 29.20–30.00 accepted video updates per second (mean 29.79); these are the phone video updates, not game presentation FPS. The installed native SHA256 digests were:

- libfruitbridge.so: 3d209550a519ed752f813ffce69abc89884f18f215591271bc06497a082865fb
- libfruitbridge_supervisor.so: 118c7ed3e0aa1da4a5e590b2c933ebc781b4e0abf7e482893300e2bfbbd30504

A first launch with the isolated VISE manifest disabled was corrected in the test's mod settings. A second launch exposed an invalid unbuffered text-mode log open in the supervisor; the final package opens the log in binary mode before redirecting stdout/stderr. The explicit mod folder option was used on the final run. The owner closed the title normally; the title returned status 0, its private IPC directory disappeared, and all recorded child PIDs and the temporary PipeWire sinks were gone. The pre-existing host ADB remained running. The emulator log lacks evidence of completion of guest power-off before the host process group exited. Physical USB capture and three-restart stability need separate validation for these changed binaries.

## 0.1.4 audio and hotkey candidate

Built both native libraries with the current PengVIn catalog SDK at d89d9d2. An isolated API 36 guest used the actual microphone control socket, with a synthetic 440 Hz PipeWire source and an authorized test peer. The guest AAudio receiver received signal in 299 of 300 twenty-millisecond blocks (49, 50, 50, 50, 50, 50 blocks per second). After mute all 300 blocks were silent by the same threshold. The guest started with its microphone gate disabled. Host stream endpoint verification preceded guest enablement. No personal microphone was recorded.

The emulator console reported unlimited download/upload rates (0 bits/s configured) and 0 ms artificial network latency with explicit full-speed/no-delay flags. Three guest HTTP requests to the Google connectivity-check endpoint returned HTTP 204 in 0.125, 0.129 and 0.139 seconds including ADB command overhead. Three host requests to the same HTTP endpoint took 0.307, 0.354 and 0.618 seconds in a separate interval. These are endpoint response times, not a general throughput or call-latency benchmark. No DNS, VPN or host network configuration was changed.

The candidate package installed in an isolated PengVIn configuration and both native mods and VISE loaded on the reference runtime. The supervisor created physical and virtual endpoints. Physical USB playback, the actual Fluxer application, conditional hotkey consumption and visual behavior require the owner session before release. Previous confirmed functionality remains in the published 0.1.3 binaries.

Candidate library SHA256 values:
- libfruitbridge.so: f5594350ecf93bb29f6ead00ca8170f80a508cf0eaf3d193319cb2571139f74b
- libfruitbridge_supervisor.so: 351aaa8a966dfb73f1814f7a19acc81c26ce18f876719b6435fc9e5948b44db3

### Owner test and follow-up

The owner confirmed the new hotkeys and reported two failures. Physical Android failed before video startup because direct_touch.py imported touch.py, which the package allowlist omitted. The dependency is restored and the extracted helper import passes. The isolated installation received only that missing source file, allowing a subsequent USB test without changing the compiled libraries.

For the virtual call, the owner reported that reception quality was good in Fluxer web but outgoing voice stopped after a short time in both the browser and native app. The native app's call playback sounded poor. During a failed web call, the guest microphone gate remained enabled, the verified Corsair capture and private input playback streams remained active, and QEMU's capture stream remained uncorked. The Android voice-communication input thread read frames continuously at 8 kHz. A private-monitor amplitude check and Android HAL signal-power history showed voice reaching Android (approximately -20 to -29 dBFS in voiced blocks) without storing audio. The owner noted a brief recovery when toggling mute within Fluxer. These observations locate the reported loss downstream of the verified host-to-guest transport. Fluxer's official noise-suppression guide describes speech cutoffs and provides a Direct input option; a controlled application setting comparison was requested. No application compatibility claim is made yet.

After selecting Direct input in Fluxer web, Android switched from MODE_IN_COMMUNICATION, 8 kHz VOICE_COMMUNICATION to MODE_NORMAL, 48 kHz MIC. The capture ran continuously for over a minute and the owner confirmed continuous outgoing speech. The owner also confirmed the call remained bidirectional with the in-game phone stowed while Chrome stayed in the foreground inside Android. Switching to another Android app stopped Chrome's recording according to Android recording history (silenced and then stopped), while incoming call audio remained audible. The owner reported the native Fluxer app's lower quality. The earlier Fluxer APK analysis in the private multimedia record identified the emulator-specific 8 kHz WebRTC defaults; the current in-call Android observations are consistent with that limitation. No app, Android permission or system image was modified to bypass its background behavior.

After restoring touch.py in the isolated test package, the physical Vivo Android 17 device produced native handset frames, and scrcpy opened an active 48 kHz stereo PC playback stream. The owner confirmed the USB mode was working. The test logs also recorded USB detach/reconnect and automatic audio client restart. The owner requested a lower Android screen brightness. The revised renderer applies a host-managed brightness value at source-frame conversion, with a default of 75% and allowed range 35–100%, retaining alpha and mild desaturation. No changes were made to the verified hotkey or provider transport logic for this adjustment.

### Pre-connected USB and pause-menu follow-up

The owner confirmed the revised brightness. They reported that a USB phone already connected before choosing Physical Android required toggling USB debugging and reconnecting, and that pausing the title while FruitBridge was open blocked the pause UI's accept action.

The USB issue is addressed by querying an existing local ADB daemon's protocol and device list using its raw host protocol, without starting or restarting it. Physical mode borrows a compatible existing server; Virtual Android still starts a private daemon. Device queries use the same raw endpoint, and only authorized selected USB serials receive commands. With the user's Vivo left attached after the test title exited, the system daemon on port 5037 owned the phone. The candidate borrowed it, confirmed the selected authorized USB row, executed a read-only selected-device get-state command successfully, and left the external daemon intact.

The handset suppression was applied to frontend accept/direction controls on every script tick. The candidate reads the runtime pause-state flags and releases handset input and video during pause, preserving Android/audio lifetime. On unpause it reacquires the session if the handset remains open and requires a fresh frame. The raw hotkey and mouse paths respect the same pause state. The actual pause menu and pre-connected physical rendering require the grouped in-game check.

The final grouped game check used native SHA256 f7bddc4c1828869c5352b96b2754aaa197bebda5f89616614c882990073ec7a0 and supervisor SHA256 351aaa8a966dfb73f1814f7a19acc81c26ce18f876719b6435fc9e5948b44db3. On the installed PengVIn bd66bedcb0c3-fe183255 and VISE 0.9.1, the owner left the Vivo connected before launch and confirmed Physical Android functioned without a cable or debugging reset. The log recorded use of the existing compatible local ADB server and its audio client. The pre-existing ADB daemon remained alive. The owner then confirmed the virtual-provider pause-menu test, including Enter/X selection. VISE logged pause-menu input release and post-pause phone resumption on both observed cycles, with fresh native video updates after resumption. The previously verified touch, brightness, audio, call configuration and configurable hotkeys were retained. This is a successful grouped functional test rather than a new three-restart/performance benchmark.

The owner separately confirmed Subway Surfers launched and was playable in the 0.1.4 Virtual Android session. This is an owner-reported functional game test, with no metrics or compatibility claim for other titles. The owner requested that the public description retain the remaining calling limitations and document the verified full-speed/no-delay network configuration.

## 0.1.4 compatibility follow-up (2026-12-22)

After updating PengVIn to `2aba0df3a036-90b0d47d` (main `2aba0df3a036603e61fdfbdd8408781f5c2bd4c9`), with VISE 0.9.5 and ViceHook 0.28.1 on the existing Nobara system, the owner removed FruitBridge through the launcher. Both published 0.1.4 libraries were reinstalled directly from the verified release archive. The installed hashes matched the published native SHA256 `f7bddc4c1828869c5352b96b2754aaa197bebda5f89616614c882990073ec7a0` and supervisor SHA256 `351aaa8a966dfb73f1814f7a19acc81c26ce18f876719b6435fc9e5948b44db3`. The Android profile and existing scrcpy tools were retained. The owner subsequently confirmed that FruitBridge worked in game on the updated build. This was a functional compatibility check using an existing setup. A clean installer run with VISE 0.9.5, separate feature-by-feature regression checks, and a new performance benchmark remain unmeasured. The published installer version check still lists VISE 0.8.0, 0.9.0 and 0.9.1.

## 0.1.5 microphone stall (2026-12-22)

The owner reported that callers stopped hearing them after leaving and re-entering the calling app, while the host level meter kept moving. Android's input level history froze in both the browser and Fluxer calls. Pausing the lab emulator for 0.15 s reproduced the same frozen history: the guest capture stream overran, every later read failed, and the app received silence until its input was reopened. What pauses the emulator in game was not identified.

The provider now watches for that read error while the virtual microphone is on and reopens the input. In the lab, sound returned in 5 of 5 stalls in Chrome, two of them in the background, and 2 of 2 in a native recording app. With candidate-015-12 the owner confirmed a call of 3 to 4 minutes in game without a cut. The native Fluxer app still sounds low-quality. The public WebRTC source returns 8000 Hz whenever the device hardware is goldfish or ranchu; an app can override that with `JavaAudioDeviceModule.Builder.setSampleRate`. FruitBridge does not disguise the emulator.

### Owner results and open gates for 0.1.5

On PengVIn `8c15f8748c80-1e878820`, VISE 0.9.5 and ViceHook 0.28.1, the owner confirmed the large window (0), its keyboard and controller input, landscape apps (9), the selfie view, and calls. They played Minecraft in the large window with a controller. A screenshot from the owner shows the rear camera in landscape. Three consecutive game restarts and game performance were not measured for this version. VISE 0.9.7 was not tested. The front camera showed solid magenta in about 1 of 25 lab openings; the cause is unknown.

## Catalog review fixes after 0.1.5 (2026-12-22)

Catalog request 73 reported that Virtual Android stops after boot when FFmpeg offers neither `libx264` nor `libopenh264`. The lab reproduced it with the 0.1.5 provider (`TypeError` in `guest()`). With the fix the same lab guest boots, the provider stays up, logs that cameras are unavailable and exits cleanly.

Camera pictures now carry the lens and sequence they were requested with, and the mod collects captures only while its own request is pending. Muting the microphone runs every cleanup step even if one fails (8 of 8 simulated cases). The seven unit tests pass against the catalog SDK. The rear camera was later used in game with 0.1.6; switching to the front camera was not.

## 0.1.6 landscape phone (2026-12-22)

The hooked function and the entity lookup match the owner's 1.0.2.1 executable byte for byte. Unit tests cover the rotation in both directions and the reference format. The USB filter was tested with generated portrait, landscape and portrait H.264: orientation, landscape mark and touch mapping were correct. No physical phone was used for that test.

With candidate-016-1 on PengVIn `8c15f8748c80-1e878820` and VISE 0.9.5, screenshots from the owner show the turned phone in Virtual Android (YouTube, Minecraft) and with a USB phone (YouTube), upright and clear of the hand, and the large window in portrait and landscape. The log also shows a rear camera session of 643 pictures. The front camera, three game restarts in a row, game performance and VISE 0.9.7 were not checked for 0.1.6.

## 0.1.7 emulator CPU use (2026-12-23)

The owner reported stutter in the game while Virtual Android runs. In a lab guest with Emulator 37.3.10 on the RX 9070 XT, an animated page in Chrome froze within seconds on every boot with the 0.1.6 settings. A gfxstream render thread and a virtual CPU then stayed busy until Chrome was closed.

| Lab guest, 60 captures/s | New pictures/s, first and second 6 s | Emulator CPU (% of one core) | After Home |
|---|---:|---:|---:|
| 0.1.6 settings | 30.8 / 0 | 212 / 224 | 209 |
| `-feature -VulkanQueueSubmitWithCommands` | 58.8 / 59.1 | 156 / 69 | 16 |
| `-feature -Vulkan` | 58.8 / 59.1 | 95 / 56 | 19 |

0.1.7 uses the second row, which keeps Vulkan for apps. A synthetic eight-thread load, standing in for a game limited by the CPU, ran at 60 to 61 FPS alone, 54 to 56 FPS beside the 0.1.6 guest and 58 to 59 FPS beside the 0.1.7 guest. Lowering the emulator's priority to nice 5 or 10 did not help and is not used. The real game has not been measured with this change.

The microphone loop was tested with simulated devices: after a failing cleanup the gate closed and the key worked again.

### Video memory

The owner still noticed stutter with candidate-017-1 and then played without both mods, with the same settings but a different route. PengVIn's log reported tight video memory in 106 of 113 samples with the mods (1,416 postponed placements) and 6 of 126 without them (11). The tight period began in the second in which Android was started. Of nine runs with Android, two were tight almost throughout after its start, three partly and four never, so Android is a likely trigger and not the only cause.

In the lab the emulator held 166 to 239 MiB on the RX 9070 XT. On the Ryzen 7 7700's integrated GPU it held 12 MiB there. Both ran a 3D test page at 58 new pictures/s with about the same CPU use. candidate-017-2 selects the integrated GPU by itself.

The owner then drove around the game world with candidate-017-2 on 23 December, with the same settings, and said that it felt good. The emulator's log shows the integrated GPU in use. Video memory was tight in 23 of 96 samples, with 1 postponed placement. Both virtual cameras were opened in this eight-minute session. The owner confirmed that everything else in Android worked, including the front camera. The route was not the same as before, and no frame-time capture was made, so single stutters were not counted.

PCs without a second GPU keep Android on the main card. Two alternatives were measured in the lab on 23 December and rejected. Software rendering used no video memory, but a 3D test page took 1105 % CPU instead of 75 % and fell from 58 to 41 pictures/s. Advertising a 64 MiB card to the emulator changed nothing (170 to 244 MiB). The kernel's video memory limit is not available to user services without administrator rights.

On 23 December the owner played for about 15 minutes with candidate-017-3 and Android forced onto the RX 9070 XT, and felt no stutter. Video memory was tight in 31 of 191 samples, with 133 postponed placements. The owner believes that a browser with many open tabs caused the earlier stutter. The browser's memory use was not measured during those sessions, so this is a likely contributor and not a confirmed cause. The guides now advise closing the browser and other apps that use the card.

The owner then opened a 17-minute session with candidate-017-4 and Android again forced onto the RX 9070 XT. The log shows a steady 120 FPS menu or pause screen for about 14 of those minutes and only about two and a half minutes of play, so this session says little about stutter. Video memory was tight in 9 of 201 samples, with no postponed placements, and the front camera was opened. The owner had confirmed that the notice was readable in candidate-017-3, raised no problem with its new last two lines, and then authorized the 0.1.7 release. The released package has the same program files as candidate-017-4. Three restarts in a row and VISE 0.9.7 were not tested.
