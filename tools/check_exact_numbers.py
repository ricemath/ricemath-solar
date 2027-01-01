# Exact numbers use integer fractions; cited marks measured values, exact-ok marks limits or tables.
"""Reject rounded decimal literals in the hand-written Rust scope."""

from __future__ import annotations

import argparse
import re
from fractions import Fraction
from pathlib import Path

SKIP = re.compile(
    r"//[^\n]*|/\*|(?:br|cr|r)(?P<hashes>\#*)\"|(?:b|c)?\""
    r"|'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])'"
)
NUMBER = re.compile(
    r"0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[ui][0-9]+|usize|isize)?"
    r"|[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9_]+)?(?:_?(?:f32|f64|[ui][0-9]+|usize|isize))?"
)
TOKEN = re.compile(r"[a-zA-Z_][a-zA-Z_0-9]*|\.\.=?|[^\s]")
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")


def blank(text: str) -> str:
    """Hide non-code characters while preserving offsets and newlines."""
    return re.sub(r"[^\n]", " ", text)


def quoted_end(text: str, start: int) -> int:
    """Find the end of a string, skipping escaped quotes and backslashes."""
    match = re.compile(r'\\[\s\S]|"').search(text, start)
    while match and match[0] != '"':
        match = re.compile(r'\\[\s\S]|"').search(text, match.end())
    return match.end() if match else len(text)


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    for match in re.finditer(r"/\*|\*/", text[start:]):
        depth += 1 if match[0] == "/*" else -1
        if depth == 0:
            return start + match.end()
    return len(text)


def hide_noncode(text: str) -> tuple[str, dict[int, str]]:
    """Mask comments and quoted literals, retaining real line comments for marks."""
    comments: dict[int, str] = {}
    chunks: list[str] = []
    pos = 0
    while match := SKIP.search(text, pos):
        start, end = match.span()
        chunks.append(text[pos:start])
        lexeme = match[0]
        if lexeme.startswith("//"):
            comments[text.count("\n", 0, start) + 1] = lexeme[2:].strip()
        elif lexeme == "/*":
            end = block_end(text, end)
        elif match["hashes"] is not None:
            closing = '"' + match["hashes"]
            closing_at = text.find(closing, end)
            end = len(text) if closing_at < 0 else closing_at + len(closing)
        elif lexeme.endswith('"'):
            end = quoted_end(text, end)
        chunks.append(blank(text[start:end]))
        pos = end
    chunks.append(text[pos:])
    return "".join(chunks), comments


def decimal_literals(code: str, previous: str) -> tuple[list[str], str]:
    """Read decimal number tokens, distinguishing tuple indices and integer syntax."""
    literals: list[str] = []
    pos = 0
    while pos < len(code):
        if code[pos].isspace():
            pos += 1
            continue
        pattern = re.compile(r"[0-9]+") if previous == "." else NUMBER
        match = pattern.match(code, pos)
        if match:
            literal = match[0]
            if previous != "." and not literal.startswith(("0x", "0o", "0b")):
                value = re.sub(r"_?(?:f(?:32|64)|[ui](?:[0-9]+|size))$", "", literal)
                if any(char in value for char in ".eE") or literal.endswith(("f32", "f64")):
                    literals.append(literal)
        else:
            match = TOKEN.match(code, pos)
        if match is None:
            pos += 1
            continue
        previous = match[0]
        pos = match.end()
    return literals, previous


def is_exact(literal: str) -> bool:
    """Test the exact decimal fraction without first rounding it to binary float."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def line_mark(comment: str, active: set[str]) -> tuple[bool, bool]:
    """Update block marks and return whether the line is marked or malformed."""
    match = MARK.fullmatch(comment)
    if match:
        kind, begin, reason = match.groups()
        if not reason.strip():
            return False, True
        if begin:
            active.add(kind)
        return True, False
    if comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
    return bool(active), False


def check_text(text: str, name: str) -> list[str]:
    """Return diagnostics for unmarked inexact literals in Rust text."""
    code, comments = hide_noncode(text)
    errors: list[str] = []
    active: set[str] = set()
    previous = ""
    for line, content in enumerate(code.splitlines(), 1):
        if content.strip() == "#[cfg(test)]":
            break
        marked, malformed = line_mark(comments.get(line, ""), active)
        if malformed:
            errors.append(f"{name}:{line}: mark requires text after the colon")
        literals, previous = decimal_literals(content, previous)
        errors.extend(
            f"{name}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in literals
            if not marked and not is_exact(literal)
        )
    return errors


def self_test() -> None:
    """Exercise each required passing and failing Rust form in memory."""
    passing = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "1usize + 2_isize + 3u128 + 4_i64 + 0xFF_u8 + 0b1u32 + 0o7usize",
        "pair.\n0 + pair.1.\n0; 1..2.5; 1..=2.5",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'0'; '\\x30'; '\\u{0030}'; b'0'; '\\''; '\"'",
        'r###"0.1 " 0.2"###; br#"0.3"#; cr"0.7"',
        '"escaped \\" 0.1"; b"0.2"; c"0.3"',
        'r#"\n#[cfg(test)]\n"#; 1.0 / 3.0',
        "/* #[cfg(test)] /* 0.1 */ */ 0.5",
        "0.0009765625 + 125e-3 + 1_000.125_f64 + 0.0e-100",
    )
    for source in passing:
        assert not check_text(source, "case.rs"), source
    failing = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// exact-ok-begin:   ",
        "// cited:   ",
        "// exact-ok:",
        '0.1; "// cited: hidden"',
        "0.1; /* // cited: hidden */",
        'r#"\n#[cfg(test)]\n"#; 0.1',
        "/* #[cfg(test)] */ 0.1",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end\n0.1",
        "// cited-end\n0.1",
        "0.1; // note: cited: x",
    )
    for source in failing:
        assert check_text(source, "case.rs"), source
    assert check_text("\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def main() -> int:
    """Run the in-memory tests or validate each path in the repository scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    errors: list[str] = []
    try:
        paths = Path("tools/exact_scope.txt").read_text(encoding="utf-8").splitlines()
        for name in filter(None, paths):
            path = Path(name)
            if not path.is_file():
                errors.append(f"{name}: scope path is not a file")
                continue
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    except (OSError, UnicodeError) as error:
        errors.append(f"check_exact_numbers: {error}")
    if errors:
        for error in errors:
            print(error)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
