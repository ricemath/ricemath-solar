"""Write tests/data/plain_api.txt: python3 -I tools/oracle/gen_plain_api.py.

The pinned data is made by the Rust command that this script runs; the test
tests/plain_api_unchanged.rs only reads the data. Run gen_data_manifest.py afterwards.
"""

import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
CMD = ["cargo", "test", "--test", "plain_api_write", "--", "--ignored"]

if __name__ == "__main__":
    sys.exit(subprocess.call(CMD, cwd=ROOT))  # noqa: S603
