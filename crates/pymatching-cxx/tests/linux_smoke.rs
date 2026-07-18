#![cfg(target_os = "linux")]

use pymatching_cxx::{build_metadata, SmokeProbe};

#[test]
fn linux_smoke_reports_bridge_state_and_links_cpp() {
    let metadata = build_metadata();
    assert_eq!(metadata.crate_name, "pymatching-cxx");
    assert_eq!(metadata.cxx_standard, "c++20");
    if std::env::var_os("PYMATCHING_RS_PREBUILT_DIR").is_some() {
        assert_eq!(metadata.vendor_pymatching_mode, "prebuilt-dir");
    }

    let probe = SmokeProbe::new();
    assert!(probe.describe().contains("pymatching-cxx bridge smoke"));
    assert_eq!(probe.weighted_checksum(&[1, 2, 3, 4]), 30);
}

#[test]
fn linux_smoke_probe_default_matches_new() {
    let probe = SmokeProbe::default();
    assert!(probe.describe().contains("pymatching-cxx bridge smoke"));
    assert_eq!(probe.weighted_checksum(&[1, 2, 3, 4]), 30);
}
