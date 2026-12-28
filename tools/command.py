"""Run repository commands with captured text output and optional deadlines."""

import asyncio
import locale
import subprocess
import sys
from pathlib import Path


async def run_command(
    args: list[str],
    *,
    env: dict[str, str] | None = None,
    cwd: str | Path | None = None,
    check: bool = False,
    deadline: float | None = None,
) -> subprocess.CompletedProcess[str]:
    """Run an explicit argument vector without a shell and collect its result."""
    process = await asyncio.create_subprocess_exec(
        *args,
        env=env,
        cwd=cwd,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    try:
        stdout, stderr = await asyncio.wait_for(process.communicate(), deadline)
    except TimeoutError as error:
        assert deadline is not None
        process.kill()
        stdout, stderr = await process.communicate()
        raise subprocess.TimeoutExpired(args, deadline, stdout, stderr) from error
    encoding = "utf-8" if sys.flags.utf8_mode else locale.getencoding()
    stdout = stdout.decode(encoding).replace("\r\n", "\n").replace("\r", "\n")
    stderr = stderr.decode(encoding).replace("\r\n", "\n").replace("\r", "\n")
    returncode = await process.wait()
    result = subprocess.CompletedProcess(args, returncode, stdout, stderr)
    if check:
        result.check_returncode()
    return result

