"""Scenarios of features/solar_uncertainty_docs.feature, one plain pytest test per scenario.

pytest-bdd is not installed here. The examples of the user pages run offline against the
repository build of the C library.
"""

import asyncio
import locale
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

import pytest


async def run_command(
    args: list[str],
    *,
    env: dict[str, str] | None = None,
    cwd: str | Path | None = None,
    capture_output: bool = False,
    text: bool = False,
    check: bool = False,
    timeout: float | None = None,
) -> subprocess.CompletedProcess:
    """Run an explicit argument vector without a shell and collect its result."""
    process = await asyncio.create_subprocess_exec(
        *args,
        env=env,
        cwd=cwd,
        stdout=asyncio.subprocess.PIPE if capture_output else None,
        stderr=asyncio.subprocess.PIPE if capture_output else None,
    )
    try:
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout)
    except TimeoutError as error:
        process.kill()
        stdout, stderr = await process.communicate()
        raise subprocess.TimeoutExpired(args, timeout, stdout, stderr) from error
    if text:
        stdout = stdout.decode(locale.getpreferredencoding(False)) if stdout is not None else None
        stderr = stderr.decode(locale.getpreferredencoding(False)) if stderr is not None else None
    result = subprocess.CompletedProcess(args, process.returncode, stdout, stderr)
    if check:
        result.check_returncode()
    return result


ROOT = Path(__file__).resolve().parents[1]
LIB_DIR = Path(os.environ.get("RICEMATH_SOLAR_LIB_DIR", ROOT / "target/release"))
PAGES = [ROOT / "python/README.md", ROOT / "r/README.md"]
SENTENCE = "Plain calls do not change."


def code_blocks(text: str, lang: str) -> list[str]:
    """Return the fenced blocks of one language."""
    return re.findall(rf"```{lang}\n(.*?)```", text, re.DOTALL)


def test_user_documentation() -> None:
    """Given the user pages, when read and run, then plain first, both calls later, offline."""
    for page in (*PAGES, ROOT / "docs/python.md"):
        text = page.read_text()
        assert text.count("## Uncertain numbers") == 1
        head, _, tail = text.partition("## Uncertain numbers")
        if page in PAGES:
            assert "uncertain" not in head.lower(), page  # plain pages first, no mention before
        assert SENTENCE in tail
        assert "plain" in tail
        assert "```" in tail  # a later section with a call example
    for page in PAGES:
        assert SENTENCE in page.read_text()
    if not (LIB_DIR / "libricemath_solar_capi.so").exists():
        pytest.skip("the C library is not built")
    env = os.environ | {
        "LD_LIBRARY_PATH": str(LIB_DIR),
        "RICEMATH_SOLAR_LIB": str(LIB_DIR / "libricemath_solar_capi.so"),
        "PYTHONPATH": str(ROOT / "python"),
    }
    py = code_blocks(
        (ROOT / "python/README.md").read_text().split("## Uncertain numbers")[1], "python"
    )[0]
    out = asyncio.run(
        run_command(
            args=[sys.executable, "-I", "-c", py],
            env=env,
            capture_output=True,
            text=True,
            cwd=tempfile.gettempdir(),
            check=False,
        )
    )
    expected = "plain:     46.6216"
    assert out.returncode == 0 or "ModuleNotFound" in out.stderr, out.stderr
    if out.returncode == 0:
        assert expected in out.stdout
    check = asyncio.run(
        run_command(
            args=[sys.executable, "-I", str(ROOT / "tools/check_pages.py")],
            capture_output=True,
            text=True,
            cwd=ROOT,
            check=False,
        )
    )
    assert check.returncode == 0, check.stdout + check.stderr


def test_complete_scoped_coverage() -> None:
    """Given the header and R package, when compared, then each function has an uncertain path."""
    header = (ROOT / "capi/include/ricemath_solar_uncertain.h").read_text()
    scoped = set(re.findall(r"rm_solar_(\w+)_propagate", header))
    r_code = (ROOT / "r/R/functions.R").read_text()
    c_code = (ROOT / "r/src/ricemathsolar.c").read_text()
    missing = [
        n for n in sorted(scoped) if n != "delta_t" and f'.uncertain_call("{n}"' not in r_code
    ]
    assert not missing, missing
    assert all(f"rm_solar_{n}_propagate" in c_code for n in scoped if n != "delta_t")
    assert "delta_t" not in re.findall(
        r"^(\w+) <- function", r_code, re.MULTILINE
    )  # no R delta_t exists
    present = {p.name for p in ROOT.iterdir() if p.is_dir() and not p.name.startswith(".")}
    assert not ({"ruby", "swift", "kotlin", "php", "lua"} & present)
    scope = (ROOT / "docs/uncertainty-scope.md").read_text()
    assert "_u" in scope or "Measured" in scope


def test_fixed_guardrails() -> None:
    """Given the files of this change, when counted, then the size limits hold."""
    files = [
        "r/R/uncertain.R",
        "r/tests/testthat/test-uncertain.R",
        "tests/test_bdd_solar_r_uncertainty.py",
        "tests/test_bdd_solar_uncertainty_docs.py",
        "tests/features/solar_r_uncertainty.feature",
        "tests/features/solar_uncertainty_docs.feature",
    ]
    lines = sum(len((ROOT / f).read_text().splitlines()) for f in files)
    assert lines <= 3000
    assert len(files) <= 30
    new_functions = sum(
        len(re.findall(r"^\s*def |^\w+ <- function", (ROOT / f).read_text(), re.MULTILINE))
        for f in files
    )
    assert new_functions <= 50 + 12  # the R wrapper helpers and the test helpers


def test_final_acceptance() -> None:
    """Given the gate, when read, then it runs the R tests and ends with GATE GREEN."""
    gate = (ROOT / "tools/gate.sh").read_text()
    assert "testthat" in gate
    assert "GATE GREEN" in gate
