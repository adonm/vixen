#!/usr/bin/env python3
"""Cross-repo parse-quality ratchet for Blood production sources.

Scans production `.blood` files (excluding tests) and reports metrics about
boolean validators/flag parameters, raw boundary parameters, and NUL sentinel
literals.  `--check` enforces a strict downward-only ratchet against the
committed baseline; `--update-baseline` lowers entries and refuses increases
unless `--force` is given.
"""
from __future__ import annotations

import argparse
import fnmatch
import json
import os
import re
import sys
from pathlib import Path

METRICS = [
    "pub_bool_validators",
    "bool_validators",
    "bool_param_count",
    "multi_bool_param_fns",
    "raw_boundary_params",
    "all_raw_params",
    "nul_sentinel_literals",
]

DEFAULT_REPOS = [
    "blood-crypto",
    "blood-font",
    "blood-http-cache",
    "blood-sandbox-ipc",
    "blood-webidl",
    "blood-wayland-shm",
]

VALIDATOR_RE = re.compile(r"^(validate_|is_valid_|is_.*valid|check_|verify_)[A-Za-z0-9_]*$")
FUNC_RE = re.compile(r"\b(?P<vis>pub\s+)?fn\s+(?P<name>[A-Za-z_][A-Za-z0-9_.]*)\s*")
RAW_TYPES = {"str", "Vec<u8>", "[u8]", "web_js.Value", "Value"}
SKIP_DIRS = {".git", ".blood", "build", "build-dev", "node_modules", ".cache", "tests"}


def _skip_string(src: str, i: int) -> tuple[int, str | None]:
    """Scan a string/char literal starting at src[i]; return (next_i, content|None)."""
    n = len(src)
    c = src[i]
    if c == '"':
        if src.startswith('"""', i):
            start = i + 3
            j = start
            while j < n:
                if src.startswith('"""', j):
                    return j + 3, src[start:j]
                if src[j] == "\\" and j + 1 < n:
                    j += 2
                else:
                    j += 1
            return n, src[start:n]
        start = i + 1
        j = start
        while j < n:
            if src[j] == "\\" and j + 1 < n:
                j += 2
                continue
            if src[j] == '"':
                return j + 1, src[start:j]
            j += 1
        return n, src[start:n]
    if c == "'":
        start = i + 1
        j = start
        while j < n:
            if src[j] == "\\" and j + 1 < n:
                j += 2
                continue
            if src[j] == "'":
                return j + 1, src[start:j]
            j += 1
        return n, src[start:n]
    return i + 1, None


def strip_line_comments(src: str) -> str:
    """Remove `//` line comments while preserving string literals."""
    out: list[str] = []
    i = 0
    n = len(src)
    while i < n:
        if src.startswith("//", i):
            j = src.find("\n", i)
            if j == -1:
                break
            out.append("\n")
            i = j + 1
            continue
        c = src[i]
        if c in ('"', "'"):
            nxt, _ = _skip_string(src, i)
            out.append(src[i:nxt])
            i = nxt
            continue
        out.append(c)
        i += 1
    return "".join(out)


def mask_strings(src: str) -> str:
    """Return a same-length copy with string/char literal contents blanked."""
    out: list[str] = []
    i = 0
    n = len(src)
    while i < n:
        c = src[i]
        if c in ('"', "'"):
            nxt, _ = _skip_string(src, i)
            out.append(" " * (nxt - i))
            i = nxt
            continue
        out.append(c)
        i += 1
    return "".join(out)


def string_literals(src: str) -> list[str]:
    """Collect string literal contents (comments should already be stripped)."""
    literals: list[str] = []
    i = 0
    n = len(src)
    while i < n:
        c = src[i]
        if c == '"':
            nxt, content = _skip_string(src, i)
            if content is not None:
                literals.append(content)
            i = nxt
            continue
        if c == "'":
            nxt, _ = _skip_string(src, i)
            i = nxt
            continue
        i += 1
    return literals


def _find_balanced(code: str, open_idx: int, open_ch: str, close_ch: str) -> int:
    depth = 0
    i = open_idx
    n = len(code)
    while i < n:
        ch = code[i]
        if ch == open_ch:
            depth += 1
        elif ch == close_ch:
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return -1


def _split_top_level(text: str, sep: str = ",") -> list[str]:
    parts: list[str] = []
    cur: list[str] = []
    paren = bracket = brace = angle = 0
    for ch in text:
        if ch == "(":
            paren += 1
        elif ch == ")":
            paren = max(0, paren - 1)
        elif ch == "[":
            bracket += 1
        elif ch == "]":
            bracket = max(0, bracket - 1)
        elif ch == "{":
            brace += 1
        elif ch == "}":
            brace = max(0, brace - 1)
        elif ch == "<":
            angle += 1
        elif ch == ">":
            angle = max(0, angle - 1)
        if ch == sep and paren == bracket == brace == angle == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    parts.append("".join(cur))
    return parts


