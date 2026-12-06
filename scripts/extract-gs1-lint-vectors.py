#!/usr/bin/env python3
"""Extract the reference linter unit-test vectors into fixtures/gs1/lint-vectors.tsv.

Usage:
    python3 scripts/extract-gs1-lint-vectors.py SRC_DIR [--output PATH]

SRC_DIR is the `src/` directory of a gs1-syntax-dictionary checkout at tag 2026-01-27, with
src/lint_cset64.c taken from commit 022da73889ef5347928b376d383d8d77171a8f69, which holds the
CSET 64 fixes made after the tag (the scanner's Linter::Cset64 follows them). Every
`UNIT_TEST_PASS(gs1_lint_X, "...")` and `UNIT_TEST_FAIL(gs1_lint_X, "...", GS1_LINTER_E,
"...")` call of the `lint_*.c` files is written as one row. The loop-generated cases of
lint_gcppos1.c and lint_gcppos2.c are not macro calls; the scanner's
crates/qrcode-ai-scanner/src/gs1/syntax_tests/lint_vectors.rs ports them by
hand. Standard library only; deterministic output.

Row format, tab-separated, with `\\`, `\\t` and `\\xHH` escapes in the data and markup fields:
    linter  PASS|FAIL  data  CODE  markup  file:line
CODE and markup are `-` on PASS rows. The markup is the reference highlight: the data with
`*` inserted before and after the reported range.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT_OUTPUT = ROOT / "fixtures" / "gs1" / "lint-vectors.tsv"

CALL_RX = re.compile(r"UNIT_TEST_(PASS|FAIL)\s*\(", re.S)
STRING_RX = re.compile(r'"((?:[^"\\\n]|\\.)*)"', re.S)


class VectorError(Exception):
    pass


def c_unescape(literal: str, where: str) -> bytes:
    out = bytearray()
    i = 0
    simple = {"n": 10, "t": 9, "r": 13, "0": 0, "\\": 92, '"': 34, "'": 39, "?": 63, "a": 7,
              "b": 8, "f": 12, "v": 11}
    while i < len(literal):
        char = literal[i]
        if char != "\\":
            out.extend(char.encode("utf-8"))
            i += 1
            continue
        nxt = literal[i + 1]
        if nxt == "x":
            j = i + 2
            while j < len(literal) and literal[j] in "0123456789abcdefABCDEF":
                j += 1
            value = int(literal[i + 2:j], 16)
            if value > 0xFF:
                raise VectorError(f"{where}: hex escape out of range")
            out.append(value)
            i = j
        elif nxt in "01234567" and nxt != "0" or (nxt == "0" and i + 2 < len(literal) and literal[i + 2] in "01234567"):
            j = i + 1
            while j < len(literal) and j < i + 4 and literal[j] in "01234567":
                j += 1
            out.append(int(literal[i + 1:j], 8))
            i = j
        elif nxt in simple:
            out.append(simple[nxt])
            i += 2
        else:
            raise VectorError(f"{where}: unknown escape \\{nxt}")
    return bytes(out)


def split_args(text: str, start: int) -> tuple[list[str], int]:
    """Split the arguments of a call whose '(' is just before `start`."""
    args, depth, current, i = [], 0, [], start
    while i < len(text):
        char = text[i]
        if char == '"':
            match = STRING_RX.match(text, i)
            if not match:
                raise VectorError("unterminated string")
            current.append(match.group(0))
            i = match.end()
            continue
        if char == "/" and text.startswith("//", i):
            i = text.index("\n", i)
            continue
        if char == "/" and text.startswith("/*", i):
            i = text.index("*/", i) + 2
            continue
        if char == "(":
            depth += 1
        elif char == ")":
            if depth == 0:
                args.append("".join(current).strip())
                return args, i + 1
            depth -= 1
        elif char == "," and depth == 0:
            args.append("".join(current).strip())
            current = []
            i += 1
            continue
        current.append(char)
        i += 1
    raise VectorError("unterminated call")


def string_arg(arg: str, where: str) -> bytes:
    parts = STRING_RX.findall(arg)
    rest = STRING_RX.sub("", arg).strip()
    if not parts or rest:
        raise VectorError(f"{where}: argument is not a string literal: {arg!r}")
    return b"".join(c_unescape(part, where) for part in parts)


def escape(data: bytes) -> str:
    out = []
    for byte in data:
        if byte == 0x5C:
            out.append("\\\\")
        elif 0x20 <= byte < 0x7F:
            out.append(chr(byte))
        else:
            out.append(f"\\x{byte:02x}")
    return "".join(out)


def extract(src_dir: pathlib.Path) -> list[str]:
    rows = []
    for path in sorted(src_dir.glob("lint_*.c")):
        text = path.read_text(encoding="utf-8")
        marker = text.find("#ifdef UNIT_TESTS")
        if marker < 0:
            continue
        for match in CALL_RX.finditer(text, marker):
            lineno = text.count("\n", 0, match.start()) + 1
            where = f"{path.name}:{lineno}"
            args, _ = split_args(text, match.end())
            func = args[0]
            if not func.startswith("gs1_lint_"):
                raise VectorError(f"{where}: unexpected function {func!r}")
            linter = func[len("gs1_lint_"):]
            if not args[1].startswith('"'):
                # Loop-generated case (lint_gcppos1.c, lint_gcppos2.c): ported by hand.
                continue
            data = string_arg(args[1], where)
            if match.group(1) == "PASS":
                if len(args) != 2:
                    raise VectorError(f"{where}: PASS with {len(args)} arguments")
                rows.append("\t".join([linter, "PASS", escape(data), "-", "-", where]))
            else:
                if len(args) != 4 or not args[2].startswith("GS1_LINTER_"):
                    raise VectorError(f"{where}: malformed FAIL")
                code = args[2][len("GS1_LINTER_"):]
                markup = string_arg(args[3], where)
                rows.append("\t".join([linter, "FAIL", escape(data), code, escape(markup), where]))
    return rows


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("src_dir", type=pathlib.Path)
    parser.add_argument("--output", type=pathlib.Path, default=DEFAULT_OUTPUT)
    args = parser.parse_args()
    try:
        rows = extract(args.src_dir)
    except (OSError, UnicodeDecodeError, VectorError, ValueError) as error:
        print(f"extract_lint_vectors: {error}", file=sys.stderr)
        return 1
    header = (
        "# Reference linter unit-test vectors, extracted by scripts/extract-gs1-lint-vectors.py from\n"
        "# the lint_*.c files of the GS1 Barcode Syntax Dictionary, tag 2026-01-27, with\n"
        "# lint_cset64.c from commit 022da73889ef5347928b376d383d8d77171a8f69\n"
        "# (Copyright (c) 2022-2026 GS1 AISBL, Apache License 2.0).\n"
        "# linter\tPASS|FAIL\tdata\tCODE\tmarkup\tsource\n"
    )
    args.output.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")
    print(f"extract_lint_vectors: {len(rows)} vectors -> {args.output}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
