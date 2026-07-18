#!/usr/bin/env bash
set -euo pipefail

exec cargo run --manifest-path "$(dirname "$0")/../Cargo.toml" --release -p pymatching-benchmark
