# pymatching-rs

[![crates.io](https://img.shields.io/crates/v/pymatching.svg)](https://crates.io/crates/pymatching)
[![docs.rs](https://docs.rs/pymatching/badge.svg)](https://docs.rs/pymatching)
[![CI](https://github.com/inmzhang/pymatching-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/inmzhang/pymatching-rs/actions/workflows/ci.yml)

`pymatching-rs` provides Rust bindings for
[PyMatching](https://github.com/oscarhiggott/PyMatching), a minimum-weight
perfect matching decoder for quantum error correction.

It consists of two crates:

* `pymatching-cxx`: a low-level C++ bridge to the vendored PyMatching core
* `pymatching`: a safe Rust API built on top of `pymatching-cxx`

The safe API uses `ndarray` for syndromes and predictions, accepts native
`stim::Circuit` and `stim::DetectorErrorModel` values, and supports raw and
native correlated matching.

## Rust-only features

The `pymatching` crate adds GAP decoding, which is not part of upstream
PyMatching:

* `Matching::decode_gap` decodes one syndrome
* `Matching::decode_gap_batch` decodes a batch of syndromes

For each logical observable, GAP compares the minimum correction weight in
both homology classes. It returns the lower-weight class as a hard prediction
and the absolute weight difference as its confidence gap.

Logical cuts are inferred from graph fault IDs, so GAP is basis agnostic and
works for both X- and Z-memory decoding. It uses correlated matching
automatically when the graph was constructed with correlations enabled.

## Usage

Add the safe crate and the types used by the example:

```shell
cargo add pymatching stim ndarray
```

```rust
use ndarray::array;
use pymatching::Matching;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dem: stim::DetectorErrorModel = concat!(
        "error(0.1) D0 L0\n",
        "error(0.1) D0 D1\n",
        "error(0.2) D1\n",
    )
    .parse()?;

    let matching = Matching::from_detector_error_model_with_options(&dem, false)?;
    let result = matching.decode_gap(array![1_u8, 0].view())?;

    println!("prediction: {}", result.prediction[0]);
    println!("confidence gap: {}", result.gaps[0]);
    Ok(())
}
```

## Native build

Supported releases use SHA256-verified, target-specific PyMatching core
archives for Linux x86_64, Linux aarch64, macOS aarch64, and Windows x86_64
MSVC. Unsupported targets, offline builds, and failed downloads compile the
packaged C++ source automatically.

Set `PYMATCHING_RS_BUILD_FROM_SOURCE=1` to force a source build, or
`PYMATCHING_RS_PREBUILT_DIR=/path/to/libs` to use a local archive.

`pymatching-cxx` and `stim` resolve the same compatible `stim-cxx`
dependency, so an application using both crates builds or downloads
`libstim` only once.

## Benchmarks

The reproducible 80-variant surface-code accuracy and speed comparison lives
in [`benchmark/`](benchmark/README.md). It covers C++ and Rust call paths, X
and Z memories, distances 3 through 11, raw matching, correlated matching,
GAP, and correlated GAP.

## Contributing

Issues and pull requests are welcome.

### Pre-commit

This repository ships a committed pre-commit configuration. Install the hooks
locally with:

```bash
just pre-commit-install
```

Run the full hook suite manually with:

```bash
just pre-commit-run
```

Common local checks are exposed through the `justfile`:

```bash
just verify
just package-check
```

The hooks check Conventional Commit messages, spelling, GitHub workflows, and:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --doc -p pymatching
env RUSTDOCFLAGS=-Dwarnings cargo doc -p pymatching --no-deps
```

### Release workflow

Releases are managed by `release-plz` from commits merged to `main`. Use
Conventional Commits so the release PR can infer the next version and generate
the GitHub release notes. No changelog file is maintained in the repository.

The release workflow:

* opens or updates a release PR with `release-plz`
* builds prebuilt PyMatching core archives for the four supported targets
* writes `crates/pymatching-cxx/prebuilt-sha256.txt` for the crate package
* smoke-tests the Linux prebuilt archive
* publishes both crates, creates the `vX.Y.Z` GitHub release, and uploads the
  prebuilt archives

### Updating the vendored PyMatching source

PyMatching is vendored as a git submodule at
`crates/pymatching-cxx/vendor/pymatching`. To update it:

```bash
git -C crates/pymatching-cxx/vendor/pymatching fetch origin
git -C crates/pymatching-cxx/vendor/pymatching checkout <commit-or-tag>
# Update PINNED_PYMATCHING_COMMIT in crates/pymatching-cxx/build.rs to match.
cargo test --workspace --all-features
```

## License

Licensed under Apache-2.0. The vendored upstream PyMatching sources under
`crates/pymatching-cxx/vendor/pymatching` are also distributed under
Apache-2.0.
