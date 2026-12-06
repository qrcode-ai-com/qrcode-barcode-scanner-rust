#!/usr/bin/env python3
"""Generate the GS1 Application Identifier table from the vendored GS1 Barcode Syntax Dictionary.

Usage:
    python3 scripts/gen-gs1-dictionary.py            write the table
    python3 scripts/gen-gs1-dictionary.py --check    fail when the table or the vendored file moved

The dictionary is crates/qrcode-ai-scanner/third_party/gs1-syntax-dictionary/
gs1-syntax-dictionary.txt (Apache License 2.0, see the LICENSE and NOTICE next to it); the table
is crates/qrcode-ai-scanner/src/gs1/dict_generated.rs. Standard library only. The output is
deterministic: the same dictionary always gives the same bytes. The grammar mirrors the
reference table builder of the GS1 Syntax Engine (build-embedded-ai-table.pl), but this
generator refuses anything it does not understand (unknown flags, attribute keys or linter
names) instead of passing it through.

The table carries what the scanner validates with: the predefined-length flag, the components
(character set, lengths, optional marker, linters), the req= and ex= association attributes,
and the two GS1 Digital Link attributes: the ? flag (the AI is permitted as a data attribute)
and dlpkey (the AI is a primary key, with its alternative sequences of ordered, optional key
qualifiers). The data titles and the source lines are parsed and checked, but not written.

--check also compares the vendored file with the SHA-256 recorded below, so a changed
dictionary is a deliberate edit of this script, of the NOTICE and of the table together.
"""

from __future__ import annotations

import argparse
import difflib
import hashlib
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CRATE = ROOT / "crates" / "qrcode-ai-scanner"
DEFAULT_DICTIONARY = CRATE / "third_party" / "gs1-syntax-dictionary" / "gs1-syntax-dictionary.txt"
DEFAULT_OUTPUT = CRATE / "src" / "gs1" / "dict_generated.rs"

# Tag 2026-01-27 of https://github.com/gs1/gs1-syntax-dictionary, commit
# 8ad003f83a4ba6c2179ce15d578fae27d6580909 (the NOTICE records the same).
DICTIONARY_SHA256 = "6461ece7c03420fb27a3f18163ef9a08694aa4bb2491dea25f63bcdf22451a99"

# The 39 linters of the dictionary release, by dictionary name. The Rust variant is the name
# with its first letter in upper case.
LINTERS = [
    "couponcode", "couponposoffer", "cset39", "cset64", "cset82", "csetnumeric", "csum",
    "csumalpha", "gcppos1", "gcppos2", "hasnondigit", "hh", "hhmi", "hyphen", "iban",
    "importeridx", "iso3166", "iso3166999", "iso3166alpha2", "iso4217", "iso5218", "latitude",
    "longitude", "mediatype", "mi", "nonzero", "nozeroprefix", "packagetype", "pcenc",
    "pieceoftotal", "posinseqslash", "ss", "winding", "yesno", "yymmd0", "yymmdd", "yyyymmd0",
    "yyyymmdd", "zero",
]

CSETS = {"N": "Cset::Numeric", "X": "Cset::Cset82", "Y": "Cset::Cset39", "Z": "Cset::Cset64"}

