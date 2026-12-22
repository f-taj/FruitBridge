# Building FruitBridge for PengVIn

Use Linux x86_64, Python 3.11+, GCC C++20, Rust 1.100.1 and Cargo. The catalog SDK supplies pengvin-mod and vise-bridge. Use the PengVIn source checkout at bd66bedc for the GPL text. The 0.1.4 candidate binaries link the catalog SDK at [d89d9d25e4ea1b00b84b2d6c5697fe8970e32d49](https://git.gtahub.st/pengvin-community/pengvin-community-mods/src/commit/d89d9d25e4ea1b00b84b2d6c5697fe8970e32d49). The corresponding [pengvin-mod source](https://git.gtahub.st/pengvin-community/pengvin-community-mods/src/commit/d89d9d25e4ea1b00b84b2d6c5697fe8970e32d49/sdk/pengvin-mod) and [vise-bridge source](https://git.gtahub.st/pengvin-community/pengvin-community-mods/src/commit/d89d9d25e4ea1b00b84b2d6c5697fe8970e32d49/vise-bridge) are available at that revision. The locked registry dependencies are recorded in the two Cargo.lock files and are available from crates.io.

Build both native components using the same source layout as the catalog:

```bash
python3 distribution/pengvin/build.py --sdk /path/to/catalog-checkout --pengvin /path/to/PengVIn --out build/private-candidate
(cd build/private-candidate && sha256sum -c SHA256SUMS)
```

Use a populated locked Cargo cache; add --fetch-crates if necessary. To package an existing quick-profile catalog build after verifying its source files and lockfiles against the current FruitBridge sources, add `--catalog-build /path/to/catalog-build`. Keep the proven binaries only if their hashes match the recorded acceptance. See [the catalog recipe](pengvin-catalog-request.md). Binary rebuilds may include different build paths.

The complete installer contains mod/ and supervisor/ plus user setup scripts. It installs both native components into PengVIn's Mods folder, preserves the user's Android profile and leaves mod enablement to the launcher. The catalog's setup action installs only per-user tools. Source review files, build scripts, notices and SHA256 manifests accompany the package.

The public artifacts must preserve applicable notices and provide corresponding source for linked dependencies. External SDK tools, Android images, and user data stay outside the package. The GPL-3.0-or-later license and external image terms are documented in the notices and VIRTUAL_ANDROID.md.
