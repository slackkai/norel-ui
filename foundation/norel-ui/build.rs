#![forbid(unsafe_code)]

use std::{env, fs, path::PathBuf, process};

const MANIFEST_XML: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n",
    "<assembly xmlns=\"urn:schemas-microsoft-com:asm.v1\" manifestVersion=\"1.0\" ",
    "xmlns:asmv3=\"urn:schemas-microsoft-com:asm.v3\">\n",
    "<compatibility xmlns=\"urn:schemas-microsoft-com:compatibility.v1\"><application>",
    "<supportedOS Id=\"{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}\" /></application></compatibility>\n",
    "<asmv3:application><asmv3:windowsSettings>",
    "<dpiAware xmlns=\"http://schemas.microsoft.com/SMI/2005/WindowsSettings\">true/pm</dpiAware>",
    "<dpiAwareness xmlns=\"http://schemas.microsoft.com/SMI/2016/WindowsSettings\">PerMonitorV2",
    "</dpiAwareness><heapType xmlns=\"http://schemas.microsoft.com/SMI/2020/WindowsSettings\">",
    "SegmentHeap</heapType></asmv3:windowsSettings></asmv3:application>\n",
    "<dependency><dependentAssembly><assemblyIdentity type=\"win32\" ",
    "name=\"Microsoft.Windows.Common-Controls\" version=\"6.0.0.0\" processorArchitecture=\"*\" ",
    "publicKeyToken=\"6595b64144ccf1df\" language=\"*\" /></dependentAssembly></dependency>\n",
    "</assembly>\n",
);

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=examples");
    let win_msvc = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let fast_only = env::var_os("CARGO_FEATURE_BACKEND_GPUI_FAST").is_some()
        && env::var_os("CARGO_FEATURE_BACKEND_GPUI_PRE").is_none();
    let has_ex = fs::read_dir("examples").ok().is_some_and(|d| {
        d.flatten()
            .any(|e| e.path().extension().is_some_and(|x| x == "rs"))
    });
    if win_msvc && has_ex {
        // Match macOS/Linux 8 MiB desktop main-thread stack reserve for heavy DockArea/Diff
        // example binaries (`desktop_workspace`, etc.) on Windows MSVC.
        println!("cargo:rustc-link-arg-examples=/STACK:8388608");
    }
    if win_msvc && fast_only && has_ex {
        let Some(out_dir) = env::var_os("OUT_DIR").map(PathBuf::from) else {
            println!("cargo:warning=OUT_DIR is not set; cannot write Windows examples manifest");
            process::exit(1);
        };
        let path = out_dir.join("norel-ui-examples.manifest");
        if let Err(err) = fs::write(&path, MANIFEST_XML) {
            println!("cargo:warning=failed to write Windows examples manifest: {err}");
            process::exit(1);
        }
        let m = path.display();
        println!("cargo:rustc-link-arg-examples=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-examples=/MANIFESTINPUT:{m}");
    }
}
