from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import tomllib
from collections.abc import Mapping
from dataclasses import asdict, dataclass
from html.parser import HTMLParser
from pathlib import Path


@dataclass(frozen=True, order=True)
class InventoryEntry:
    source: str
    kind: str
    symbol: str


class _UpstreamInventoryParser(HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self._current_kind: str | None = None
        self.entries: list[InventoryEntry] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        attributes = dict(attrs)
        if tag == "dl":
            css_class = attributes.get("class", "")
            self._current_kind = _kind_from_css_class(css_class)
            return

        if tag != "dt" or self._current_kind is None:
            return

        identifier = attributes.get("id")
        if not identifier:
            return

        symbol = _symbol_from_upstream_identifier(identifier, self._current_kind)
        if symbol is None:
            return
        self.entries.append(
            InventoryEntry(source="upstream", kind=self._current_kind, symbol=symbol)
        )

    def handle_endtag(self, tag: str) -> None:
        if tag == "dl":
            self._current_kind = None


def _kind_from_css_class(css_class: str) -> str | None:
    mapping = {
        "py class": "class",
        "py method": "method",
        "py function": "function",
    }
    return mapping.get(css_class)


def _symbol_from_upstream_identifier(identifier: str, kind: str) -> str | None:
    if identifier == "pymatching.Matching" and kind == "class":
        return "Matching"
    if identifier.startswith("pymatching.Matching.") and kind == "method":
        return f"Matching.{identifier.rsplit('.', 1)[-1]}"
    if identifier.startswith("pymatching.") and kind == "function":
        return identifier.split(".", 1)[1]
    return None


def parse_upstream_inventory(html: str) -> list[InventoryEntry]:
    parser = _UpstreamInventoryParser()
    parser.feed(html)
    return parser.entries


def load_upstream_inventory(path: Path) -> list[InventoryEntry]:
    return parse_upstream_inventory(path.read_text(encoding="utf-8"))


_PUB_ITEM_RE = re.compile(r"^\s*pub\s+(struct|enum|type|fn)\s+([A-Za-z_][A-Za-z0-9_]*)")
_IMPL_RE = re.compile(r"^\s*impl(?:<[^>]+>)?\s+([A-Za-z_][A-Za-z0-9_]*)\s*{")
_PUB_METHOD_RE = re.compile(r"^\s*pub\s+fn\s+([A-Za-z_][A-Za-z0-9_]*)")


def load_rust_inventory(src_dir: Path) -> list[InventoryEntry]:
    entries: set[InventoryEntry] = set()
    for path in sorted(src_dir.rglob("*.rs")):
        entries.update(_parse_rust_file(path))
    return sorted(entries, key=lambda entry: (entry.kind, entry.symbol))


def _parse_rust_file(path: Path) -> list[InventoryEntry]:
    entries: list[InventoryEntry] = []
    brace_depth = 0
    impl_stack: list[tuple[str, int]] = []

    for line in path.read_text(encoding="utf-8").splitlines():
        if impl_stack:
            method_match = _PUB_METHOD_RE.match(line)
            if method_match:
                impl_target, _ = impl_stack[-1]
                entries.append(
                    InventoryEntry(
                        source="rust",
                        kind="method",
                        symbol=f"{impl_target}::{method_match.group(1)}",
                    )
                )
        else:
            item_match = _PUB_ITEM_RE.match(line)
            if item_match:
                kind, symbol = item_match.groups()
                if kind == "fn":
                    kind = "function"
                entries.append(
                    InventoryEntry(source="rust", kind=kind, symbol=symbol)
                )

        impl_match = _IMPL_RE.match(line)
        opens = line.count("{")
        closes = line.count("}")
        if impl_match:
            impl_stack.append((impl_match.group(1), brace_depth + opens - closes))

        brace_depth += opens - closes
        while impl_stack and brace_depth < impl_stack[-1][1]:
            impl_stack.pop()

    return entries


def _default_snapshot_path() -> Path:
    return Path(__file__).resolve().parents[1] / "docs" / "upstream" / "pymatching-api.html"


def _default_src_path() -> Path:
    return Path(__file__).resolve().parents[1] / "crates" / "pymatching" / "src"


def _default_project_root() -> Path:
    return Path(__file__).resolve().parents[1]


def resolve_stim_vendor_dir(
    project_root: Path | None = None, env: Mapping[str, str] | None = None
) -> Path:
    project_root = (project_root or _default_project_root()).resolve()
    environ = os.environ if env is None else env

    override = environ.get("PYMATCHING_RS_STIM_VENDOR_DIR")
    if override:
        return _validate_stim_vendor_dir(Path(override))

    metadata_candidate = _resolve_stim_vendor_dir_from_cargo_metadata(
        project_root, environ
    )
    if metadata_candidate is not None:
        return metadata_candidate

    registry_candidate = _resolve_stim_vendor_dir_from_registry(project_root, environ)
    if registry_candidate is not None:
        return registry_candidate

    raise FileNotFoundError(
        "Could not resolve the stim-cxx vendor/stim directory. Set "
        "PYMATCHING_RS_STIM_VENDOR_DIR explicitly or make sure cargo metadata and the "
        "cargo registry cache are available."
    )


def _validate_stim_vendor_dir(path: Path) -> Path:
    resolved = path.expanduser().resolve()
    header = resolved / "src" / "stim.h"
    if not header.is_file():
        raise FileNotFoundError(f"Missing Stim header at {header}")
    return resolved


def _resolve_stim_vendor_dir_from_cargo_metadata(
    project_root: Path, env: Mapping[str, str]
) -> Path | None:
    try:
        metadata = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--locked", "--offline"],
            check=True,
            capture_output=True,
            cwd=project_root,
            env=dict(env),
            text=True,
        )
        payload = json.loads(metadata.stdout)
    except (
        FileNotFoundError,
        subprocess.CalledProcessError,
        json.JSONDecodeError,
        RuntimeError,
    ):
        return None

    candidates = [
        Path(package["manifest_path"]).resolve().parent / "vendor" / "stim"
        for package in payload.get("packages", [])
        if package.get("name") == "stim-cxx" and package.get("manifest_path")
    ]
    # A mixed workspace can surface several stim-cxx packages at once; steer the
    # selection toward the version the crates actually lock to.
    return _select_stim_vendor_dir(candidates, _locked_stim_cxx_version(project_root))


