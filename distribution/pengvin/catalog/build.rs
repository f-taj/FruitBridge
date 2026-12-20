use std::{env, path::PathBuf, process::Command};

fn main() {
    let obj = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("probe.o");
    let include = "../vise-bridge/sdk/include";
    println!("cargo:rerun-if-changed=src/probe.cpp");
    println!("cargo:rerun-if-changed={include}");
    println!("cargo:rerun-if-env-changed=CXX");
    let compiler = env::var("CXX").unwrap_or_else(|_| "c++".into());
    let mut words = compiler.split_whitespace();
    let status = Command::new(words.next().expect("empty CXX"))
        .args(words)
        .args(["-std=c++20", "-O2", "-fPIC", "-I", include])
        .arg(format!("-DFRUITBRIDGE_VERSION=\"{}\"", env!("CARGO_PKG_VERSION")))
        .args(["-c", "src/probe.cpp", "-o"]).arg(&obj)
        .status().expect("could not run C++ compiler");
    assert!(status.success(), "compiling FruitBridge VISE entry failed");
    println!("cargo:rustc-link-arg={}", obj.display());
    println!("cargo:rustc-link-lib=dylib=stdc++");
}
