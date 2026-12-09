#!/usr/bin/env python3
"""Check the action pins of the workflow files (standard library only, no network).

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not exist
upstream, or when a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex
characters. Usage: check_action_pins.py [--self-test] [folder]
"""

import re
import sys
import tempfile
from pathlib import Path

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s*)?uses\s*:\s*(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")


def check_text(name, text):
    """Return a list of messages, one per bad line, naming the file and line."""
    problems = []
    for number, line in enumerate(text.splitlines(), 1):
        match = USES.match(line)
        if not match:
            continue
        action = match.group(1)
        if BAD_PYPI_PIN in action:
            problems.append(f"{name}:{number}: pins the commit that does not exist: {action}")
            continue
        if "@" in action:
            ref = action.rsplit("@", 1)[1]
            if not FULL_SHA.fullmatch(ref):
                problems.append(f"{name}:{number}: action ref is not a 40-character lowercase sha: {action}")
    return problems


def check_folder(folder):
    problems = []
    for path in sorted(Path(folder).glob("*.yml")):
        problems += check_text(str(path), path.read_text(encoding="utf-8"))
    return problems


def self_test():
    good = "    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
    bad_pin = f"      - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    short = "      - uses: actions/checkout@3d3c42e # v7.0.1\n"
    cases = [
        ("bad-pin.yml", good + bad_pin, 1),
        ("short-sha.yml", good + short, 1),
        ("correct.yml", good + "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n", 0),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        for name, text, expected in cases:
            path = Path(tmp) / name
            path.write_text(text, encoding="utf-8")
            found = check_text(str(path), path.read_text(encoding="utf-8"))
            if len(found) != expected:
                sys.exit(f"check_action_pins self-test: {name} gave {len(found)} problems, expected {expected}")
            if expected and f"{path}:" not in found[0]:
                sys.exit(f"check_action_pins self-test: {name} does not name the file and line")
    print("check_action_pins self-test: 3 cases passed")


def main(argv):
    if argv[1:2] == ["--self-test"]:
        self_test()
        return 0
    folder = argv[1] if len(argv) > 1 else ".github/workflows"
    problems = check_folder(folder) if Path(folder).is_dir() else []
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    print(f"check_action_pins: all action pins in {folder} are valid")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
