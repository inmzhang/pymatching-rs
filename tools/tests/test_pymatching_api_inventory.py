import textwrap
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from tools.pymatching_api_inventory import (
    InventoryEntry,
    load_rust_inventory,
    parse_upstream_inventory,
)


class ParseUpstreamInventoryTest(unittest.TestCase):
    def test_parse_upstream_inventory_collects_matching_methods_and_module_functions(self) -> None:
        html = textwrap.dedent(
            """
            <html>
              <body>
                <dl class="py class">
                  <dt id="pymatching.Matching">class pymatching.Matching</dt>
                </dl>
                <dl class="py method">
                  <dt id="pymatching.Matching.add_edge">add_edge(node1, node2)</dt>
                </dl>
                <dl class="py method">
                  <dt id="pymatching.Matching.decode">decode(z)</dt>
                </dl>
                <dl class="py function">
                  <dt id="pymatching.cli">pymatching.cli()</dt>
                </dl>
              </body>
            </html>
            """
        )

        self.assertEqual(
            [
                InventoryEntry(source="upstream", kind="class", symbol="Matching"),
                InventoryEntry(
                    source="upstream", kind="method", symbol="Matching.add_edge"
                ),
                InventoryEntry(
                    source="upstream", kind="method", symbol="Matching.decode"
                ),
                InventoryEntry(source="upstream", kind="function", symbol="cli"),
            ],
            parse_upstream_inventory(html),
        )


class LoadRustInventoryTest(unittest.TestCase):
    def test_load_rust_inventory_collects_public_items_and_ignores_crate_private_symbols(
        self,
    ) -> None:
        with TemporaryDirectory() as tmp:
            src = Path(tmp) / "src"
            src.mkdir()
            (src / "lib.rs").write_text(
                textwrap.dedent(
                    """
                    pub struct Matching;

                    pub fn upstream_commit() -> &'static str {
                        "abc123"
                    }
                    """
                ),
                encoding="utf-8",
            )
            (src / "matching.rs").write_text(
                textwrap.dedent(
                    """
                    impl Matching {
                        pub fn add_edge(&mut self) {}

                        pub(crate) fn refresh_cache(&mut self) {}

                        fn helper(&self) {}
                    }
                    """
                ),
                encoding="utf-8",
            )

            self.assertEqual(
                {
                    InventoryEntry(source="rust", kind="struct", symbol="Matching"),
                    InventoryEntry(
                        source="rust", kind="function", symbol="upstream_commit"
                    ),
                    InventoryEntry(
                        source="rust", kind="method", symbol="Matching::add_edge"
                    ),
                },
                set(load_rust_inventory(src)),
            )


if __name__ == "__main__":
    unittest.main()
