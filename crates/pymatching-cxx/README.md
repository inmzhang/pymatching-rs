# pymatching-cxx

`pymatching-cxx` is the low-level C++ bridge crate for `pymatching-rs`.

The crate vendors upstream PyMatching as a git submodule at `vendor/pymatching`, pins it to commit `c60642af5a5b342d633e2e2b818b9fdb9696e828`, and builds a small `cxx` smoke bridge that exercises the native toolchain on Linux.

The build currently also requires `PYMATCHING_RS_STIM_VENDOR_DIR` to point at the vendored Stim source tree from `stim-cxx`. In practice this is the `vendor/stim` directory from `stim-cxx`, and the path must contain `src/stim.h` plus the rest of Stim's `src/` tree.

For local overrides, set `PYMATCHING_RS_VENDOR_DIR` to point at an alternate PyMatching checkout before running Cargo.
