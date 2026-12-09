"""Check the npm publish workflow (standard library only, no network).

Rules for a workflow file (default .github/workflows/npm.yml):
  1. Every tag pattern is npm-v*.
  2. The tag is checked against the version of wasm/js/package.json.
  3. A line that runs npm publish without --dry-run sits in a job that
     has environment: npm and runs only on a tag npm-v*.
  4. Every uses: line is pinned by a 40-character lowercase commit sha.

Usage:
  python3 -I tools/check_npm_workflow.py [FILE]   check FILE (default .github/workflows/npm.yml)
  python3 -I tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys
import tempfile

DEFAULT = ".github/workflows/npm.yml"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
TAGS = re.compile(r"^\s*tags:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")
VERSION_READ = re.compile(r"package\.json.*\.version")
TAG_CHECK = re.compile(r'GITHUB_REF_NAME\}" != "npm-v\$\{pkg\}"')
TAG_GUARD = "github.ref_type == 'tag'"
PREFIX_GUARD = "startsWith(github.ref_name, 'npm-v')"


def jobs_of(lines: list[str]) -> dict[str, tuple[int, list[str]]]:
    """Map each job name to (first line number, its lines), split by the 2-space job headers."""
    found: dict[str, tuple[int, list[str]]] = {}
    current = None
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if line.rstrip() == "jobs:":
            in_jobs = True
            continue
        if not in_jobs:
            continue
        match = JOB.match(line)
        if match:
            current = match.group(1)
            found[current] = (number, [])
        if current is not None:
            found[current][1].append(line)
    return found


def check_tags(name: str, lines: list[str]) -> list[str]:
    """Return the errors of the tag patterns: each must be npm-v*."""
    tag_lines = [n for n, line in enumerate(lines, 1) if TAGS.match(line)]
    if not tag_lines:
        return [f"{name}:1: tag pattern is missing (expected npm-v*)"]
    return [
        f"{name}:{number}: tag pattern is not npm-v*"
        for number in tag_lines
        if "npm-v*" not in lines[number - 1]
    ]


def check_version(name: str, lines: list[str]) -> list[str]:
    """Return the error when the tag is not checked against the package version."""
    if any(VERSION_READ.search(line) for line in lines) and any(
            TAG_CHECK.search(line) for line in lines):
        return []
    message = ("tag/version check is missing "
               "(tag must equal npm-v plus the version in wasm/js/package.json)")
    return [f"{name}:1: {message}"]


def check_publish(name: str, lines: list[str]) -> list[str]:
    """Return the errors of each npm publish line that is not a dry run."""
    errors: list[str] = []
    for job, (start, body) in jobs_of(lines).items():
        job_text = "\n".join(body)
        for offset, line in enumerate(body):
            if not PUBLISH.search(line) or "--dry-run" in line:
                continue
            number = start + offset
            if "environment: npm" not in job_text:
                errors.append(f"{name}:{number}: publish in job '{job}' has no environment: npm")
            if TAG_GUARD not in job_text or PREFIX_GUARD not in job_text:
                detail = f"job '{job}' is not limited to a tag npm-v*"
                reason = f"npm publish without --dry-run can run on workflow_dispatch ({detail})"
                errors.append(f"{name}:{number}: {reason}")
    return errors


def check_pins(name: str, lines: list[str]) -> list[str]:
    """Return the errors of each uses: line that is not pinned by a full commit sha."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        match = USES.match(line)
        if match and not FULL_SHA.match(match.group(1).split("@")[-1]):
            errors.append(f"{name}:{number}: action is not pinned by a 40-character commit sha")
    return errors


def check_text(name: str, text: str) -> list[str]:
    """Return the error strings for the text of one workflow file."""
    lines = text.splitlines()
    return (check_tags(name, lines) + check_version(name, lines)
            + check_publish(name, lines) + check_pins(name, lines))


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        run: |
          pkg=$(node -p "require('./wasm/js/package.json').version")
          if [ "${GITHUB_REF_NAME}" != "npm-v${pkg}" ]; then exit 1; fi
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

CASES = {
    "good file passes": (GOOD, None),
    "publish on dispatch without dry-run": (
        GOOD.replace("npm publish --provenance --access public", "npm publish --access public")
        .replace("    environment: npm\n", "")
        .replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
        "workflow_dispatch"),
    "publish without environment npm": (
        GOOD.replace("    environment: npm\n", ""), "has no environment: npm"),
    "tag pattern not npm-v*": (
        GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern is not npm-v*"),
    "tag/version check missing": (
        GOOD.replace('if [ "${GITHUB_REF_NAME}" != "npm-v${pkg}" ]; then exit 1; fi', "true"),
        "tag/version check is missing"),
    "action not pinned by sha": (
        GOOD.replace("11bd71901bbe5b1630ceea73d27597364c9af683", "v4"),
        "not pinned by a 40-character commit sha"),
}


def self_test() -> None:
    """Each failure is caught with its rule; the good file passes."""
    with tempfile.TemporaryDirectory() as tmp:
        for label, (text, expected) in CASES.items():
            path = pathlib.Path(tmp) / "npm.yml"
            path.write_text(text, encoding="utf-8")
            errors = check_text(str(path), text)
            if expected is None:
                ok = not errors
            else:
                ok = any(expected in error and re.search(r":\d+:", error) for error in errors)
            if not ok:
                message = f"self-test FAILED ({label}): {errors}"
                raise AssertionError(message)
    print("self-test OK")


def main(argv: list[str]) -> int:
    """Run the self-test, or check the file named in argv; return the exit status."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    path = argv[1] if len(argv) > 1 else DEFAULT
    text = pathlib.Path(path).read_text(encoding="utf-8")
    errors = check_text(path, text)
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