AI_RX = r"(?:0\d|[1-9]\d{1,3})"
AI_RANGE_RX = rf"{AI_RX}(?:-{AI_RX})?"
FLAGS_RX = r"[*?!\"%&'()+,.:;<=>@\[_`{|}~$\-/\\\]^]+"
TYPE_MAND_RX = r"[XNYZ](?:[1-9]\d?|\.\.[1-9]\d?)"
TYPE_RX = rf"(?:{TYPE_MAND_RX}|\[{TYPE_MAND_RX}\])"
COMP_RX = rf"{TYPE_RX}(?:,\w+)*"
SPEC_RX = rf"{COMP_RX}(?:\s+{COMP_RX})*"
KEYVAL_RX = r"(?:\w+=\S+|\w+)"
ENTRY_RX = re.compile(
    rf"^(?P<ais>{AI_RANGE_RX})"
    rf"(?:\s+(?P<flags>{FLAGS_RX}))?"
    rf"\s+(?P<spec>{SPEC_RX})"
    rf"(?:\s+(?P<keyvals>(?:{KEYVAL_RX}\s+)*{KEYVAL_RX}))?"
    rf"(?:\s+\#\s(?P<title>\S.*\S))?"
    rf"\s*$",
    re.ASCII,
)
COMPONENT_TYPE_RX = re.compile(r"^(\[?)([XNYZ])(\.\.)?(\d+)\]?$", re.ASCII)
AI_TOKEN_RX = re.compile(r"^\d{2,4}$", re.ASCII)
PATTERN_TOKEN_RX = re.compile(r"^\d{2,4}n*$", re.ASCII)
RELEASE_RX = re.compile(r"^#\s*Release:\s*(\S+)\s*$")


class DictionaryError(Exception):
    pass


def parse_component(text: str, lineno: int) -> dict:
    head, _, linters = text.partition(",")
    match = COMPONENT_TYPE_RX.match(head)
    if not match:
        raise DictionaryError(f"line {lineno}: bad component type {head!r}")
    optional = match.group(1) == "["
    if optional != head.endswith("]"):
        raise DictionaryError(f"line {lineno}: unbalanced optional marker in {head!r}")
    length = int(match.group(4))
    minimum = 1 if match.group(3) else length
    if length < 1 or length > 99:
        raise DictionaryError(f"line {lineno}: component length out of range in {head!r}")
    names = [name for name in linters.split(",") if name] if linters else []
    for name in names:
        if name not in LINTERS:
            raise DictionaryError(f"line {lineno}: unknown linter {name!r}")
    return {
        "cset": match.group(2),
        "min": minimum,
        "max": length,
        "optional": optional,
        "linters": names,
    }


def parse_tokens(value: str, lineno: int, allow_patterns: bool) -> list[str]:
    tokens = value.split(",")
    rx = PATTERN_TOKEN_RX if allow_patterns else AI_TOKEN_RX
    for token in tokens:
        if not rx.match(token) or len(token) > 4:
            raise DictionaryError(f"line {lineno}: bad AI token {token!r}")
    return tokens


def parse_line(line: str, lineno: int) -> dict:
    match = ENTRY_RX.match(line)
    if not match:
        raise DictionaryError(f"line {lineno}: bad entry {line!r}")
    ais = match.group("ais")
    first, _, last = ais.partition("-")
    last = last or first
    if len(first) != len(last) or int(first) > int(last):
        raise DictionaryError(f"line {lineno}: bad AI range {ais!r}")
    flags = match.group("flags") or ""
    for flag in flags:
        if flag not in "*?":
            raise DictionaryError(f"line {lineno}: unknown flag {flag!r}")
    components = [parse_component(part, lineno) for part in match.group("spec").split()]
    requirements: list[list[list[str]]] = []
    exclusions: list[str] = []
    dlpkey_seen = False
    dl_key: list[list[str]] | None = None
    for keyval in (match.group("keyvals") or "").split():
        key, has_value, value = keyval.partition("=")
        if key == "req" and has_value:
            alternatives = []
            for alternative in value.split(","):
                group = alternative.split("+")
                for token in group:
                    parse_tokens(token, lineno, allow_patterns=True)
                alternatives.append(group)
            requirements.append(alternatives)
        elif key == "ex" and has_value:
            exclusions.extend(parse_tokens(value, lineno, allow_patterns=True))
        elif key == "dlpkey":
            if dlpkey_seen:
                raise DictionaryError(f"line {lineno}: repeated dlpkey")
            dlpkey_seen = True
            dl_key = []
            if has_value:
                for path in value.split("|"):
                    dl_key.append(parse_tokens(path, lineno, allow_patterns=False))
        else:
            raise DictionaryError(f"line {lineno}: unknown attribute {keyval!r}")
    return {
        "first": int(first),
        "last": int(last),
        "width": len(first),
        "predefined": "*" in flags,
        "components": components,
        "requirements": requirements,
        "exclusions": exclusions,
        "dl_attribute": "?" in flags,
        "dl_key": dl_key,
    }