def _resolve_stim_vendor_dir_from_registry(
    project_root: Path, env: Mapping[str, str]
) -> Path | None:
    cargo_home = Path(env["CARGO_HOME"]) if env.get("CARGO_HOME") else None
    if cargo_home is None:
        home = env.get("HOME")
        if home is None:
            home = str(Path.home())
        cargo_home = Path(home) / ".cargo"

    registry_src = cargo_home / "registry" / "src"
    locked_version = _locked_stim_cxx_version(project_root)
    candidates: list[Path] = []

    if locked_version is not None:
        candidates = sorted(
            registry_src.glob(f"*/stim-cxx-{locked_version}/vendor/stim")
        )
        selected = _select_stim_vendor_dir(candidates)
        if selected is not None:
            return selected

    return _select_stim_vendor_dir(
        sorted(registry_src.glob("*/stim-cxx-*/vendor/stim")), locked_version
    )


def _locked_stim_cxx_version(project_root: Path) -> str | None:
    lock_path = project_root / "Cargo.lock"
    if not lock_path.is_file():
        return None

    payload = tomllib.loads(lock_path.read_text(encoding="utf-8"))
    for package in payload.get("package", []):
        if package.get("name") == "stim-cxx":
            version = package.get("version")
            if isinstance(version, str):
                return version
    return None


