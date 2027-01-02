#!/usr/bin/env python3
"""Generate an lld --symbol-ordering-file from an LLVM PGO profile.

Reads the output of:

    llvm-profdata show --all-functions --counts <file.profdata>

and ranks hot functions by their maximum function-entry count (descending).
Zero-count and very cold functions are dropped so the linker does not waste
code-layout space on them.  Symbols that look like GUI/window-shell-only code
are still emitted, but grouped cleanly after the core hot layout so they do not
fragment the main hot region.
"""
from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Dict, Iterable, List, Optional, Tuple

DEFAULT_MIN_COUNT = 1
DEFAULT_MIN_PERCENT = 0.001  # percent of the hottest function count

# Function-name tokens that identify GUI/window-shell-only code paths.
_WINDOW_ONLY_TOKENS = frozenset(
    {"window", "windows", "win32", "win64", "gui", "appkit", "wayland"}
)

_FUNCTION_COUNT_RE = re.compile(r"^(\s*)Function count:\s*(\d+)\s*$")
_BLOCK_COUNTS_RE = re.compile(r"^(\s*)Block counts:\s*\[([^\]]*)\]\s*$")
_HEADER_RE = re.compile(r"^(\s*)(\S.*?):\s*$")
_SECTION_LABELS = frozenset({"Counters", "Functions", "Function counts"})
_NON_GUI_PREFIXES = (
    "blood$std.",
    "blood$web_js_",
    "blood$web_runtime_",
    "blood$web_html_",
    "blood$css_",
    "blood$layout_",
)


def _normalize_symbol(label: str) -> str:
    """Strip LLVM IR PGO internal-linkage module prefixes like `blood;sym`."""
    return label.rsplit(";", 1)[-1].strip()


def _record_count(counts: Dict[str, int], symbol: str, count: int) -> None:
    prev = counts.get(symbol)
    if prev is None or count > prev:
        counts[symbol] = count


def parse_show_output(text: str) -> Dict[str, int]:
    """Parse `llvm-profdata show --all-functions --counts` text output.

    Returns a mapping of symbol name to hotness count.  Handles both front-end
    profiles (`Function count: N`) and LLVM IR PGO profiles (`entry_first = 0`,
    which emit only `Block counts: [...]`), as well as older flattened layouts.
    """
    counts: Dict[str, int] = {}
    stack: List[Tuple[int, str, bool]] = []

    for raw_line in text.splitlines():
        line = raw_line.rstrip()
        if not line.strip():
            continue

        count_match = _FUNCTION_COUNT_RE.match(line)
        if count_match:
            indent = len(count_match.group(1))
            count = int(count_match.group(2))
            for idx in range(len(stack) - 1, -1, -1):
                header_indent, label, _ = stack[idx]
                if header_indent < indent:
                    stack[idx] = (header_indent, label, True)
                    _record_count(counts, label, count)
                    break
            continue

        block_match = _BLOCK_COUNTS_RE.match(line)
        if block_match:
            indent = len(block_match.group(1))
            inner = block_match.group(2).strip()
            for idx in range(len(stack) - 1, -1, -1):
                header_indent, label, has_fn_count = stack[idx]
                if header_indent < indent:
                    if not has_fn_count:
                        block_max = max(
                            (int(tok) for tok in inner.split(",") if tok.strip()),
                            default=0,
                        )
                        _record_count(counts, label, block_max)
                    break
            continue

        header_match = _HEADER_RE.match(line)
        if header_match:
            indent = len(header_match.group(1))
            raw_label = header_match.group(2).strip()
            while stack and stack[-1][0] >= indent:
                stack.pop()
            if raw_label in _SECTION_LABELS:
                stack.clear()
                continue
            label = _normalize_symbol(raw_label)
            if label:
                stack.append((indent, label, False))

    return counts


def _tokens(symbol: str) -> set[str]:
    return set(re.findall(r"[A-Za-z0-9]+", symbol.lower()))


def is_window_only(symbol: str) -> bool:
    """True for symbols that belong to GUI/window-shell-only paths."""
    if symbol.startswith(_NON_GUI_PREFIXES):
        return False
    return bool(_tokens(symbol) & _WINDOW_ONLY_TOKENS)


