#!/bin/sh
# Builds the mod for PengVIn. Leaves nothing in the source folders.
#   pengvin/build.sh <mod catalog checkout> <work folder> [test]
set -eu
here=$(cd "$(dirname "$0")" && pwd)
sdk=$(cd "$1" && pwd)
mkdir -p "$2/crate"
work=$(cd "$2" && pwd)
ln -sfn "$here/src" "$work/crate/src"
ln -sfn "$here/include" "$work/crate/include"
ln -sfn "$here/../receiver" "$work/receiver"
ln -sfn "$sdk/vise-bridge" "$work/vise-bridge"
cp "$here/build.rs" "$work/crate/"
sed "s#\"\.\./sdk/#\"$sdk/sdk/#; s#\"\.\./vise-bridge\"#\"$sdk/vise-bridge\"#" "$here/Cargo.toml" > "$work/crate/Cargo.toml"
export RUSTFLAGS="--remap-path-prefix=$HOME=home --remap-path-prefix=$work=src"
cd "$work/crate"
if [ "${3:-}" = test ]; then
    exec cargo test --target-dir "$work/target"
fi
cargo build --profile quick --target-dir "$work/target"
(cd "$here/../receiver" && cargo build --release --target-dir "$work/receiver-target")
echo "$work/target/quick/libfruitbridge.so"
echo "$work/receiver-target/release/fruitbridge"
