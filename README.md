# pymatching-rs

`pymatching-rs` is a Rust workspace around the pinned upstream PyMatching
decoder. It currently contains:

- `crates/pymatching`, the safe Rust API surface
- `crates/pymatching-cxx`, the CXX bridge over the vendored PyMatching C++ code

## Build and test prerequisites

The bridge build requires `PYMATCHING_RS_STIM_VENDOR_DIR` to point at the
`vendor/stim` directory from the `stim-cxx` crate. In this environment the
working path is:

```bash
export PYMATCHING_RS_STIM_VENDOR_DIR=/home/inm/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/stim-cxx-0.1.0/vendor/stim
```

With that in place, the main local checks are:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --doc -p pymatching
python -m unittest tools.tests.test_pymatching_api_inventory tools.tests.test_pymatching_rust_parity_audit
```

## Current safe crate coverage

The Rust crate documents and supports the current implemented surface rather
than claiming full Python parity. Today it covers:

- graph construction and inspection
- dense check-matrix loading
- Stim detector-error-model and circuit loading
- batch and single-shot decoding helpers
- optional `sprs` and `rustworkx` adapters

The deliberate non-goals at the moment are the Python-only plotting, CLI,
NetworkX helpers, and RNG shim functions.

## Parity tooling

Task 9 adds a local API parity audit so the repository can track the Rust crate
against the pinned upstream Python docs without depending on a live network
fetch.

- Snapshot: `docs/upstream/pymatching-api.html`
- Inventory tool: `python -m tools.pymatching_api_inventory --format json`
- Parity audit: `python -m tools.pymatching_rust_parity_audit`

The parity audit maps intentional Rust naming differences such as
`Matching.get_edge_data` to `Matching::edge_data` and records deliberate
upstream-only gaps separately from unexpected missing coverage.
