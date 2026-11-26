//! Precompiles the Metal shader into a `.metallib` when the Metal toolchain is
//! installed (`xcodebuild -downloadComponent MetalToolchain`). Otherwise, the
//! shader is compiled at runtime.

use std::path::PathBuf;
use std::process::Command;

fn xcrun(args: &[&str]) -> bool {
    Command::new("xcrun")
        .args(["-sdk", "macosx"])
        .args(args)
        .status()
        .is_ok_and(|s| s.success())
}

fn main() {
    println!("cargo::rustc-check-cfg=cfg(md5gpu_metallib)");
    println!("cargo::rerun-if-changed=src/md5.metal");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }

    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let air = out.join("md5.air");
    let lib = out.join("md5.metallib");

    let ok = xcrun(&[
        "metal",
        "-O3",
        "-c",
        "src/md5.metal",
        "-o",
        air.to_str().unwrap(),
    ]) && xcrun(&[
        "metallib",
        air.to_str().unwrap(),
        "-o",
        lib.to_str().unwrap(),
    ]);

    if ok {
        println!("cargo::rustc-cfg=md5gpu_metallib");
    } else {
        println!(
            "cargo::warning=Metal toolchain not found: the shader will be compiled at runtime"
        );
    }
}
