use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const PINNED_PYMATCHING_COMMIT: &str = "c60642af5a5b342d633e2e2b818b9fdb9696e828";

fn main() {
    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("missing CARGO_MANIFEST_DIR"));
    let include_dir = manifest_dir.join("include");
    let smoke_source = manifest_dir.join("src/ffi/smoke.cc");
    let matching_source = manifest_dir.join("src/ffi/matching.cc");
    let search_graph_source =
        manifest_dir.join("vendor/pymatching/src/pymatching/sparse_blossom/search/search_graph.cc");
    let source_list = manifest_dir.join("vendor/pymatching_source_files.txt");
    let bridge_source = manifest_dir.join("src/lib.rs");
    let build_script = manifest_dir.join("build.rs");

    println!("cargo:rerun-if-changed={}", build_script.display());
    println!(
        "cargo:rerun-if-changed={}",
        include_dir.join("pymatching_rs_bridge.h").display()
    );
    println!("cargo:rerun-if-changed={}", bridge_source.display());
    println!("cargo:rerun-if-changed={}", smoke_source.display());
    println!("cargo:rerun-if-changed={}", matching_source.display());
    println!("cargo:rerun-if-changed={}", search_graph_source.display());
    println!("cargo:rerun-if-changed={}", source_list.display());
    println!("cargo:rerun-if-env-changed=PYMATCHING_RS_VENDOR_DIR");
    println!("cargo:rerun-if-env-changed=PYMATCHING_RS_STIM_VENDOR_DIR");

    let (vendor_dir, vendor_mode) = resolve_vendor_dir(&manifest_dir);
    let stim_vendor_dir = PathBuf::from(env::var("PYMATCHING_RS_STIM_VENDOR_DIR").expect(
        "missing PYMATCHING_RS_STIM_VENDOR_DIR; set it to the stim-cxx vendor/stim directory so this build can find src/stim.h and the rest of Stim's src tree",
    ));
    let vendor_sources = collect_vendor_sources(&vendor_dir, &source_list);

    let mut build = cxx_build::bridge(bridge_source);
    build.std("c++20");
    build.include(&include_dir);
    build.include(&vendor_dir);
    build.include(vendor_dir.join("src"));
    build.include(stim_vendor_dir.join("src"));
    build.file(&smoke_source);
    build.file(&matching_source);
    build.file(&search_graph_source);
    for source in &vendor_sources {
        build.file(source);
    }
    build.compile("pymatching-cxx-bridge");

    println!("cargo:rustc-env=PYMATCHING_RS_CXX_STANDARD=c++20");
    println!(
        "cargo:rustc-env=PYMATCHING_RS_TARGET={}",
        env::var("TARGET").expect("missing TARGET")
    );
    println!("cargo:rustc-env=PYMATCHING_RS_VENDOR_PYMATCHING_MODE={vendor_mode}");
    println!(
        "cargo:rustc-env=PYMATCHING_RS_VENDOR_PYMATCHING_DIR={}",
        vendor_dir.display()
    );
    println!("cargo:rustc-env=PYMATCHING_RS_PINNED_PYMATCHING_COMMIT={PINNED_PYMATCHING_COMMIT}");
}

fn resolve_vendor_dir(manifest_dir: &Path) -> (PathBuf, &'static str) {
    if let Ok(override_dir) = env::var("PYMATCHING_RS_VENDOR_DIR") {
        return (PathBuf::from(override_dir), "override");
    }

    let workspace_vendor_dir = manifest_dir.join("vendor/pymatching");
    if workspace_vendor_dir.exists() {
        return (workspace_vendor_dir, "workspace");
    }

    (workspace_vendor_dir, "packaged")
}

fn collect_vendor_sources(vendor_dir: &Path, source_list: &Path) -> Vec<PathBuf> {
    fs::read_to_string(source_list)
        .expect("failed to read pymatching source list")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|relative| {
            let path = vendor_dir.join(relative);
            println!("cargo:rerun-if-changed={}", path.display());
            path
        })
        .collect()
}
