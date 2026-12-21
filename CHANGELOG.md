# FruitBridge for PengVIn

## 0.1.3

- Declare GPL-3.0-or-later for FruitBridge's original code and include third-party notices.
- Use configurable host media and microphone actions that do not consume game input.
- Isolate each provider's ADB server and use lifetime-bound PipeWire audio devices.
- Release the supervisor lifetime pipe without blocking title shutdown.
- Report failed virtual startup in the phone instead of repeatedly restarting the guest.
- Avoid cloning each rendered video frame just to draw the touch cursor.
- Streamline the catalog recipes and setup files.

## 0.1.2

- Use a physical USB phone or persistent Virtual Android with Google Play on the native iFruit handset.
- Includes touch controls, provider selection, background audio, microphone selection and persistent Android userdata.
- Full installer with English and Spanish guides and separate Android setup.

- Split the catalog UI and title-scoped supervisor into separate mods.
- Start the supervisor through PengVIn’s manifest-authorized program helper so Android and ADB can use the host network while the game stays isolated.
- Add focused top-row volume and music controls (3 through 7) for the current Android provider, including when the handset is hidden.
- Route supervisor termination signals through provider shutdown and socket cleanup.
