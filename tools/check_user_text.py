"""Check that the text a user reads has no words from the work on the library.

Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "SOLAR-" followed by at least three more capital words joined by "-";
  - "Row " or "task " before a capital word that starts with "SOLAR-".

It does not read cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/ and docs/sources/: names such as RM-...-OK are real COBOL names there.

Run from anywhere: python3 tools/check_user_text.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each has a reason; the check skips them.
WORK_NOTES = {
    "docs/worker-notes/": "run notes written by the factory; no page links to them",
}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bSOLAR-[A-Z0-9]+(?:-[A-Z0-9]+){2,}\b")
ROW_OR_TASK = re.compile(r"\b(?:Row|task) +`?SOLAR-")
CITATION = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):\s*(.*)$")
DOC_COMMENT = re.compile(r"^\s*//[/!](.*)$")
ANY_LINE = re.compile(r"(.*)")

RULES = [
    (PLAN_ROW, "plan row"),
    (TASK_NAME, "task name"),
    (ROW_OR_TASK, "Row/task before a task name"),
]


def problems_in_line(text: str) -> list[str]:
    """Return the labels of the rules that the line breaks."""
    return [label for pattern, label in RULES if pattern.search(text)]


def citation_lines(
    path: Path, pattern: re.Pattern[str] = CITATION, group: int = 2
) -> list[tuple[int, str]]:
    """Return (line number, text) for each line that matches pattern."""
    found = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        match = pattern.match(line)
        if match:
            found.append((number, match.group(group)))
    return found


def markdown_lines(path: Path) -> list[tuple[int, str]]:
    """Return (line number, text) outside fenced code blocks."""
    fenced = False
    kept = []
    for number, text in citation_lines(path, ANY_LINE, 1):
        if text.lstrip().startswith("```"):
            fenced = not fenced
        elif not fenced:
            kept.append((number, text))
    return kept


def files_to_check(root: Path) -> tuple[list[Path], list[Path], list[Path]]:
    """Return the markdown files, the spec files and the Rust sources to check."""
    globbed = [p for pattern in ("README.md", "CHANGELOG.md", "*/README.md", "docs/*.md")
               for p in root.glob(pattern)]
    globbed += [p for folder in ("docs/pages", "docs/guide", "docs/validation")
                for p in (root / folder).rglob("*.md")]
    markdown = sorted({p for p in globbed if p.is_file() and not any(
        p.relative_to(root).as_posix().startswith(skip) for skip in WORK_NOTES)})
    specs = sorted((root / "spec").glob("*.yaml"))
    sources = sorted((root / "src").rglob("*.rs"))
    return markdown, specs, sources


def check(root: Path) -> tuple[list[tuple[Path, int, str, str]], int]:
    """Return the failures (path, line, rule, text) and the number of files read."""
    failures = []
    markdown, specs, sources = files_to_check(root)
    for path in markdown:
        for number, text in markdown_lines(path):
            failures.extend((path, number, label, text.strip()) for label in problems_in_line(text))
    for path in specs:
        for number, text in citation_lines(path):
            failures.extend((path, number, label, text.strip()) for label in problems_in_line(text))
    for path in sources:
        for number, text in citation_lines(path, DOC_COMMENT, 1):
            failures.extend((path, number, label, text.strip()) for label in problems_in_line(text))
    return failures, len(markdown) + len(specs) + len(sources)


def self_test() -> list[str]:
    """Return the errors of the built-in cases; an empty list means the rules work."""
    bad = [
        "Method (see the plan row for this).",
        "The plan rows are listed below.",
        "read via task SOLAR-DISC-DIRECT-NORMAL-RS.",
        "via: SOLAR-DELTA-T-RS",
        "Row `SOLAR-POSITION` wrote this module.",
        "task `SOLAR-SINGLE-DIODE-PV-MODEL-RS`",
    ]
    good = [
        "The COBOL name RM-PAY-OK is a real name.",
        "The specification is in spec/time.yaml.",
        "The source was not read.",
        "SOLAR-DELTA is too short to be a task name.",
    ]
    errors = ["self-test: should fail: " + text for text in bad if not problems_in_line(text)]
    errors += ["self-test: should pass: " + text for text in good if problems_in_line(text)]
    return errors


def main(argv: list[str]) -> int:
    """Run the self-test, then the check of the repository unless --self-test is given."""
    errors = self_test()
    if errors:
        for error in errors:
            print("check_user_text: " + error, file=sys.stderr)
        return 1
    if "--self-test" in argv:
        print("check_user_text: self-test ok")
        return 0
    failures, count = check(ROOT)
    for path, number, label, text in failures:
        print(f"{path.relative_to(ROOT).as_posix()}:{number}: {label}: {text}")
    if failures:
        print(f"check_user_text: {len(failures)} problem(s)", file=sys.stderr)
        return 1
    print(f"check_user_text: ok, {count} files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
