# pymatching-rs

`pymatching-rs` is a Rust workspace around the pinned upstream PyMatching
decoder. It currently contains:

- `crates/pymatching`, the safe Rust API surface
- `crates/pymatching-cxx`, the CXX bridge over the vendored PyMatching C++ code

## Build and test prerequisites

The bridge build requires `PYMATCHING_RS_STIM_VENDOR_DIR` to point at the
`vendor/stim` directory of the `stim-cxx` crate that matches the `stim`
dependency of `crates/pymatching` (currently `stim-cxx` 0.4.5). Rather than
hard-coding a registry hash, resolve it from the local cargo cache:

```bash
export PYMATCHING_RS_STIM_VENDOR_DIR="$(python -m tools.pymatching_api_inventory --stim-vendor-dir)"
```

The helper prefers the locked `stim-cxx` version and falls back to the newest
cached vendor tree. If you prefer to set it by hand, the path has the shape
`~/.cargo/registry/src/index.crates.io-<hash>/stim-cxx-0.4.5/vendor/stim`.

With that in place, the main local checks are:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --doc -p pymatching
python -m unittest tools.tests.test_pymatching_api_inventory tools.tests.test_pymatching_rust_parity_audit
```

## Surface-code accuracy and speed benchmark

The benchmark covers distances 3, 5, 7, 9, and 11; rotated X- and Z-memory
circuits; ordinary matching, native correlated matching, ordinary matching
with GAP, and correlated matching with GAP; and C++ and Rust call paths. GAP
decodes both logical classes and projects to the lower-weight class for the
hard prediction used by the accuracy check.

Accuracy uses 20,000 seeded shots per `(basis, distance)`. Every decoder and
API sees the same shots, generated with `rounds=distance`, 1% after-Clifford
depolarization, and no other noise. C++ and Rust predictions are asserted to
match bit-for-bit. Speed excludes graph construction and lazy GAP-cut
inference. It is the median of five interleaved trials over 512 shots, with
each trial auto-repeated to approximately 100 ms. The C++ path crosses the
bridge once and runs the full shot loop in C++; the Rust path calls the public
single-shot API. Differences below roughly 0.3 percentage points in accuracy
are not decisive with 20,000 shots.

Measured 2026-07-18 on Linux 7.0.5, an Intel Core i5-14600KF pinned to CPU 2
(`powersave` governor), rustc 1.97.0, GCC 16.1.1, and pinned PyMatching commit
`c60642af5a5b342d633e2e2b818b9fdb9696e828`. Hardware performance counters
were not collected because `perf_event_paranoid=2`.

```bash
export PYMATCHING_RS_STIM_VENDOR_DIR="$(python -m tools.pymatching_api_inventory --stim-vendor-dir)"
taskset -c 2 cargo run --release -p pymatching --example surface_benchmark
```

Accuracy is the primary result. Native correlated hard decoding is best from
d=5 upward on both memories. Lower-weight GAP projection does not improve
ordinary matching here, and correlated GAP projection is consistently less
accurate than native correlated hard decoding. For speed, native correlations
cost about 2.6x at d=11; GAP costs about 4.3-4.7x over its corresponding hard
decoder. Rust overhead is visible for the sub-microsecond d=3 hard decoder and
small relative to decoding time for larger or GAP cases.

| API | Basis | d | Decoder | Accuracy | Errors | ns/shot |
|---|---:|---:|---|---:|---:|---:|
| C++ | X | 3 | matching | 97.615% | 477/20000 | 190 |
| Rust | X | 3 | matching | 97.615% | 477/20000 | 254 |
| C++ | X | 3 | correlated | 97.470% | 506/20000 | 560 |
| Rust | X | 3 | correlated | 97.470% | 506/20000 | 636 |
| C++ | X | 3 | matching+GAP | 97.615% | 477/20000 | 1504 |
| Rust | X | 3 | matching+GAP | 97.615% | 477/20000 | 1581 |
| C++ | X | 3 | correlated+GAP | 96.585% | 683/20000 | 4133 |
| Rust | X | 3 | correlated+GAP | 96.585% | 683/20000 | 4206 |
| C++ | X | 5 | matching | 96.670% | 666/20000 | 2175 |
| Rust | X | 5 | matching | 96.670% | 666/20000 | 2327 |
| C++ | X | 5 | correlated | 97.665% | 467/20000 | 5768 |
| Rust | X | 5 | correlated | 97.665% | 467/20000 | 5879 |
| C++ | X | 5 | matching+GAP | 96.665% | 667/20000 | 11890 |
| Rust | X | 5 | matching+GAP | 96.665% | 667/20000 | 11927 |
| C++ | X | 5 | correlated+GAP | 96.605% | 679/20000 | 29942 |
| Rust | X | 5 | correlated+GAP | 96.605% | 679/20000 | 29890 |
| C++ | X | 7 | matching | 96.350% | 730/20000 | 7758 |
| Rust | X | 7 | matching | 96.350% | 730/20000 | 8163 |
| C++ | X | 7 | correlated | 97.740% | 452/20000 | 20417 |
| Rust | X | 7 | correlated | 97.740% | 452/20000 | 20966 |
| C++ | X | 7 | matching+GAP | 96.355% | 729/20000 | 37352 |
| Rust | X | 7 | matching+GAP | 96.355% | 729/20000 | 37046 |
| C++ | X | 7 | correlated+GAP | 96.980% | 604/20000 | 91118 |
| Rust | X | 7 | correlated+GAP | 96.980% | 604/20000 | 91878 |
| C++ | X | 9 | matching | 96.025% | 795/20000 | 20388 |
| Rust | X | 9 | matching | 96.025% | 795/20000 | 21222 |
| C++ | X | 9 | correlated | 98.165% | 367/20000 | 54395 |
| Rust | X | 9 | correlated | 98.165% | 367/20000 | 57238 |
| C++ | X | 9 | matching+GAP | 96.035% | 793/20000 | 89898 |
| Rust | X | 9 | matching+GAP | 96.035% | 793/20000 | 90552 |
| C++ | X | 9 | correlated+GAP | 97.215% | 557/20000 | 224422 |
| Rust | X | 9 | correlated+GAP | 97.215% | 557/20000 | 223824 |
| C++ | X | 11 | matching | 96.015% | 797/20000 | 41215 |
| Rust | X | 11 | matching | 96.015% | 797/20000 | 42312 |
| C++ | X | 11 | correlated | 98.490% | 302/20000 | 106127 |
| Rust | X | 11 | correlated | 98.490% | 302/20000 | 108049 |
| C++ | X | 11 | matching+GAP | 96.005% | 799/20000 | 190403 |
| Rust | X | 11 | matching+GAP | 96.005% | 799/20000 | 192749 |
| C++ | X | 11 | correlated+GAP | 97.515% | 497/20000 | 474169 |
| Rust | X | 11 | correlated+GAP | 97.515% | 497/20000 | 477687 |
| C++ | Z | 3 | matching | 98.155% | 369/20000 | 189 |
| Rust | Z | 3 | matching | 98.155% | 369/20000 | 255 |
| C++ | Z | 3 | correlated | 98.195% | 361/20000 | 587 |
| Rust | Z | 3 | correlated | 98.195% | 361/20000 | 659 |
| C++ | Z | 3 | matching+GAP | 98.155% | 369/20000 | 1450 |
| Rust | Z | 3 | matching+GAP | 98.155% | 369/20000 | 1512 |
| C++ | Z | 3 | correlated+GAP | 97.230% | 554/20000 | 4422 |
| Rust | Z | 3 | correlated+GAP | 97.230% | 554/20000 | 4538 |
| C++ | Z | 5 | matching | 97.420% | 516/20000 | 1944 |
| Rust | Z | 5 | matching | 97.420% | 516/20000 | 2087 |
| C++ | Z | 5 | correlated | 97.860% | 428/20000 | 5185 |
| Rust | Z | 5 | correlated | 97.860% | 428/20000 | 5327 |
| C++ | Z | 5 | matching+GAP | 97.395% | 521/20000 | 10519 |
| Rust | Z | 5 | matching+GAP | 97.395% | 521/20000 | 10602 |
| C++ | Z | 5 | correlated+GAP | 97.050% | 590/20000 | 28097 |
| Rust | Z | 5 | correlated+GAP | 97.050% | 590/20000 | 28200 |
| C++ | Z | 7 | matching | 97.540% | 492/20000 | 7424 |
| Rust | Z | 7 | matching | 97.540% | 492/20000 | 7830 |
| C++ | Z | 7 | correlated | 98.435% | 313/20000 | 19770 |
| Rust | Z | 7 | correlated | 98.435% | 313/20000 | 20165 |
| C++ | Z | 7 | matching+GAP | 97.515% | 497/20000 | 34071 |
| Rust | Z | 7 | matching+GAP | 97.515% | 497/20000 | 34378 |
| C++ | Z | 7 | correlated+GAP | 97.860% | 428/20000 | 87043 |
| Rust | Z | 7 | correlated+GAP | 97.860% | 428/20000 | 87442 |
| C++ | Z | 9 | matching | 97.580% | 484/20000 | 19522 |
| Rust | Z | 9 | matching | 97.580% | 484/20000 | 20230 |
| C++ | Z | 9 | correlated | 98.695% | 261/20000 | 51138 |
| Rust | Z | 9 | correlated | 98.695% | 261/20000 | 50622 |
| C++ | Z | 9 | matching+GAP | 97.585% | 483/20000 | 85024 |
| Rust | Z | 9 | matching+GAP | 97.585% | 483/20000 | 85130 |
| C++ | Z | 9 | correlated+GAP | 98.135% | 373/20000 | 215748 |
| Rust | Z | 9 | correlated+GAP | 98.135% | 373/20000 | 212655 |
| C++ | Z | 11 | matching | 97.675% | 465/20000 | 39874 |
| Rust | Z | 11 | matching | 97.675% | 465/20000 | 40851 |
| C++ | Z | 11 | correlated | 99.025% | 195/20000 | 103259 |
| Rust | Z | 11 | correlated | 99.025% | 195/20000 | 104824 |
| C++ | Z | 11 | matching+GAP | 97.660% | 468/20000 | 180023 |
| Rust | Z | 11 | matching+GAP | 97.660% | 468/20000 | 182946 |
| C++ | Z | 11 | correlated+GAP | 98.440% | 312/20000 | 448014 |
| Rust | Z | 11 | correlated+GAP | 98.440% | 312/20000 | 458010 |

## Current safe crate coverage

The Rust crate documents and supports the current implemented surface rather
than claiming full Python parity. Today it covers:

- graph construction and inspection
- dense check-matrix loading
- Stim detector-error-model and circuit loading
- batch and single-shot decoding helpers
- optional `sprs` and `rustworkx` adapters

The deliberate non-goals at the moment, each corresponding to a known gap
tracked by the parity audit, are:

- `Matching.__init__`: the Rust crate uses explicit constructors (for example
  `Matching::default` and `Matching::from_check_matrix`) instead of Python's
  overloaded constructor.
- `Matching.draw`: the matplotlib-backed plotting helper is Python-only.
- NetworkX and legacy retworkx interop (`from_networkx`, `to_networkx`,
  `load_from_networkx`, `load_from_retworkx`, `to_retworkx`); the crate exposes
  the modern rustworkx importer instead, behind the optional `rustworkx`
  feature.
- `cli`: the Python command-line entry point.
- The RNG shim functions `set_seed`, `randomize`, and `rand_float`.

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
