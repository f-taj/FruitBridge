# Building the PengVIn review candidate

Use Linux x86_64, Python 3.11+, GNU C++ with C++20, Rust with edition 2024 support and Cargo. The local reference used GCC 16.2.1 and rustc 1.100.1. For the standalone recipe, the reference SDK is the PengVIn mod-browser source tree at afd530f9, with sdk/pengvin-mod and vise-bridge/sdk/include. The separate PengVIn checkout at bd66bedcb0c35edd55cee7e90a3a0a9e207dce47 supplies its GPL license text. Obtain VISE revision 81f76bf for references/VISE/LICENSE. The local builder uses no private game executable or SDK binary. It links libstdc++ explicitly.

From the FruitBridge project root with the Cargo registry cache populated for distribution/pengvin/Cargo.lock, run:

```sh
python3 distribution/pengvin/build.py --sdk /path/to/mod-browser/source \
  --pengvin /path/to/PengVIn --out build/private-candidate
cd build/private-candidate
sha256sum -c SHA256SUMS
(cd FruitBridge-*-review && python3 install.py verify)
```

For a cold Cargo cache, add --fetch-crates to authorize Cargo to fetch the locked registry dependencies from crates.io. Each registry archive is checked against Cargo.lock. Source checkouts and registry notices must also be available to the packager. Each build uses a new output directory. The build generates the Rust manifest and expands the UI and native version from poc/pengvin/mod.toml. The archive is an install/review artifact. Original native sources are in source/, Python helpers in runtime/, and the actual Luau template in source/. The source/ directory is also a build root. Run the same command there with the pinned external toolchain and checkouts. The installed Rust toolchain needs its standard library copyright and license documentation. Before public binary delivery, provide a corresponding source release with the matching bridge, SDK, exact dependency versions and installation/build scripts. Verify the source release independently on a clean machine.

The launcher requires the existing PengVIn per-user install. The installer places the native mod under mods/fruitbridge-probe, matching the tested mod ID, enables no unrelated mods and does not edit the shared mod manager state. Selecting an existing user-provisioned virtual lab links it into the runtime. Uninstall preserves the external lab, user accounts and disk. The existing private Android lab is not a public provisioning recipe.

For maintainer review of a possible GitHub source tree, run `python3 distribution/pengvin/prepare_source_review.py --out build/github-source-review` from the full project checkout, with a new output path. This separate allowlist excludes compiled code, upstream implementations, guest files and private history. It retains the VISE attribution notice. The private native test archive must stay separate. Final license and source rights review remain publication gates.

For 0.1.1 catalog builds use the [PengVIn mod source recipe](pengvin-catalog-request.md). Browse compiles against its adjacent catalog SDK. Validation of the resulting binary is pending.
