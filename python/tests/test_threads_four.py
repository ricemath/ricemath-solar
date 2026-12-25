"""Four threads over the replay rows, and the GIL state of free-threaded Python."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

from test_replay import read_records
from test_threads import outcome


def test_four_threads_equal_one_thread_bits() -> None:
    """Given four threads, when all rows run, then each result equals the one-thread bits."""
    start = monotonic()
    records, end = read_records()
    assert len(records) == end
    serial = [outcome(record) for record in records]
    with ThreadPoolExecutor(max_workers=4) as executor:
        for index, actual in enumerate(executor.map(outcome, records)):
            assert actual == serial[index], records[index]
    assert monotonic() - start < 30


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when pyrmathsolar is imported, then it stays off."""
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys\n"
            "check = getattr(sys, '_is_gil_enabled', None)\n"
            "before = check() if check else True\n"
            "import pyrmathsolar\n"
            "after = check() if check else True\n"
            "assert before or not after, 'the import turned the GIL on'\n",
        ],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    assert done.returncode == 0, done.stderr