def _select_stim_vendor_dir(
    candidates: list[Path], preferred_version: str | None = None
) -> Path | None:
    valid_candidates: list[Path] = []
    for candidate in candidates:
        try:
            valid_candidates.append(_validate_stim_vendor_dir(candidate))
        except FileNotFoundError:
            continue

    if not valid_candidates:
        return None

    preferred_crates_io = [
        candidate
        for candidate in valid_candidates
        if candidate.parents[2].name.startswith("index.crates.io-")
    ]
    if len(preferred_crates_io) == 1:
        return preferred_crates_io[0]

    unique_candidates = sorted({candidate for candidate in valid_candidates})
    if len(unique_candidates) == 1:
        return unique_candidates[0]

    # More than one distinct stim-cxx vendor tree is cached: several registry
    # versions, or a workspace whose crates pin different stim-cxx releases.
    # Failing here forced callers to hand-set PYMATCHING_RS_STIM_VENDOR_DIR, so
    # instead we disambiguate deterministically. Preferring the locked version
    # keeps the resolved headers in step with what actually compiles; when
    # nothing is locked we fall back to the newest cached version. Either way we
    # announce the choice on stderr so the resolution stays auditable (stdout is
    # reserved for the resolved path in the `--stim-vendor-dir` mode).
    return _disambiguate_stim_vendor_dirs(unique_candidates, preferred_version)


def _disambiguate_stim_vendor_dirs(
    candidates: list[Path], preferred_version: str | None
) -> Path:
    if preferred_version is not None:
        for candidate in candidates:
            if _stim_cxx_version_from_vendor_dir(candidate) == preferred_version:
                print(
                    "Multiple stim-cxx vendor directories are cached; selecting "
                    f"the locked version {preferred_version}: {candidate}",
                    file=sys.stderr,
                )
                return candidate

    newest = max(candidates, key=_stim_cxx_version_sort_key)
    newest_version = _stim_cxx_version_from_vendor_dir(newest) or "unknown"
    reason = (
        f"none match the locked version {preferred_version}"
        if preferred_version is not None
        else "no stim-cxx version is locked"
    )
    print(
        "Multiple stim-cxx vendor directories are cached and "
        f"{reason}; selecting the newest ({newest_version}): {newest}",
        file=sys.stderr,
    )
    return newest


def _stim_cxx_version_from_vendor_dir(candidate: Path) -> str | None:
    # A registry vendor path looks like `.../stim-cxx-{version}/vendor/stim`, so
    # the crate version lives in the grandparent directory name.
    prefix = "stim-cxx-"
    package_dir = candidate.parents[1].name
    if package_dir.startswith(prefix):
        return package_dir[len(prefix) :]
    return None


def _stim_cxx_version_sort_key(candidate: Path) -> tuple[int, ...]:
    # Order versions numerically (0.4.5 > 0.4.4 > 0.1.0) by splitting the dotted
    # release into integer components. Unparseable paths sort lowest so a real
    # version always wins the `max` comparison.
    version = _stim_cxx_version_from_vendor_dir(candidate)
    if version is None:
        return ()
    components: list[int] = []
    for chunk in version.split("."):
        digits = ""
        for char in chunk:
            if not char.isdigit():
                break
            digits += char
        components.append(int(digits) if digits else 0)
    return tuple(components)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Build a simple inventory of the upstream PyMatching API page and the Rust crate API."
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
    parser.add_argument(
        "--format",
        choices=("json", "text"),
        default="text",
        help="Output format.",
    )
    parser.add_argument(
        "--stim-vendor-dir",
        action="store_true",
        help="Print the resolved stim-cxx vendor/stim directory and exit.",
    )
    args = parser.parse_args(argv)

    if args.stim_vendor_dir:
        print(resolve_stim_vendor_dir())
        return 0

    payload = {
        "upstream": [asdict(entry) for entry in load_upstream_inventory(args.snapshot)],
        "rust": [asdict(entry) for entry in load_rust_inventory(args.src)],
    }

    if args.format == "json":
        print(json.dumps(payload, indent=2, sort_keys=True))
    else:
        print(f"Upstream entries: {len(payload['upstream'])}")
        print(f"Rust entries: {len(payload['rust'])}")
        print(f"Snapshot: {args.snapshot}")
        print(f"Rust src: {args.src}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
