#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

const WINDOWS_MANIFEST_XML: &str = include_str!("resources/norel-studio.manifest");

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=resources/norel-studio.manifest");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let is_gpui_fast = env::var_os("CARGO_FEATURE_BACKEND_GPUI_FAST").is_some();
    let is_gpui_pre = env::var_os("CARGO_FEATURE_BACKEND_GPUI_PRE").is_some();

    // `gpui-kit` enables `gpui-fast/windows-manifest-provided-by-host`, so host
    // binaries on `backend-gpui-fast` must embed ComCtl32 v6 + PerMonitorV2 +
    // SegmentHeap to prevent `0xC0000139` (`TaskDialogIndirect`) at startup.
    // On `backend-gpui-pre`, `gpui-pre` embeds its own manifest resource.
    if target_os == "windows" && target_env == "msvc" {
        // Reserve an 8 MiB main-thread stack on Windows MSVC (matching macOS/Linux defaults
        // and GPUI desktop practice) as defense-in-depth for deep DockArea/Diff trees and
        // unoptimized debug builds; virtual reserve only (4 KiB initial commit).
        println!("cargo:rustc-link-arg=/STACK:8388608");
        if is_gpui_fast && !is_gpui_pre {
            embed_windows_manifest();
        }
    }
}

fn embed_windows_manifest() {
    let out_dir = match env::var_os("OUT_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => {
            println!("cargo:warning=OUT_DIR is not set; cannot write Windows manifest");
            process::exit(1);
        }
    };

    let manifest_path = out_dir.join("norel-studio.manifest");
    if let Err(err) = fs::write(&manifest_path, WINDOWS_MANIFEST_XML) {
        println!("cargo:warning=failed to write Windows manifest: {err}");
        process::exit(1);
    }

    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg=/MANIFESTINPUT:{}",
        manifest_path.display()
    );
}