def _find_top_level(text: str, needle: str) -> int:
    paren = bracket = brace = angle = 0
    for idx, ch in enumerate(text):
        if ch == needle and paren == bracket == brace == angle == 0:
            return idx
        if ch == "(":
            paren += 1
        elif ch == ")":
            paren = max(0, paren - 1)
        elif ch == "[":
            bracket += 1
        elif ch == "]":
            bracket = max(0, bracket - 1)
        elif ch == "{":
            brace += 1
        elif ch == "}":
            brace = max(0, brace - 1)
        elif ch == "<":
            angle += 1
        elif ch == ">":
            angle = max(0, angle - 1)
    return -1


def empty_metrics() -> dict[str, int]:
    return {m: 0 for m in METRICS}


def analyze_source(raw_src: str) -> dict[str, int]:
    """Compute parse-audit metrics for a single Blood source string."""
    metrics = empty_metrics()
    src = strip_line_comments(raw_src)
    literals = string_literals(src)
    metrics["nul_sentinel_literals"] = sum(
        1 for lit in literals if lit.startswith("\\0") or lit.startswith("\x00")
    )
    code = mask_strings(src)

    for match in FUNC_RE.finditer(code):
        name = match.group("name")
        is_pub = match.group("vis") is not None
        i = match.end()
        # Optional generic parameter list before the parameter list.
        if i < len(code) and code[i] == "<":
            close_gen = _find_balanced(code, i, "<", ">")
            if close_gen == -1:
                continue
            i = close_gen + 1
            while i < len(code) and code[i].isspace():
                i += 1
        if i >= len(code) or code[i] != "(":
            continue
        close_paren = _find_balanced(code, i, "(", ")")
        if close_paren == -1:
            continue
        params_text = code[i + 1 : close_paren]
        rest = code[close_paren + 1 :]
        returns_bool = re.match(r"\s*->\s*bool\b", rest) is not None

        bool_count = 0
        raw_count = 0
        for seg in _split_top_level(params_text, ","):
            seg = seg.strip()
            if not seg:
                continue
            colon = _find_top_level(seg, ":")
            if colon == -1:
                continue
            type_text = seg[colon + 1 :].strip()
            # Drop a trailing default value if present.
            eq = _find_top_level(type_text, "=")
            if eq != -1:
                type_text = type_text[:eq].strip()
            norm = re.sub(r"\s+", "", type_text)
            if norm == "bool":
                bool_count += 1
            if norm in RAW_TYPES:
                raw_count += 1

        metrics["bool_param_count"] += bool_count
        if bool_count >= 3:
            metrics["multi_bool_param_fns"] += 1
        metrics["all_raw_params"] += raw_count
        if is_pub:
            metrics["raw_boundary_params"] += raw_count

        base_name = name.split(".")[-1]
        if returns_bool and VALIDATOR_RE.match(base_name):
            metrics["bool_validators"] += 1
            if is_pub:
                metrics["pub_bool_validators"] += 1
    return metrics


def is_production_file(path: Path, repo_root: Path) -> bool:
    rel = path.relative_to(repo_root)
    if any(part == "tests" for part in rel.parts[:-1]):
        return False
    name = path.name.lower()
    if fnmatch.fnmatch(name, "*_tests.blood") or fnmatch.fnmatch(name, "*test*.blood"):
        return False
    return True


def analyze_repo(repo_path: Path) -> dict[str, int]:
    total = empty_metrics()
    if not repo_path.is_dir():
        raise FileNotFoundError(f"repo directory not found: {repo_path}")
    for dirpath, dirnames, filenames in os.walk(repo_path):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for filename in sorted(filenames):
            if not filename.endswith(".blood"):
                continue
            path = Path(dirpath) / filename
            if not is_production_file(path, repo_path):
                continue
            try:
                src = path.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                src = path.read_text(encoding="utf-8", errors="replace")
            file_metrics = analyze_source(src)
            for m in METRICS:
                total[m] += file_metrics[m]
    return total


def _parse_repo_specs(specs: list[str], root: Path, explicit_root: bool = True) -> list[tuple[str, Path]]:
    result: list[tuple[str, Path]] = []
    for spec in specs:
        if "=" in spec:
            name, raw_path = spec.split("=", 1)
            name = name.strip()
        else:
            raw_path = spec
            name = Path(raw_path).name
        path = Path(raw_path)
        if not path.is_absolute() and explicit_root:
            path = root / path
        result.append((name, path))
    return result


def _repo_specs_for_mode(args, baseline: dict | None, root: Path, explicit_root: bool = True) -> list[tuple[str, Path]]:
    if args.repos:
        return _parse_repo_specs(args.repos, root, explicit_root)
    if baseline:
        names = list(baseline.keys())
    else:
        names = DEFAULT_REPOS
    return [(name, root / name) for name in names]


