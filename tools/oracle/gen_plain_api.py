"""Write tests/data/plain_api.txt: python3 -I tools/oracle/gen_plain_api.py.

The pinned data is made by the Rust test tests/plain_api_write.rs; run this command
instead of the script to write it, then run gen_data_manifest.py:

    cargo test --test plain_api_write -- --ignored

tests/plain_api_unchanged.rs only reads the data.
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]

if __name__ == "__main__":
    sys.stdout.write(f"run in {ROOT}: cargo test --test plain_api_write -- --ignored\n")
