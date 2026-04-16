from __future__ import annotations

import argparse
from dataclasses import dataclass
from pathlib import Path

from tools.pymatching_api_inventory import (
    InventoryEntry,
    load_rust_inventory,
    load_upstream_inventory,
)


@dataclass(frozen=True)
class ParityItem:
    upstream_symbol: str
    rust_symbol: str | None
    note: str | None = None


@dataclass(frozen=True)
class ParityReport:
    supported: list[ParityItem]
    missing: list[ParityItem]
    known_gaps: list[ParityItem]
    extra_rust_symbols: list[str]


_ALIASES = {
    "Matching.get_edge_data": "Matching::edge_data",
    "Matching.get_boundary_edge_data": "Matching::boundary_edge_data",
    "Matching.load_from_check_matrix": "Matching::load_check_matrix",
    "Matching.from_detector_error_model": "Matching::from_detector_error_model_with_options",
    "Matching.from_stim_circuit": "Matching::from_stim_circuit_with_options",
    "Matching.load_from_rustworkx": "Matching::load_rustworkx",
}

_KNOWN_GAPS = {
    "Matching.__init__": "Rust uses explicit constructors such as Matching::default and Matching::from_check_matrix instead of Python's overloaded constructor.",
    "Matching.draw": "The matplotlib-backed drawing helper is Python-only.",
    "Matching.from_networkx": "NetworkX interop is not implemented in the Rust crate.",
    "Matching.load_from_networkx": "NetworkX interop is not implemented in the Rust crate.",
    "Matching.load_from_retworkx": "The legacy retworkx name is not implemented in the Rust crate.",
    "Matching.to_networkx": "NetworkX export is not implemented in the Rust crate.",
    "Matching.to_retworkx": "The legacy retworkx name is not implemented in the Rust crate.",
    "cli": "The Python CLI entrypoint is not exposed by the Rust crate.",
    "set_seed": "The Python RNG shim is not exposed by the Rust crate.",
    "randomize": "The Python RNG shim is not exposed by the Rust crate.",
    "rand_float": "The Python RNG shim is not exposed by the Rust crate.",
}


def audit_inventory(
    upstream: list[InventoryEntry], rust: list[InventoryEntry]
) -> ParityReport:
    rust_symbols = {entry.symbol for entry in rust}
    matched_rust_symbols: set[str] = set()
    supported: list[ParityItem] = []
    missing: list[ParityItem] = []
    known_gaps: list[ParityItem] = []

    for entry in upstream:
        rust_symbol = _resolve_rust_symbol(entry)
        if rust_symbol in rust_symbols:
            supported.append(
                ParityItem(
                    upstream_symbol=entry.symbol,
                    rust_symbol=rust_symbol,
                    note=_note_for_supported_alias(entry.symbol, rust_symbol),
                )
            )
            matched_rust_symbols.add(rust_symbol)
            continue

        if entry.symbol in _KNOWN_GAPS:
            known_gaps.append(
                ParityItem(
                    upstream_symbol=entry.symbol,
                    rust_symbol=rust_symbol,
                    note=_KNOWN_GAPS[entry.symbol],
                )
            )
            continue

        missing.append(
            ParityItem(
                upstream_symbol=entry.symbol,
                rust_symbol=rust_symbol,
                note="No Rust API match was found for this documented upstream symbol.",
            )
        )

    extra_rust_symbols = sorted(
        entry.symbol
        for entry in rust
        if entry.kind in {"function", "method"} and entry.symbol not in matched_rust_symbols
    )
    return ParityReport(
        supported=sorted(supported, key=lambda item: item.upstream_symbol),
        missing=sorted(missing, key=lambda item: item.upstream_symbol),
        known_gaps=sorted(known_gaps, key=lambda item: item.upstream_symbol),
        extra_rust_symbols=extra_rust_symbols,
    )


def _resolve_rust_symbol(entry: InventoryEntry) -> str | None:
    if entry.symbol in _ALIASES:
        return _ALIASES[entry.symbol]
    if entry.kind == "class":
        return entry.symbol
    if entry.kind == "method" and entry.symbol.startswith("Matching."):
        return entry.symbol.replace("Matching.", "Matching::", 1)
    if entry.kind == "function":
        return entry.symbol
    return None


def _note_for_supported_alias(upstream_symbol: str, rust_symbol: str | None) -> str | None:
    if rust_symbol is None or upstream_symbol not in _ALIASES:
        return None
    return f"Documented as `{upstream_symbol}` upstream and exposed as `{rust_symbol}` in Rust."


def _default_snapshot_path() -> Path:
    return Path(__file__).resolve().parents[1] / "docs" / "upstream" / "pymatching-api.html"


def _default_src_path() -> Path:
    return Path(__file__).resolve().parents[1] / "crates" / "pymatching" / "src"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Audit the Rust crate surface against the local PyMatching API snapshot."
    )
    parser.add_argument(
        "--snapshot",
        type=Path,
        default=_default_snapshot_path(),
        help="Path to the local upstream API HTML snapshot.",
    )
    parser.add_argument(
        "--src",
        type=Path,
        default=_default_src_path(),
        help="Path to the Rust crate src directory.",
    )
    args = parser.parse_args(argv)

    report = audit_inventory(
        load_upstream_inventory(args.snapshot), load_rust_inventory(args.src)
    )

    print(f"Supported: {len(report.supported)}")
    print(f"Known gaps: {len(report.known_gaps)}")
    print(f"Unexpected missing: {len(report.missing)}")
    if report.missing:
        for item in report.missing:
            print(f"- {item.upstream_symbol} -> {item.rust_symbol or '<none>'}")
        return 1

    if report.known_gaps:
        print("Known gaps:")
        for item in report.known_gaps:
            print(f"- {item.upstream_symbol}: {item.note}")

    if report.extra_rust_symbols:
        print("Rust-only APIs:")
        for symbol in report.extra_rust_symbols:
            print(f"- {symbol}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