def select_symbols(
    counts: Dict[str, int],
    *,
    min_count: int = DEFAULT_MIN_COUNT,
    min_percent: float = DEFAULT_MIN_PERCENT,
    max_symbols: int = 0,
    defer_window: bool = True,
) -> List[str]:
    """Return ordered symbol names: hot core descending, then window-only."""
    if not counts:
        return []
    max_count = max(counts.values())
    if max_count <= 0:
        return []
    percent_floor = max_count * (max(0.0, min_percent) / 100.0)
    floor = max(float(max(0, min_count)), percent_floor)

    hot: List[Tuple[int, str]] = []
    for symbol, count in counts.items():
        if count <= 0 or count < floor:
            continue
        name = symbol.strip()
        if not name:
            continue
        hot.append((count, name))

    hot.sort(key=lambda item: (-item[0], item[1]))

    if not defer_window:
        selected = [name for _, name in hot]
    else:
        core = [name for count, name in hot if not is_window_only(name)]
        window = [name for count, name in hot if is_window_only(name)]
        selected = core + window

    if max_symbols > 0:
        selected = selected[:max_symbols]
    return selected


def generate_ordering(
    show_output: str,
    *,
    min_count: int = DEFAULT_MIN_COUNT,
    min_percent: float = DEFAULT_MIN_PERCENT,
    max_symbols: int = 0,
    defer_window: bool = True,
) -> List[str]:
    return select_symbols(
        parse_show_output(show_output),
        min_count=min_count,
        min_percent=min_percent,
        max_symbols=max_symbols,
        defer_window=defer_window,
    )


def _read_show_output(args: argparse.Namespace) -> str:
    if args.input:
        if args.input == "-":
            return sys.stdin.read()
        return Path(args.input).read_text(encoding="utf-8", errors="replace")
    if args.profdata:
        try:
            proc = subprocess.run(
                [args.llvm_profdata, "show", "--all-functions", "--counts", args.profdata],
                check=True,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )
        except FileNotFoundError:
            raise SystemExit(f"error: '{args.llvm_profdata}' not found on PATH")
        except subprocess.CalledProcessError as exc:
            detail = (exc.stderr or "").strip()
            raise SystemExit(f"error: llvm-profdata failed: {detail}")
        return proc.stdout
    raise SystemExit("error: provide --profdata PATH or --input PATH/-")


SELF_TEST_COUNTS = """Counters:
  core.hot:
    Hash: 0x0000000000000001
    Counters: 2
    Function count: 1000000
    Block counts: [1000000, 500000]
  core.warm:
    Hash: 0x0000000000000002
    Counters: 1
    Function count: 50000
    Block counts: []
  core.cold:
    Hash: 0x0000000000000003
    Counters: 1
    Function count: 0
    Block counts: []
  core.tiny:
    Hash: 0x0000000000000004
    Counters: 1
    Function count: 1
    Block counts: []
  vixen.window.render_chrome:
    Hash: 0x0000000000000005
    Counters: 1
    Function count: 250000
    Block counts: []
  vixen.window.cold_path:
    Hash: 0x0000000000000006
    Counters: 1
    Function count: 0
    Block counts: []
Instrumentation level: Front-end
Functions shown: 6
Total functions: 6
"""


def _run_self_test() -> int:
    counts = parse_show_output(SELF_TEST_COUNTS)
    assert counts == {
        "core.hot": 1000000,
        "core.warm": 50000,
        "core.cold": 0,
        "core.tiny": 1,
        "vixen.window.render_chrome": 250000,
        "vixen.window.cold_path": 0,
    }, counts
    ordered = select_symbols(counts)
    assert ordered == [
        "core.hot",
        "core.warm",
        "vixen.window.render_chrome",
    ], ordered
    legacy = "legacy_hot:\n  Function count: 90\nlegacy_cold:\n  Function count: 0\n"
    assert generate_ordering(legacy) == ["legacy_hot"]
    print("ok: gen_symbol_order self-test")
    return 0


def main(argv: Optional[Iterable[str]] = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profdata", help="Path to .profdata passed to llvm-profdata show")
    parser.add_argument("--input", help="Pre-captured llvm-profdata show output, or - for stdin")
    parser.add_argument("--out", default="-", help="Output ordering file path (default: stdout)")
    parser.add_argument("--min-count", type=int, default=DEFAULT_MIN_COUNT)
    parser.add_argument("--min-percent", type=float, default=DEFAULT_MIN_PERCENT)
    parser.add_argument("--max-symbols", type=int, default=0)
    parser.add_argument("--no-defer-window", action="store_true")
    parser.add_argument("--llvm-profdata", default=os.environ.get("LLVM_PROFDATA", "llvm-profdata"))
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(list(argv) if argv is not None else None)

    if args.self_test:
        return _run_self_test()

    show_output = _read_show_output(args)
    ordered = generate_ordering(
        show_output,
        min_count=args.min_count,
        min_percent=args.min_percent,
        max_symbols=args.max_symbols,
        defer_window=not args.no_defer_window,
    )
    body = "".join(f"{symbol}\n" for symbol in ordered)
    if args.out == "-":
        sys.stdout.write(body)
    else:
        out_path = Path(args.out)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(body, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
