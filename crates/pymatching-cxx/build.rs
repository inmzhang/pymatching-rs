use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const PINNED_PYMATCHING_COMMIT: &str = "c60642af5a5b342d633e2e2b818b9fdb9696e828";

fn env_is_true(name: &str) -> bool {
    matches!(
        env::var(name).as_deref(),
        Ok("1" | "true" | "TRUE" | "yes" | "YES" | "on" | "ON")
    )
}

fn prebuilt_names(target: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if target.ends_with("windows-msvc") {
        Some(("pymatching.lib", "pymatching", "lib"))
    } else if target.ends_with("unknown-linux-gnu") || target == "aarch64-apple-darwin" {
        Some(("libpymatching.a", "pymatching", "a"))
    } else {
        None
    }
}

fn release_asset_name(target: &str, extension: &str) -> String {
    format!("pymatching-cxx-libpymatching-{target}.{extension}")
}

fn release_asset_url(target: &str, extension: &str) -> String {
    let base = env::var("PYMATCHING_RS_PREBUILT_BASE_URL").unwrap_or_else(|_| {
        let repo = env::var("CARGO_PKG_REPOSITORY")
            .unwrap_or_else(|_| "https://github.com/inmzhang/pymatching-rs".to_owned())
            .trim_end_matches(".git")
            .to_owned();
        format!("{repo}/releases/download/v{}", env!("CARGO_PKG_VERSION"))
    });
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        release_asset_name(target, extension)
    )
}

fn expected_sha256(manifest_dir: &Path, asset_name: &str) -> Option<String> {
    let manifest = fs::read_to_string(manifest_dir.join("prebuilt-sha256.txt")).ok()?;
    manifest
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            Some((parts.next()?, parts.next()?))
        })
        .find_map(|(hash, name)| {
            (name == asset_name && hash.len() == 64).then(|| hash.to_ascii_lowercase())
        })
}

fn computed_sha256(path: &Path) -> Option<String> {
    let output = if cfg!(windows) {
        Command::new("certutil")
            .arg("-hashfile")
            .arg(path)
            .arg("SHA256")
            .output()
            .ok()?
    } else if cfg!(target_os = "macos") {
        Command::new("shasum")
            .arg("-a")
            .arg("256")
            .arg(path)
            .output()
            .ok()?
    } else {
        Command::new("sha256sum").arg(path).output().ok()?
    };
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .find(|part| part.len() == 64 && part.chars().all(|c| c.is_ascii_hexdigit()))
        .map(|part| part.to_ascii_lowercase())
}

fn copy_prebuilt_asset(source: &Path, out_dir: &Path, local_name: &str) -> Option<PathBuf> {
    let cache_dir = out_dir.join("pymatching-rs-prebuilt");
    fs::create_dir_all(&cache_dir).ok()?;
    fs::copy(source, cache_dir.join(local_name)).ok()?;
    Some(cache_dir)
}

fn find_prebuilt_dir(
    manifest_dir: &Path,
    target: &str,
    out_dir: &Path,
) -> Option<(PathBuf, &'static str)> {
    if env_is_true("PYMATCHING_RS_BUILD_FROM_SOURCE") || env_is_true("CARGO_NET_OFFLINE") {
        return None;
    }

    let (local_name, _link_name, extension) = prebuilt_names(target)?;
    if let Ok(dir) = env::var("PYMATCHING_RS_PREBUILT_DIR") {
        let dir = PathBuf::from(dir);
        if dir.join(local_name).exists() {
            return Some((dir, "prebuilt-dir"));
        }
        let asset = dir.join(release_asset_name(target, extension));
        if asset.exists() {
            return copy_prebuilt_asset(&asset, out_dir, local_name)
                .map(|dir| (dir, "prebuilt-dir"));
        }
    }

    let cache_dir = out_dir.join("pymatching-rs-prebuilt");
    let lib_path = cache_dir.join(local_name);
    let asset_name = release_asset_name(target, extension);
    let expected_hash = expected_sha256(manifest_dir, &asset_name)?;
    if lib_path.exists() && computed_sha256(&lib_path).as_deref() == Some(&expected_hash) {
        return Some((cache_dir, "prebuilt"));
    }

    fs::create_dir_all(&cache_dir).ok()?;
    let url = release_asset_url(target, extension);
    let status = Command::new("curl")
        .arg("-fsSL")
        .arg("--retry")
        .arg("3")
        .arg("--connect-timeout")
        .arg("10")
        .arg("--max-time")
        .arg("120")
        .arg("-o")
        .arg(&lib_path)
        .arg(&url)
        .status();

    match status {
        Ok(status)
            if status.success()
                && lib_path.exists()
                && computed_sha256(&lib_path).as_deref() == Some(&expected_hash) =>
        {
            Some((cache_dir, "prebuilt"))
        }
        _ => {
            let _ = fs::remove_file(&lib_path);
            println!(
                "cargo:warning=failed to download or verify {url}; building bundled PyMatching source"
            );
            None
        }
    }
}

fn resolve_vendor_dir(manifest_dir: &Path) -> (PathBuf, &'static str) {
    if let Ok(override_dir) = env::var("PYMATCHING_RS_VENDOR_DIR") {
        return (PathBuf::from(override_dir), "override");
    }

    let vendor_dir = manifest_dir.join("vendor/pymatching");
    if vendor_dir.exists() {
        (vendor_dir, "workspace")
    } else {
        (vendor_dir, "packaged")
    }
}

