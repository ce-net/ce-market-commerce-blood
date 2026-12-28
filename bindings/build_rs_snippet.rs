//! Drop-in `build.rs` snippet for linking `ce-market-commerce-blood` (`libce_market_commerce.a`)
//! into any Rust `ce-net` / `ce://market` crate.
//!
//! Supports either:
//! 1. Prebuilt `CE_MARKET_COMMERCE_LIB_DIR` (ideal for CI / Linux offload builds with `BLOOD_CPU=generic`), or
//! 2. Automatic local rebuild via `blood build ce_market_commerce --release --opt 3 --emit staticlib`.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    if let Ok(prebuilt_dir) = env::var("CE_MARKET_COMMERCE_LIB_DIR") {
        println!("cargo:rustc-link-search=native={prebuilt_dir}");
        println!("cargo:rustc-link-lib=static=ce_market_commerce");
        println!("cargo:rerun-if-env-changed=CE_MARKET_COMMERCE_LIB_DIR");
        return;
    }

    let core_dir = env::var("CE_MARKET_COMMERCE_SRC_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("../ce-market-commerce-blood"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let out_lib = out_dir.join("libce_market_commerce.a");

    let mut cmd = Command::new(env::var("BLOOD_BIN").unwrap_or_else(|_| "blood".into()));
    cmd.current_dir(&core_dir)
        .args([
            "build",
            "ce_market_commerce",
            "--release",
            "--opt",
            "3",
            "--emit",
            "staticlib",
            "-o",
        ])
        .arg(&out_lib);

    if let Ok(target) = env::var("BLOOD_TARGET") {
        cmd.args(["--target", &target]);
    }
    let status = cmd.status().expect("failed to invoke `blood` compiler");
    assert!(status.success(), "blood staticlib build failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=ce_market_commerce");
    for file in [
        "package.blood",
        "src/money.blood",
        "src/listing.blood",
        "src/escrow.blood",
        "src/search.blood",
        "src/ffi.blood",
    ] {
        println!("cargo:rerun-if-changed={}", core_dir.join(file).display());
    }
}
