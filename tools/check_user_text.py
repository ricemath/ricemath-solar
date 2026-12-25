#!/usr/bin/env python3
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

RULES = [
    (PLAN_ROW, "plan row"),
    (TASK_NAME, "task name"),
    (ROW_OR_TASK, "Row/task before a task name"),
]


def problems_in_line(text):
    found = []
    for pattern, label in RULES:
        if pattern.search(text):
            found.append(label)
    return found


def markdown_lines(path):
    """Yield (line number, text) outside fenced code blocks."""
    fenced = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, line


def citation_lines(path):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        match = CITATION.match(line)
        if match:
            yield number, match.group(2)


def comment_lines(path):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        match = DOC_COMMENT.match(line)
        if match:
            yield number, match.group(1)


def files_to_check(root):
    names = set()
    for pattern in ["README.md", "CHANGELOG.md", "*/README.md", "docs/*.md"]:
        names.update(p for p in root.glob(pattern) if p.is_file())
    for folder in ["docs/pages", "docs/guide", "docs/validation"]:
        names.update(p for p in (root / folder).rglob("*.md") if p.is_file())
    markdown = sorted(names)
    markdown = [p for p in markdown if not any(
        p.relative_to(root).as_posix().startswith(skip) for skip in WORK_NOTES)]
    specs = sorted((root / "spec").glob("*.yaml"))
    sources = sorted((root / "src").rglob("*.rs"))
    return markdown, specs, sources


def check(root):
    failures = []
    markdown, specs, sources = files_to_check(root)
    for path in markdown:
        for number, text in markdown_lines(path):
            for label in problems_in_line(text):
                failures.append((path, number, label, text.strip()))
    for path in specs:
        for number, text in citation_lines(path):
            for label in problems_in_line(text):
                failures.append((path, number, label, text.strip()))
    for path in sources:
        for number, text in comment_lines(path):
            for label in problems_in_line(text):
                failures.append((path, number, label, text.strip()))
    return failures, len(markdown) + len(specs) + len(sources)


def self_test():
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
    errors = []
    for text in bad:
        if not problems_in_line(text):
            errors.append("self-test: should fail: " + text)
    for text in good:
        if problems_in_line(text):
            errors.append("self-test: should pass: " + text)
    return errors


def main(argv):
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
