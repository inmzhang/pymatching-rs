#![cfg(target_os = "linux")]

use pymatching_cxx::{build_metadata, SmokeProbe};

#[test]
fn linux_smoke_reports_bridge_state_and_links_cpp() {
    let metadata = build_metadata();
    assert_eq!(metadata.crate_name, "pymatching-cxx");
    assert_eq!(metadata.cxx_standard, "c++20");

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