fn resolve_stim_vendor_dir() -> PathBuf {
    if let Some(path) = env::var_os("STIM_RS_VENDOR_DIR") {
        return PathBuf::from(path);
    }

    let crate_dir = PathBuf::from(
        env::var_os("DEP_STIMRS_CXX_CXXBRIDGE_DIR1")
            .expect("stim-cxx did not expose its CXX crate directory"),
    );
    let prefix =
        env::var_os("DEP_STIMRS_CXX_CXXBRIDGE_PREFIX").unwrap_or_else(|| "stim-cxx".into());
    crate_dir.join(prefix).join("vendor/stim")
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

fn main() {
    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("missing CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("missing OUT_DIR"));
    let target = env::var("TARGET").expect("missing TARGET");
    let include_dir = manifest_dir.join("include");
    let smoke_source = manifest_dir.join("src/ffi/smoke.cc");
    let matching_source = manifest_dir.join("src/ffi/matching.cc");
    let source_list = manifest_dir.join("vendor/pymatching_source_files.txt");
    let bridge_source = manifest_dir.join("src/lib.rs");

    println!("cargo:rerun-if-changed=build.rs");
    println!(
        "cargo:rerun-if-changed={}",
        include_dir.join("pymatching_rs_bridge.h").display()
    );
    println!("cargo:rerun-if-changed={}", bridge_source.display());
    println!("cargo:rerun-if-changed={}", smoke_source.display());
    println!("cargo:rerun-if-changed={}", matching_source.display());
    println!("cargo:rerun-if-changed={}", source_list.display());
    println!("cargo:rerun-if-changed=prebuilt-sha256.txt");
    println!("cargo:rerun-if-env-changed=PYMATCHING_RS_VENDOR_DIR");
    println!("cargo:rerun-if-env-changed=STIM_RS_VENDOR_DIR");
    println!("cargo:rerun-if-env-changed=DEP_STIMRS_CXX_CXXBRIDGE_DIR1");
    println!("cargo:rerun-if-env-changed=DEP_STIMRS_CXX_CXXBRIDGE_PREFIX");
    println!("cargo:rerun-if-env-changed=PYMATCHING_RS_BUILD_FROM_SOURCE");
    println!("cargo:rerun-if-env-changed=PYMATCHING_RS_PREBUILT_DIR");
    println!("cargo:rerun-if-env-changed=PYMATCHING_RS_PREBUILT_BASE_URL");
    println!("cargo:rerun-if-env-changed=CARGO_NET_OFFLINE");

    let (vendor_dir, vendor_mode) = resolve_vendor_dir(&manifest_dir);
    let stim_vendor_dir = resolve_stim_vendor_dir();
    let prebuilt = if vendor_mode == "override" {
        None
    } else {
        find_prebuilt_dir(&manifest_dir, &target, &out_dir)
    };
    let user_graph_source = vendor_dir.join("src/pymatching/sparse_blossom/driver/user_graph.cc");
    let mwpm_decoding_source =
        vendor_dir.join("src/pymatching/sparse_blossom/driver/mwpm_decoding.cc");

    if !vendor_dir.exists() {
        panic!(
            "PyMatching vendor directory does not exist: {}",
            vendor_dir.display()
        );
    }
    if !stim_vendor_dir.join("src/stim.h").exists() {
        panic!(
            "Stim vendor directory does not contain src/stim.h: {}",
            stim_vendor_dir.display()
        );
    }
    println!("cargo:rerun-if-changed={}", user_graph_source.display());
    println!("cargo:rerun-if-changed={}", mwpm_decoding_source.display());

    let mut bridge = cxx_build::bridge(&bridge_source);
    bridge
        .std("c++20")
        .warnings(false)
        .include(&include_dir)
        .include(&vendor_dir)
        .include(vendor_dir.join("src"))
        .include(stim_vendor_dir.join("src"))
        .file(&smoke_source)
        .file(&matching_source)
        .file(&user_graph_source)
        .file(&mwpm_decoding_source)
        .compile("pymatching-cxx-bridge");

    if let Some((dir, _mode)) = &prebuilt {
        let (_local_name, link_name, _extension) =
            prebuilt_names(&target).expect("prebuilt target changed during build");
        println!("cargo:rustc-link-search=native={}", dir.display());
        println!("cargo:rustc-link-lib=static={link_name}");
    } else {
        let mut core = cc::Build::new();
        core.cpp(true)
            .std("c++20")
            .warnings(false)
            .include(&vendor_dir)
            .include(vendor_dir.join("src"))
            .files(collect_vendor_sources(&vendor_dir, &source_list))
            .compile("pymatching");
    }

    println!("cargo:rustc-env=PYMATCHING_RS_CXX_STANDARD=c++20");
    println!("cargo:rustc-env=PYMATCHING_RS_TARGET={target}");
    println!(
        "cargo:rustc-env=PYMATCHING_RS_VENDOR_PYMATCHING_MODE={}",
        prebuilt
            .as_ref()
            .map(|(_, mode)| *mode)
            .unwrap_or(vendor_mode)
    );
    println!(
        "cargo:rustc-env=PYMATCHING_RS_VENDOR_PYMATCHING_DIR={}",
        vendor_dir.display()
    );
    println!("cargo:rustc-env=PYMATCHING_RS_PINNED_PYMATCHING_COMMIT={PINNED_PYMATCHING_COMMIT}");
}
