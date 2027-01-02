#!/usr/bin/env python3
"""Unit tests for scripts/gen_symbol_order.py using synthetic llvm-profdata output."""
import importlib.util
import sys
import unittest
from pathlib import Path

MODULE_PATH = Path(__file__).with_name("gen_symbol_order.py")
SPEC = importlib.util.spec_from_file_location("gen_symbol_order", MODULE_PATH)
assert SPEC and SPEC.loader
gen_symbol_order = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = gen_symbol_order
SPEC.loader.exec_module(gen_symbol_order)

SHOW_OUTPUT = """Counters:
  core.hot:
    Hash: 0x1111111111111111
    Counters: 3
    Function count: 2000000
    Block counts: [2000000, 0, 4]
  core.warm:
    Hash: 0x2222222222222222
    Counters: 2
    Function count: 120000
    Block counts: [120000, 0]
  core.cold:
    Hash: 0x3333333333333333
    Counters: 1
    Function count: 0
    Block counts: []
  core.tiny:
    Hash: 0x4444444444444444
    Counters: 1
    Function count: 2
    Block counts: []
  vixen.window.render_chrome:
    Hash: 0x5555555555555555
    Counters: 1
    Function count: 400000
    Block counts: []
  vixen.window.hidden:
    Hash: 0x6666666666666666
    Counters: 1
    Function count: 0
    Block counts: []
Instrumentation level: Front-end
Functions shown: 6
Total functions: 6
"""


class GenSymbolOrderTests(unittest.TestCase):
    def test_parse_modern_format_uses_function_entry_count(self):
        counts = gen_symbol_order.parse_show_output(SHOW_OUTPUT)
        self.assertEqual(counts["core.hot"], 2000000)
        self.assertEqual(counts["core.warm"], 120000)
        self.assertEqual(counts["core.cold"], 0)
        self.assertEqual(counts["vixen.window.render_chrome"], 400000)

    def test_parse_legacy_flat_format(self):
        legacy = "legacy_hot:\n  Function count: 900\nlegacy_cold:\n  Function count: 0\n"
        self.assertEqual(
            gen_symbol_order.parse_show_output(legacy),
            {"legacy_hot": 900, "legacy_cold": 0},
        )

    def test_selects_hot_descending_filters_cold_and_defers_window(self):
        ordered = gen_symbol_order.generate_ordering(SHOW_OUTPUT)
        self.assertEqual(
            ordered,
            ["core.hot", "core.warm", "vixen.window.render_chrome"],
        )

    def test_no_defer_window_keeps_global_descending_order(self):
        ordered = gen_symbol_order.generate_ordering(SHOW_OUTPUT, defer_window=False)
        self.assertEqual(
            ordered,
            ["core.hot", "vixen.window.render_chrome", "core.warm"],
        )

    def test_min_count_and_max_symbols(self):
        ordered = gen_symbol_order.generate_ordering(
            SHOW_OUTPUT, min_count=10000, max_symbols=2
        )
        self.assertEqual(ordered, ["core.hot", "core.warm"])

    def test_unexecuted_only_profile_yields_empty_order(self):
        text = "Counters:\n  dead:\n    Function count: 0\n"
        self.assertEqual(gen_symbol_order.generate_ordering(text), [])

    def test_parse_ir_pgo_block_counts_and_strip_module_prefix(self):
        ir_output = """Counters:
  blood;blood$css_css.hot_internal$1111:
    Hash: 0x1111111111111111
    Counters: 3
    Block counts: [0, 500000, 1200]
  blood$std.sm_window$2222:
    Hash: 0x2222222222222222
    Counters: 2
    Block counts: [900000, 10]
  blood$web_js_web_js.ensure_reg_window$3333:
    Hash: 0x3333333333333333
    Counters: 2
    Block counts: [300000, 0]
  blood$wayland_shm_wayland_shm.blend_bgra$4444:
    Hash: 0x4444444444444444
    Counters: 2
    Block counts: [700000, 0]
  blood$css_css.cold$5555:
    Hash: 0x5555555555555555
    Counters: 2
    Block counts: [0, 0]
Instrumentation level: IR  entry_first = 0  instrument_loop_entries = 0
"""
        counts = gen_symbol_order.parse_show_output(ir_output)
        self.assertEqual(counts["blood$css_css.hot_internal$1111"], 500000)
        self.assertEqual(counts["blood$std.sm_window$2222"], 900000)
        self.assertEqual(counts["blood$css_css.cold$5555"], 0)
        ordered = gen_symbol_order.generate_ordering(ir_output)
        self.assertEqual(
            ordered,
            [
                "blood$std.sm_window$2222",
                "blood$css_css.hot_internal$1111",
                "blood$web_js_web_js.ensure_reg_window$3333",
                "blood$wayland_shm_wayland_shm.blend_bgra$4444",
            ],
        )


if __name__ == "__main__":
    unittest.main()
