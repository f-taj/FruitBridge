# Build FruitBridge for PengVIn

You need Linux x86_64, Rust 1.100.1 and a C++20 compiler. The mod is built against PengVIn's mod SDK and `vise-bridge`, which are in the community mod catalog's repository. PengVIn keeps a copy of it in `~/.cache/PengVIn/mod-browser/source`.

```bash
pengvin/build.sh /path/to/pengvin-community-mods /path/to/work test   # the tests
pengvin/build.sh /path/to/pengvin-community-mods /path/to/work        # the mod
pengvin/package.sh /path/to/work /path/to/out                         # the archive and SHA256SUMS
cd receiver && cargo test                                             # the receiver's own tests
```

`build.sh` leaves nothing in the source folders. The mod's `build.rs` builds the receiver first and puts it inside `libfruitbridge.so`. The mod writes it to its own data folder when it starts. For development, a program at `receiver/fruitbridge` in the installed mod's folder is used instead.

The receiver has no dependencies. It is the same source for Windows: see [how the versions share their code](universal.md).

`pengvin/catalog.sh` makes the folder for the community mod catalog from the same files.
