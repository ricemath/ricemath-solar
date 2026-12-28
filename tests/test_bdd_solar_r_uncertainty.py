"""Scenarios of features/solar_r_uncertainty.feature.

pytest-bdd is not installed here, so each scenario is a plain test. The R package is installed
into a temporary library against target/release, then r/tests/testthat/test-uncertain.R runs.
The test names are the scenario names of the R file. Needs Rscript, testthat and the C library.
"""

import asyncio
import locale
import os
import shutil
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
SCENARIOS = [
    "Plain R compatibility",
    "R scalar propagation",
    "R correlation across calls",
    "R diagnostics",
]


@pytest.fixture(scope="module")
def r_report() -> str:
    """Install the package in a temporary folder and run the R scenarios once."""
    if not (LIB_DIR / "libricemath_solar_capi.so").exists():
        pytest.skip("the C library is not built")
    env = os.environ | {
        "RICEMATH_SOLAR_INCLUDE": str(ROOT / "capi/include"),
        "RICEMATH_SOLAR_LIB_DIR": str(LIB_DIR),
        "LD_LIBRARY_PATH": str(LIB_DIR),
    }
    with tempfile.TemporaryDirectory() as tmp, tempfile.TemporaryDirectory() as src:
        # build from a copy so the checkout gets no object files
        shutil.copytree(ROOT / "r", src, dirs_exist_ok=True)
        asyncio.run(
            run_command(
                args=[
                    shutil.which("R") or sys.exit("R is required"),
                    "CMD",
                    "INSTALL",
                    "--no-docs",
                    "-l",
                    tmp,
                    src,
                ],
                check=True,
                env=env,
                capture_output=True,
            )
        )
        code = (
            "library(testthat); library(ricemathsolar);"
            "res <- "
            "as.data.frame(test_file('r/tests/testthat/test-uncertain.R', "
            "reporter='silent'));"
            "cat(sprintf('%s|%d|%d', res$test, res$failed, res$error), sep='\\n')"
        )
        out = asyncio.run(
            run_command(
                args=[shutil.which("Rscript") or sys.exit("Rscript is required"), "-e", code],
                cwd=ROOT,
                env=env | {"R_LIBS": tmp},
                check=True,
                capture_output=True,
                text=True,
                timeout=300,
            )
        )
    return out.stdout


def result_of(report: str, scenario: str) -> tuple[int, int]:
    """Return failures and errors of one scenario (a testthat test block)."""
    lines = [ln.split("|") for ln in report.splitlines() if ln.startswith(scenario + "|")]
    assert lines, f"scenario {scenario!r} did not run"
    return sum(int(ln[1]) for ln in lines), sum(int(ln[2]) for ln in lines)


@pytest.mark.parametrize("scenario", SCENARIOS)
def test_r_scenario(scenario: str, r_report: str) -> None:
    """Given the scenario's inputs, when the R test runs, then nothing fails."""
    assert result_of(r_report, scenario) == (0, 0)


def test_imports_gains_no_dependency() -> None:
    """Given the R package description, when read, then Imports is absent."""
    assert "Imports" not in (ROOT / "r/DESCRIPTION").read_text()
