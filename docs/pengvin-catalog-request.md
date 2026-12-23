# PengVIn mod catalog integration for 0.1.7

Browse uses its catalog source layout for both FruitBridge components. The proposed schema 1 source entry uses id and path `fruitbridge`, standalone Cargo, C++ and dependencies `vise` and `fruitbridge-supervisor`. There is no prebuilt URL in the entry.

## Prepare the catalog change

From the FruitBridge repository, run the following with a local checkout of the PengVIn mod catalog main branch. The exporter reads that checkout and writes a **new directory** with the modified catalog.json and both mod source trees. For the first listing it also adds the crates to Cargo.toml and build.sh. Use --update when both FruitBridge entries are already in the catalog. Review the diff against the same upstream revision before integration. Regenerate against the destination branch if it moves.

```bash
python3 distribution/pengvin/prepare_catalog.py --catalog /path/to/pengvin-community-mods --out /path/to/new-overlay --update
```

In a disposable checkout of that same catalog revision, apply the overlay and build from the catalog root:

```bash
cp -a /path/to/new-overlay/. .
cargo build --locked --profile quick --manifest-path fruitbridge-supervisor/Cargo.toml
cargo build --locked --profile quick --manifest-path fruitbridge/Cargo.toml
./build.sh target/mods-dist quick
tar -czf fruitbridge-linux-x86_64.tar.gz -C target/mods-dist fruitbridge
tar -czf fruitbridge-supervisor-linux-x86_64.tar.gz -C target/mods-dist fruitbridge-supervisor
sha256sum fruitbridge{,-supervisor}-linux-x86_64.tar.gz
```

The recipe compiles the Rust cdylib and VISE C++ entry against adjacent pengvin-mod and vise-bridge. Both Browse's source installer and the catalog build copy the native library, mod.toml, scripts, icon, README and setup directory. Only the catalog package has this layout. For future prebuilt metadata, use the actual catalog archive URL, byte count and SHA256 after building. The standalone install archive is a different format.

## Supervisor lifecycle

Browse installs the two native components. The separate supervisor mod starts an attached helper for this title only using the PengVIn programs API (ABI 1.4). Its manifest declares network access for Android and ADB. The title retains its network isolation. A private directory under XDG_RUNTIME_DIR uses the title PID. The helper watches its parent pipe for EOF, including abnormal title exit. If the legacy launcher already supplied sockets, the native supervisor defers to it. The current provider listens for media commands separately from capture, and it stops before the next provider starts.

One-time setup still installs or selects the provider tools and imports the user's own image. Follow the supervisor README. No ROM, private configuration, device serial, or game executable is part of either package. Validate normal launcher and game exit, media handling after stowing the phone in both modes, and guest persistence on the target build before release.
