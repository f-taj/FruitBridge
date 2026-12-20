# Sources consulted for PengVIn 0.1.1

| Source and revision | Role and terms |
|---|---|
| PengVIn community mod catalog (`pengvin-community/pengvin-community-mods`), main 9fc127a46835c16fa93ab171a62799c9c949a87a | Community maintainers. catalog.json, build.sh, the-contractor/Cargo.toml and SDK manifests establish the source and staging format. The generated overlay retains and extends upstream catalog/build files. The SDK declares GPL-3.0-or-later; vise-bridge declares GPL-3.0-or-later AND MIT. Preserve upstream notices and review file-specific terms before distribution. |
| PengVIn (`rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b`), bd66bedc | PengVIn contributors. apps/pengvin/src/mod_browser.rs defines standalone Cargo invocation, runtime assets, package and install receipt. Technical reference. |
| [VISE v0.9.1](https://github.com/letilav0/VISE/releases/tag/v0.9.1) and [ViceHook v0.25.0](https://github.com/0x000NULL/vicehook/releases/tag/v0.25.0) | Upstream releases reported by the official GitHub release APIs. catalog snapshot ships 0.9.0 and 0.20.0 respectively. FruitBridge uses VISE events and drawing APIs and links the PengVIn bridge. No ViceHook API dependency was identified. No runtime validation of the newer versions. VISE MIT notice retained. ViceHook release metadata is a reference only. |
| [FruitBridge v0.1.0](https://github.com/f-taj/FruitBridge/releases/tag/v0.1.0) | ftaj. Published tag c82ed59131cee99453a7c346f7bc6deb90b10f9e. Published native archive SHA256 ffd39f88af5511bc2199e3233e55dfec6eea60f336ce0dfbf1b773b337c023ca. Published source archive SHA256 20f8c6509ae755414b7028cac2018fc5af9365116ea2d73a2e05d6d0e8afce6f. Baseline only. |

Gboard physical keyboard toolbar: Zebra Technologies, support article 000033863 (October 22, 2025), confirms the Gboard physical keyboard setting on its devices. Technical reference only; no code or assets incorporated. [Support article](https://support.zebra.com/article/000033863)

For the 0.1.2 launcher fix, reviewed pengvin-mod/src/programs.rs, pengvin-loader/src/mods/programs.rs, pengvin-linux/src/programs.rs and apps/pengvin/src/title.rs at PengVIn bd66bedc. These document the supported ABI 1.4 program helper and manifest-declared network access. Technical reference; no additional upstream implementation copied.

Shutdown follow-up: reviewed PengVIn bd66bedc crates/pengvin-win32/src/psm.rs and apps/pengvin/src/run/child.rs. These establish the title suspend/exit deadlines and final process group termination. Technical reference for early retirement of the private IPC directory. No runtime source incorporated or changed.

Refreshed catalog source at 2edb51e24b39f2df41ab52ca84e1fa1e042b99a0 for the 0.1.2 submission. Both standalone Cargo recipes compiled against its adjacent SDK. The source change uses the same catalog staging format and upstream notices. Reference: PengVIn community mod catalog, main; current public fork is managed independently of the FruitBridge repository.
