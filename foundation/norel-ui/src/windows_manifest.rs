//! Shared Windows application manifest constant for `backend-gpui-fast` host binaries.
//!
//! `gpui-kit 0.12.0` enables `gpui-fast/windows-manifest-provided-by-host`, which suppresses
//! `gpui-fast`'s internal manifest embedding. On Windows MSVC, host executables built with
//! `backend-gpui-fast` must embed a manifest declaring ComCtl32 v6.0.0.0 (`TaskDialogIndirect`),
//! `PerMonitorV2` DPI awareness, and `SegmentHeap` to avoid loader error `0xC0000139`.

/// Canonical Windows application manifest XML for Norel GPUI desktop binaries.
///
/// Embed in a host crate's `build.rs` when targeting `windows` + `msvc` + `backend-gpui-fast`:
/// write to `OUT_DIR/app.manifest` and emit:
/// `println!("cargo:rustc-link-arg-bin=<bin>=/MANIFEST:EMBED");`
/// `println!("cargo:rustc-link-arg-bin=<bin>=/MANIFESTINPUT:{}", path.display());`
pub const WINDOWS_MANIFEST_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}" />
    </application>
  </compatibility>
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <heapType xmlns="http://schemas.microsoft.com/SMI/2020/WindowsSettings">SegmentHeap</heapType>
    </asmv3:windowsSettings>
  </asmv3:application>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity
        type="win32"
        name="Microsoft.Windows.Common-Controls"
        version="6.0.0.0"
        processorArchitecture="*"
        publicKeyToken="6595b64144ccf1df"
        language="*" />
    </dependentAssembly>
  </dependency>
</assembly>
"#;

/// Returns [`WINDOWS_MANIFEST_XML`] for host tooling and verification tests.
#[must_use]
pub const fn windows_manifest_xml() -> &'static str {
    WINDOWS_MANIFEST_XML
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_declares_comctl32_v6_dpi_and_segment_heap() {
        let xml = windows_manifest_xml();
        assert!(xml.contains("Microsoft.Windows.Common-Controls"));
        assert!(xml.contains("6.0.0.0"));
        assert!(xml.contains("PerMonitorV2"));
        assert!(xml.contains("SegmentHeap"));
    }
}
