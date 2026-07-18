set shell := ["bash", "-euo", "pipefail", "-c"]

default:
    @just --list

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all --check

clippy:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

test:
    cargo test --workspace --all-features

test-doc:
    cargo test --doc -p pymatching

doc-check:
    env RUSTDOCFLAGS=-Dwarnings cargo doc -p pymatching --no-deps

verify: fmt-check clippy test test-doc doc-check

pre-commit-install:
    pre-commit install
    pre-commit install --hook-type commit-msg

pre-commit-run:
    pre-commit run --all-files

package-check:
    cargo package -p pymatching-cxx --allow-dirty
    cargo package -p pymatching --allow-dirty --no-verify --list > /tmp/pymatching-package-list.txt
