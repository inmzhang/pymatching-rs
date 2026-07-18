import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from tools.pymatching_api_inventory import InventoryEntry, resolve_stim_vendor_dir
from tools.pymatching_rust_parity_audit import audit_inventory


class AuditInventoryTest(unittest.TestCase):
    def test_audit_inventory_maps_aliases_and_known_gaps(self) -> None:
        upstream = [
            InventoryEntry(source="upstream", kind="method", symbol="Matching.decode"),
            InventoryEntry(
                source="upstream", kind="method", symbol="Matching.get_edge_data"
            ),
            InventoryEntry(source="upstream", kind="method", symbol="Matching.draw"),
        ]
        rust = [
            InventoryEntry(source="rust", kind="method", symbol="Matching::decode"),
            InventoryEntry(source="rust", kind="method", symbol="Matching::edge_data"),
            InventoryEntry(source="rust", kind="function", symbol="upstream_commit"),
        ]

        report = audit_inventory(upstream, rust)

        self.assertEqual(
            {"Matching.decode", "Matching.get_edge_data"},
            {item.upstream_symbol for item in report.supported},
        )
        self.assertEqual(
            ["Matching.draw"],
            [item.upstream_symbol for item in report.known_gaps],
        )
        self.assertEqual(["upstream_commit"], report.extra_rust_symbols)

    def test_audit_inventory_flags_missing_upstream_symbols_without_rust_matches(
        self,
    ) -> None:
        report = audit_inventory(
            [
                InventoryEntry(
                    source="upstream", kind="method", symbol="Matching.add_noise"
                )
            ],
            [],
        )

        self.assertEqual(
            ["Matching.add_noise"],
            [item.upstream_symbol for item in report.missing],
        )

    def test_resolve_stim_vendor_dir_prefers_explicit_env_override(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            vendor_dir = Path(tmp) / "override" / "vendor" / "stim"
            (vendor_dir / "src").mkdir(parents=True)
            (vendor_dir / "src" / "stim.h").write_text("// stim", encoding="utf-8")

            resolved = resolve_stim_vendor_dir(
                project_root=Path(tmp),
                env={"PYMATCHING_RS_STIM_VENDOR_DIR": str(vendor_dir)},
            )

        self.assertEqual(vendor_dir.resolve(), resolved)

    def test_resolve_stim_vendor_dir_uses_cargo_metadata_manifest_location(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            project_root = Path(tmp)
            manifest_dir = project_root / "custom-registry" / "stim-cxx-0.1.0"
            vendor_dir = manifest_dir / "vendor" / "stim"
            (vendor_dir / "src").mkdir(parents=True)
            (vendor_dir / "src" / "stim.h").write_text("// stim", encoding="utf-8")

            metadata = {
                "packages": [
                    {
                        "name": "stim-cxx",
                        "manifest_path": str(manifest_dir / "Cargo.toml"),
                    }
                ]
            }

            with mock.patch(
                "tools.pymatching_api_inventory.subprocess.run",
                return_value=mock.Mock(stdout=json.dumps(metadata)),
            ):
                resolved = resolve_stim_vendor_dir(project_root=project_root, env={})

        self.assertEqual(vendor_dir.resolve(), resolved)

    def test_resolve_stim_vendor_dir_falls_back_to_cargo_home_registry_match(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            project_root = Path(tmp)
            cargo_lock = project_root / "Cargo.lock"
            cargo_lock.write_text(
                """
version = 3

[[package]]
name = "stim-cxx"
version = "0.1.0"
""".strip()
                + "\n",
                encoding="utf-8",
            )

            cargo_home = project_root / ".custom-cargo"
            exact_vendor_dir = (
                cargo_home
                / "registry"
                / "src"
                / "index.crates.io-1"
                / "stim-cxx-0.1.0"
                / "vendor"
                / "stim"
            )
            newer_vendor_dir = (
                cargo_home
                / "registry"
                / "src"
                / "index.crates.io-1"
                / "stim-cxx-0.2.0"
                / "vendor"
                / "stim"
            )
            for vendor_dir in (exact_vendor_dir, newer_vendor_dir):
                (vendor_dir / "src").mkdir(parents=True)
                (vendor_dir / "src" / "stim.h").write_text("// stim", encoding="utf-8")

            with mock.patch(
                "tools.pymatching_api_inventory.subprocess.run",
                side_effect=RuntimeError("metadata unavailable"),
            ):
                resolved = resolve_stim_vendor_dir(
                    project_root=project_root,
                    env={"CARGO_HOME": str(cargo_home)},
                )

        self.assertEqual(exact_vendor_dir.resolve(), resolved)

    def test_resolve_stim_vendor_dir_prefers_locked_version_when_several_cached(
        self,
    ) -> None:
        # Several stim-cxx vendor trees are cached at once (the situation a mixed
        # workspace produces). Resolution must pick the version the crate locks
        # to instead of failing with "multiple candidate" directories.
        with tempfile.TemporaryDirectory() as tmp:
            project_root = Path(tmp)
            (project_root / "Cargo.lock").write_text(
                """
version = 3

[[package]]
name = "stim-cxx"
version = "0.4.5"
""".strip()
                + "\n",
                encoding="utf-8",
            )

            packages_root = project_root / "registry"
            vendor_dirs = {}
            for version in ("0.1.0", "0.4.4", "0.4.5"):
                vendor_dir = (
                    packages_root / f"stim-cxx-{version}" / "vendor" / "stim"
                )
                (vendor_dir / "src").mkdir(parents=True)
                (vendor_dir / "src" / "stim.h").write_text("// stim", encoding="utf-8")
                vendor_dirs[version] = vendor_dir

            metadata = {
                "packages": [
                    {
                        "name": "stim-cxx",
                        "manifest_path": str(
                            packages_root / f"stim-cxx-{version}" / "Cargo.toml"
                        ),
                    }
                    for version in ("0.1.0", "0.4.4", "0.4.5")
                ]
            }

            with mock.patch(
                "tools.pymatching_api_inventory.subprocess.run",
                return_value=mock.Mock(stdout=json.dumps(metadata)),
            ):
                resolved = resolve_stim_vendor_dir(project_root=project_root, env={})

        self.assertEqual(vendor_dirs["0.4.5"].resolve(), resolved)

    def test_resolve_stim_vendor_dir_falls_back_to_newest_without_lock(self) -> None:
        # With no lockfile to consult, resolution should still succeed by
        # choosing the newest cached vendor tree rather than raising.
        with tempfile.TemporaryDirectory() as tmp:
            project_root = Path(tmp)  # no Cargo.lock written on purpose

            packages_root = project_root / "registry"
            vendor_dirs = {}
            for version in ("0.4.4", "0.4.5"):
                vendor_dir = (
                    packages_root / f"stim-cxx-{version}" / "vendor" / "stim"
                )
                (vendor_dir / "src").mkdir(parents=True)
                (vendor_dir / "src" / "stim.h").write_text("// stim", encoding="utf-8")
                vendor_dirs[version] = vendor_dir

            metadata = {
                "packages": [
                    {
                        "name": "stim-cxx",
                        "manifest_path": str(
                            packages_root / f"stim-cxx-{version}" / "Cargo.toml"
                        ),
                    }
                    for version in ("0.4.4", "0.4.5")
                ]
            }

            with mock.patch(
                "tools.pymatching_api_inventory.subprocess.run",
                return_value=mock.Mock(stdout=json.dumps(metadata)),
            ):
                resolved = resolve_stim_vendor_dir(project_root=project_root, env={})

        self.assertEqual(vendor_dirs["0.4.5"].resolve(), resolved)


if __name__ == "__main__":
    unittest.main()