def parse_dictionary(text: str) -> tuple[str, int, list[dict]]:
    release = None
    entries = []
    entry_lines = 0
    for lineno, raw in enumerate(text.splitlines(), start=1):
        line = raw.rstrip("\n")
        if line.startswith("#"):
            found = RELEASE_RX.match(line)
            if found and release is None:
                release = found.group(1)
            continue
        if not line.strip():
            continue
        entry_lines += 1
        parsed = parse_line(line, lineno)
        for number in range(parsed["first"], parsed["last"] + 1):
            ai = str(number).zfill(parsed["width"])
            entries.append(dict(parsed, ai=ai))
    if release is None:
        raise DictionaryError("no '# Release:' line")
    entries.sort(key=lambda entry: entry["ai"])
    seen = set()
    for entry in entries:
        if entry["ai"] in seen:
            raise DictionaryError(f"AI {entry['ai']} defined twice")
        seen.add(entry["ai"])
    return release, entry_lines, entries


def rust_str(value: str) -> str:
    out = []
    for char in value:
        if char in "\\\"":
            out.append("\\" + char)
        elif 0x20 <= ord(char) < 0x7F:
            out.append(char)
        else:
            out.append(f"\\u{{{ord(char):x}}}")
    return '"' + "".join(out) + '"'


def rust_str_slice(values: list[str]) -> str:
    return "&[" + ", ".join(rust_str(value) for value in values) + "]"


