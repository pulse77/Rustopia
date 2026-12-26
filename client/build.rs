// SPDX-License-Identifier: MIT
use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/ios_browser.m");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("ios") {
        return;
    }
    let target = env::var("TARGET").unwrap();
    let simulator = target.ends_with("-sim") || target.starts_with("x86_64");
    let sdk = if simulator {
        "iphonesimulator"
    } else {
        "iphoneos"
    };
    let arch = if target.starts_with("x86_64") {
        "x86_64"
    } else {
        "arm64"
    };
    let suffix = if simulator { "-simulator" } else { "" };
    let object = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("ios_browser.o");
    let status = Command::new("xcrun")
        .args([
            "--sdk",
            sdk,
            "clang",
            "-target",
            &format!("{arch}-apple-ios16.0{suffix}"),
            "-fobjc-arc",
            "-fblocks",
            "-c",
            "src/ios_browser.m",
            "-o",
        ])
        .arg(&object)
        .status()
        .expect("Xcode is required for iOS");
    assert!(status.success(), "iOS browser bridge compilation failed");
    println!("cargo:rustc-link-arg={}", object.display());
    for framework in ["Foundation", "UIKit", "AuthenticationServices"] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
}
