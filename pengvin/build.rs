use std::{env, path::PathBuf, process::Command};

fn main() {
    let object = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("vise.o");
    for changed in ["src/vise.cpp", "include", "../vise-bridge/sdk/include"] {
        println!("cargo:rerun-if-changed={changed}");
    }
    println!("cargo:rerun-if-env-changed=CXX");
    let compiler = env::var("CXX").unwrap_or_else(|_| "c++".into());
    let mut words = compiler.split_whitespace();
    let status = Command::new(words.next().expect("empty CXX"))
        .args(words)
        .args(["-std=c++20", "-O2", "-fPIC", "-Wall", "-Wextra", "-I", "../vise-bridge/sdk/include", "-I", "include"])
        .args(["-c", "src/vise.cpp", "-o"])
        .arg(&object)
        .status()
        .expect("could not run the C++ compiler");
    assert!(status.success(), "compiling the VISE side failed");
    println!("cargo:rustc-link-arg={}", object.display());
    println!("cargo:rustc-link-lib=dylib=stdc++");
}
