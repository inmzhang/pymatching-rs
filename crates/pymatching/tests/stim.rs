use std::{
    path::{Path, PathBuf},
    str::FromStr,
    time::{SystemTime, UNIX_EPOCH},
};

use pymatching::Matching;

fn write_temp_stim_file(contents: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "pymatching-rs-stim-test-{}-{}.stim",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&path, contents).unwrap();
    path
}

#[test]
fn try_from_detector_error_model_builds_matching() {
    let dem = stim::DetectorErrorModel::from_str("error(0.1) D0 D1 L0\nerror(0.05) D1\n").unwrap();

    let matching = Matching::try_from(&dem).unwrap();
    assert!(matching.num_edges() >= 2);
}

#[test]
fn try_from_stim_circuit_builds_matching() {
    let circuit = stim::Circuit::from_str("R 0\nM 0\nDETECTOR rec[-1]\n").unwrap();

    let matching = Matching::try_from(&circuit).unwrap();
    assert!(matching.num_nodes() >= 1);
}

#[test]
fn from_detector_error_model_file_reads_from_path() {
    let path = Path::new("tests/data/repetition_code.dem");
    let matching = Matching::from_detector_error_model_file(path).unwrap();
    assert!(matching.num_edges() > 0);
}

#[test]
fn from_stim_circuit_file_reads_from_path() {
    let path = write_temp_stim_file("X_ERROR(0.125) 0\nM 0\nDETECTOR rec[-1]\n");

    let matching = Matching::from_stim_circuit_file(&path).unwrap();

    std::fs::remove_file(path).unwrap();
    assert!(matching.num_edges() > 0);
}

#[test]
fn from_detector_error_model_with_options_can_enable_correlations() {
    let dem = stim::DetectorErrorModel::from_str("error(0.1) D0 D1 L0\nerror(0.05) D1\n").unwrap();

    let matching = Matching::from_detector_error_model_with_options(&dem, true).unwrap();

    assert!(matching.num_edges() >= 2);
}
