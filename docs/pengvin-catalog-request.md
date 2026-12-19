# PengVIn catalog request draft

**Intended maintainer:** ftaj (GitHub account f-taj). **Proposed upstream:** https://github.com/f-taj/FruitBridge. Both the GitHub publication and the catalog request require explicit owner approval.

The [draft mod entry](../distribution/pengvin/catalog-entry.draft.json) uses the installed mod ID, library, manifest version and VISE dependency. Place the entry in the mods array of a schema_version 1 catalog only after agreement with its maintainers. The checked community catalog (afd530f9) uses the “Phone Apps” category; PengVIn's CatalogMod definition at bd66bedc accepts a string for hotkeys. ViceHook was installed on the tested system; the FruitBridge manifest declares VISE.

**Suggested request text:** “Please consider listing FruitBridge by ftaj under Phone Apps. It mirrors physical USB Android or a persistent local Android with Google Play on PengVIn’s native iFruit screen. Users supply the compatible image locally. FruitBridge does not host the ROM, the game or the Android toolchain. The per-user installer and FruitBridge launcher are required. The validated build, limitations and installation steps are documented in the upstream README.”

**Before submission:** confirm the upstream slug, approved source or artifact, license and maintainer contact. A source entry needs an actual buildable catalog path and recipe. A prebuilt entry needs a real authorized artifact and SHA256 as defined by the target loader; do not point it to the private test build. A catalog installation of just the native library cannot set up the supervisor, tools, private userdata or Android. Agree an installer handoff or supported catalog build integration first. No submission or external contact has taken place.

For local review use `FruitBridge-PengVIn-0.1.0-review.tar.gz`. Follow the [installer guide](../INSTALL.md) to run `import-rom` and then `install --virtual-lab` with the prepared profile. The installer copies the supervisor into the per-user runtime and creates **FruitBridge (PengVIn)** in the application menu. Use this entry to launch the game.