def _print_table(report: dict[str, dict[str, int]]) -> None:
    headers = [
        "repo",
        "pub_bool_validators",
        "bool_validators",
        "bool_param_count",
        "multi_bool_param_fns",
        "raw_boundary_params",
        "all_raw_params",
        "nul_sentinel_literals",
    ]
    rows = [[name] + [str(report[name][m]) for m in METRICS] for name in report]
    widths = [
        max(len(headers[i]), *(len(r[i]) for r in rows)) if rows else len(headers[i])
        for i in range(len(headers))
    ]
    def fmt(row: list[str]) -> str:
        return "  ".join(cell.ljust(widths[i]) for i, cell in enumerate(row))
    print(fmt(headers))
    print("  ".join("-" * w for w in widths))
    for row in rows:
        print(fmt(row))


def _run_self_test() -> int:
    fixture = r'''
// pub fn validate_comment(x: str) -> bool { true }
// "\0 in comment"
namespace demo

priv const URL: str = "http://example.test/path"
priv const S1: str = "\0hidden"
priv const S2: str = "normal \0 not leading"
priv const S3: str = "\0"

priv fn helper(a: bool, b: bool, c: bool, d: str) -> bool { true }
pub fn validate_x(x: str) -> bool { true }
pub fn is_valid_y(s: str, raw: Vec<u8>, slice: [u8], v: web_js.Value, v2: Value) -> bool { true }
pub fn check_thing(a: bool, b: bool) -> bool { true }
priv fn is_valid_internal(z: str) -> bool { true }
pub fn verify_fail(s: str) -> i32 { 0 }
pub fn other(x: str, y: str, n: bool) -> bool { true }
'''
    expected = {
        "pub_bool_validators": 3,
        "bool_validators": 4,
        "bool_param_count": 6,
        "multi_bool_param_fns": 1,
        "raw_boundary_params": 9,
        "all_raw_params": 11,
        "nul_sentinel_literals": 2,
    }
    got = analyze_source(fixture)
    if got != expected:
        print("audit_parse self-test FAILED", file=sys.stderr)
        print(f"expected: {expected}", file=sys.stderr)
        print(f"got:      {got}", file=sys.stderr)
        return 1
    print("audit_parse self-test OK")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        default=None,
        help="parent directory containing repos for default repo names and relative --repos (if omitted, relative --repos resolve against cwd)",
    )
    parser.add_argument(
        "--repos",
        action="append",
        default=[],
        metavar="NAME=PATH",
        help="repo spec (repeatable); relative paths resolve against --root",
    )
    parser.add_argument("--baseline", default=str(Path(__file__).resolve().parent / "audit_parse_baseline.json"))
    parser.add_argument("--report", action="store_true", help="print table and JSON report")
    parser.add_argument("--check", action="store_true", help="check metrics against baseline (downward ratchet)")
    parser.add_argument("--update-baseline", action="store_true", help="update baseline (refuses increases)")
    parser.add_argument("--force", action="store_true", help="allow baseline increases with --update-baseline")
    parser.add_argument("--self-test", action="store_true", help="run inline parser self-test")
    args = parser.parse_args(argv)

    if args.self_test:
        return _run_self_test()

    explicit_root = args.root is not None
    root = Path(args.root) if explicit_root else Path(__file__).resolve().parent.parent.parent
    baseline_path = Path(args.baseline)
    baseline = None
    if baseline_path.is_file():
        baseline = json.loads(baseline_path.read_text(encoding="utf-8"))

    specs = _repo_specs_for_mode(args, baseline, root, explicit_root)
    report: dict[str, dict[str, int]] = {}
    try:
        for name, path in specs:
            report[name] = analyze_repo(path)
    except FileNotFoundError as exc:
        print(f"audit_parse: {exc}", file=sys.stderr)
        return 1

    if args.check:
        _print_table(report)
        base = baseline or {}
        failures: list[str] = []
        for name, metrics in report.items():
            repo_base = base.get(name, {})
            for m in METRICS:
                b = int(repo_base.get(m, 0))
                val = metrics[m]
                if val > b:
                    failures.append(f"{name}.{m}: {val} > baseline {b}")
        if failures:
            print("audit_parse: ratchet FAILED", file=sys.stderr)
            for failure in failures:
                print(f"  {failure}", file=sys.stderr)
            return 1
        print(f"audit_parse: baseline check OK ({len(report)} repos)")
        return 0

    if args.update_baseline:
        base = dict(baseline or {})
        refused: list[str] = []
        updated: dict[str, dict[str, int]] = {}
        for name, metrics in report.items():
            old = base.get(name)
            if old is None:
                updated[name] = metrics
                continue
            new_entry = dict(old)
            for m in METRICS:
                old_val = int(old.get(m, 0))
                val = metrics[m]
                if val > old_val and not args.force:
                    refused.append(f"{name}.{m}: {val} > baseline {old_val}")
                else:
                    new_entry[m] = val
            updated[name] = new_entry
        if refused:
            print("audit_parse: refusing baseline increase (use --force to override)", file=sys.stderr)
            for item in refused:
                print(f"  {item}", file=sys.stderr)
            return 1
        baseline_path.parent.mkdir(parents=True, exist_ok=True)
        baseline_path.write_text(json.dumps(updated, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        print(f"audit_parse: updated {baseline_path} ({len(updated)} repos)")
        return 0

    # Default / --report: table + JSON.
    _print_table(report)
    print(json.dumps(report, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
