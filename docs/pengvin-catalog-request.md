# PengVIn mod catalog integration for 0.1.1

FruitBridge 0.1.0 shipped as a standalone review archive. Browse expects a different layout. The proposed schema 1 source entry uses id and path `fruitbridge-probe`, standalone Cargo, C++ and the single dependency `vise`. There is no prebuilt URL in the entry.

## Prepare the catalog change

From the FruitBridge repository, run the following with a local checkout of the PengVIn mod catalog main branch. The exporter reads that checkout and writes a **new directory** with the modified catalog.json, build.sh and fruitbridge-probe source tree. Review the diff against the same upstream revision before integration. Regenerate against the destination branch if it moves.

```bash
python3 distribution/pengvin/prepare_catalog.py --catalog /path/to/pengvin-community-mods --out /path/to/new-overlay
```

In a disposable checkout of that same catalog revision, apply the overlay and build from the catalog root:

```bash
cp -a /path/to/new-overlay/. .
cargo build --locked --profile quick --manifest-path fruitbridge-probe/Cargo.toml
./build.sh target/mods-dist quick
tar -czf fruitbridge-probe-linux-x86_64.tar.gz -C target/mods-dist fruitbridge-probe
sha256sum fruitbridge-probe-linux-x86_64.tar.gz
```

The recipe compiles the Rust cdylib and VISE C++ entry against adjacent pengvin-mod and vise-bridge. Both Browse's source installer and the catalog build copy the native library, mod.toml, scripts, icon, README and setup directory. Only the catalog package has this layout. For future prebuilt metadata, use the actual catalog archive URL, byte count and SHA256 after building. The standalone install archive is a different format.

## Supervisor lifecycle

Browse stages mod files. It has no post-install callback for the desktop entry, permissions or private guest. The supervisor creates private Unix sockets in XDG_RUNTIME_DIR before spawning the title and passes their locations through its environment. Starting the existing launcher from inside the title would create another game process. Retain the explicit one-time setup described in the installed README. The launcher owns the provider children, stops them on mode switch and waits for cleanup on game exit. Per-user runtime, installation receipt and virtual userdata reside under XDG_DATA_HOME/fruitbridge-pengvin. The USB selection lives under XDG_CONFIG_HOME/fruitbridge. No sockets, serials, account data, image ZIP or binaries from the game are package inputs.

## Validation still required

Build both the Browse source and staged archive paths, install in a fresh XDG profile, try each provider and exit normally. Check the guest and supervisor exit, the original catalog receipt remains intact and uninstall preserves userdata. Check the missing-supervisor message with ordinary launch. The three-run record applies to 0.1.0.

## Next update: launcher integration

Plan two PengVIn mod catalog entries. FruitBridge Mod will require VISE and FruitBridge Supervisor. FruitBridge Supervisor will be independently installable from the launcher. The goal is to use the ordinary launcher while preserving user-selected Android configuration and orderly provider shutdown. The 0.1.1 launcher handoff still requires the experimental desktop entry. Before shipping the split, validate how the supervisor starts and how the running game discovers its sockets; installing a dependency alone does not start a process.
