use std::{env, path::Path, path::PathBuf, process::Command};

/// The program that brings Android goes into the mod, so that there is one file to
/// install. It needs no other crates.
fn receiver(out: &Path) {
    let folder = ["crates/receiver", "../receiver"].into_iter().map(Path::new).find(|path| path.join("Cargo.toml").is_file()).expect("the receiver's source is missing");
    println!("cargo:rerun-if-changed={}", folder.join("src").display());
    println!("cargo:rerun-if-changed={}", folder.join("Cargo.toml").display());
    let target = out.join("receiver");
    let status = Command::new(env::var_os("CARGO").unwrap())
        .args(["build", "--release", "--locked", "--offline", "--manifest-path"])
        .arg(folder.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&target)
        .env_remove("CARGO_BUILD_TARGET")
        .status()
        .expect("could not run cargo");
    assert!(status.success(), "building the receiver failed");
    println!("cargo:rustc-env=FRUITBRIDGE_RECEIVER={}", target.join("release/fruitbridge").display());
}

fn main() {
    receiver(Path::new(&env::var_os("OUT_DIR").unwrap()));
    let object = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("vise.o");
    for changed in ["src/vise.cpp", "../vise-bridge/sdk/include"] {
        println!("cargo:rerun-if-changed={changed}");
    }
    println!("cargo:rerun-if-env-changed=CXX");
    let compiler = env::var("CXX").unwrap_or_else(|_| "c++".into());
    let mut words = compiler.split_whitespace();
    let status = Command::new(words.next().expect("empty CXX"))
        .args(words)
        .args(["-std=c++20", "-O2", "-fPIC", "-Wall", "-Wextra", "-I", "../vise-bridge/sdk/include"])
        .args(["-c", "src/vise.cpp", "-o"])
        .arg(&object)
        .status()
        .expect("could not run the C++ compiler");
    assert!(status.success(), "compiling the VISE side failed");
    println!("cargo:rustc-link-arg={}", object.display());
    println!("cargo:rustc-link-lib=dylib=stdc++");
}
