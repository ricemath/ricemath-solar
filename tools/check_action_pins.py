"""Gate check of the action pins of the workflow files (standard library only, no network).

Run as python3 -I tools/check_action_pins.py [--self-test] [folder]. It fails when a workflow
pins pypa/gh-action-pypi-publish to a commit that does not exist upstream, or when a
`uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters. The message
names the file and the line.
"""

import pathlib
import re
import sys
import tempfile

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s*)?uses\s*:\s*(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")
GOOD_PYPI = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
GOOD_CHECKOUT = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"


def check_text(name: str, text: str) -> list[str]:
    """Return one message per bad `uses:` line of a workflow text."""
    problems = []
    for number, line in enumerate(text.splitlines(), 1):
        match = USES.match(line)
        if not match:
            continue
        action = match.group(1)
        if BAD_PYPI_PIN in action:
            problems.append(f"{name}:{number}: pins a commit that does not exist: {action}")
        elif "@" in action and not FULL_SHA.fullmatch(action.rsplit("@", 1)[1]):
            problems.append(f"{name}:{number}: action ref is not a 40-character lowercase sha: {action}")
    return problems


def check_folder(folder: pathlib.Path) -> list[str]:
    """Return the messages of every workflow file of a folder."""
    problems: list[str] = []
    for path in sorted(folder.glob("*.yml")):
        problems += check_text(str(path), path.read_text(encoding="utf-8"))
    return problems


def self_test() -> None:
    """Check three cases in a temporary folder: the bad pin, a short sha and a correct file."""
    good = f"    steps:\n      - uses: {GOOD_CHECKOUT} # v7.0.1\n"
    cases = [
        ("bad-pin.yml", good + f"      - uses: {BAD_PYPI_PIN} # v1.14.3\n", 1),
        ("short-sha.yml", good + "      - uses: actions/checkout@3d3c42e # v7.0.1\n", 1),
        ("correct.yml", good + f"      - uses: {GOOD_PYPI} # v1.14.3\n", 0),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        for name, text, expected in cases:
            path = pathlib.Path(tmp) / name
            path.write_text(text, encoding="utf-8")
            found = check_text(str(path), path.read_text(encoding="utf-8"))
            if len(found) != expected:
                sys.exit(f"check_action_pins self-test: {name} gave {len(found)} problems, expected {expected}")
            if expected and f"{path}:4:" not in found[0]:
                sys.exit(f"check_action_pins self-test: {name} does not name the file and line")
    print("check_action_pins self-test: 3 cases passed")


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow folder (default .github/workflows)."""
    if argv[1:2] == ["--self-test"]:
        self_test()
        return 0
    folder = pathlib.Path(argv[1] if len(argv) > 1 else ".github/workflows")
    problems = check_folder(folder) if folder.is_dir() else []
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    print(f"check_action_pins: all action pins in {folder} are valid")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