def render(release: str, entry_lines: int, entries: list[dict]) -> str:
    statics: dict[str, dict[str, str]] = {"C": {}, "R": {}, "X": {}, "Q": {}}
    order: list[tuple[str, str, str, str]] = []

    def intern(kind: str, body: str, rust_type: str) -> str:
        table = statics[kind]
        if body not in table:
            name = f"{kind}{len(table)}"
            table[body] = name
            order.append((name, rust_type, body, kind))
        return table[body]

    rows = []
    for entry in entries:
        comps = []
        for comp in entry["components"]:
            linters = ", ".join("Linter::" + name[0].upper() + name[1:] for name in comp["linters"])
            comps.append(
                "Component { "
                f"cset: {CSETS[comp['cset']]}, min: {comp['min']}, max: {comp['max']}, "
                f"optional: {'true' if comp['optional'] else 'false'}, linters: &[{linters}] }}"
            )
        comp_name = intern(
            "C", "[\n    " + ",\n    ".join(comps) + ",\n]", f"[Component; {len(comps)}]"
        )
        if entry["requirements"]:
            reqs = []
            for alternatives in entry["requirements"]:
                alts = ", ".join(rust_str_slice(group) for group in alternatives)
                reqs.append(f"Requirement {{ alternatives: &[{alts}] }}")
            req_ref = "&" + intern(
                "R", "[\n    " + ",\n    ".join(reqs) + ",\n]", f"[Requirement; {len(reqs)}]"
            )
        else:
            req_ref = "&[]"
        if entry["exclusions"]:
            ex_ref = "&" + intern(
                "X",
                "[" + ", ".join(rust_str(token) for token in entry["exclusions"]) + "]",
                f"[&str; {len(entry['exclusions'])}]",
            )
        else:
            ex_ref = "&[]"
        if entry["dl_key"] is None:
            key_ref = "None"
        elif entry["dl_key"]:
            key_ref = "Some(&" + intern(
                "Q",
                "[" + ", ".join(rust_str_slice(path) for path in entry["dl_key"]) + "]",
                f"[&[&str]; {len(entry['dl_key'])}]",
            ) + ")"
        else:
            key_ref = "Some(&[])"
        rows.append(
            f"    AiEntry {{ ai: {rust_str(entry['ai'])}, "
            f"predefined_length: {'true' if entry['predefined'] else 'false'}, "
            f"components: &{comp_name}, requirements: {req_ref}, exclusions: {ex_ref}, "
            f"dl_attribute: {'true' if entry['dl_attribute'] else 'false'}, "
            f"dl_key: {key_ref} }},\n"
        )

    out = [
        "// @generated by scripts/gen-gs1-dictionary.py from\n",
        "// crates/qrcode-ai-scanner/third_party/gs1-syntax-dictionary/gs1-syntax-dictionary.txt.\n",
        "// Do not edit by hand: change the generator or the vendored dictionary, then run\n",
        "// `python3 scripts/gen-gs1-dictionary.py` (CI runs it with --check).\n",
        "//\n",
        "// Data derived from the GS1 Barcode Syntax Dictionary (Apache License 2.0; see\n",
        "// third_party/gs1-syntax-dictionary/LICENSE and NOTICE in this crate).\n",
        "\n",
        "use super::dict::{AiEntry, Component, Cset, Requirement};\n",
        "use super::lint::Linter;\n",
        "\n",
        f"pub(crate) const RELEASE: &str = {rust_str(release)};\n",
        "#[cfg(test)]\n",
        f"pub(crate) const ENTRY_LINES: usize = {entry_lines};\n",
        "\n",
    ]
    for kind in ("C", "R", "X", "Q"):
        for name, rust_type, body, item_kind in order:
            if item_kind == kind:
                out.append(f"static {name}: {rust_type} = {body};\n")
        out.append("\n")
    out.append(f"pub(crate) static TABLE: [AiEntry; {len(entries)}] = [\n")
    out.extend(rows)
    out.append("];\n")
    return "".join(out)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--dictionary", type=pathlib.Path, default=DEFAULT_DICTIONARY)
    parser.add_argument("--output", type=pathlib.Path, default=DEFAULT_OUTPUT)
    parser.add_argument(
        "--check",
        action="store_true",
        help="compare instead of writing; also check the vendored file's SHA-256",
    )
    args = parser.parse_args()
    try:
        data = args.dictionary.read_bytes()
        release, entry_lines, entries = parse_dictionary(data.decode("utf-8"))
    except (OSError, UnicodeDecodeError, DictionaryError) as error:
        print(f"gen-gs1-dictionary: {error}", file=sys.stderr)
        return 1
    rendered = render(release, entry_lines, entries)
    summary = f"release {release}, {entry_lines} entry lines, {len(entries)} AIs"
    if not args.check:
        args.output.write_text(rendered, encoding="utf-8")
        print(f"gen-gs1-dictionary: {summary} -> {args.output}", file=sys.stderr)
        return 0
    status = 0
    digest = hashlib.sha256(data).hexdigest()
    if digest != DICTIONARY_SHA256:
        print(
            f"gen-gs1-dictionary: {args.dictionary} has SHA-256 {digest}, expected "
            f"{DICTIONARY_SHA256}: update the vendored file, its NOTICE and this script together",
            file=sys.stderr,
        )
        status = 1
    try:
        current = args.output.read_text(encoding="utf-8")
    except OSError as error:
        print(f"gen-gs1-dictionary: {error}", file=sys.stderr)
        return 1
    if current != rendered:
        diff = difflib.unified_diff(
            current.splitlines(keepends=True),
            rendered.splitlines(keepends=True),
            fromfile=str(args.output),
            tofile="generated",
            n=1,
        )
        sys.stderr.writelines(list(diff)[:40])
        print(
            f"gen-gs1-dictionary: {args.output} is stale; run python3 scripts/gen-gs1-dictionary.py",
            file=sys.stderr,
        )
        status = 1
    if status == 0:
        print(f"gen-gs1-dictionary: {summary}, table up to date")
    return status


if __name__ == "__main__":
    sys.exit(main())
