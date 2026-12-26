start: read AGENTS.md, inspect python/tests/test_part1.py failure (rm_solar_airmass_kasten1966 needs >=2 True-group fixtures)
finding: python test_part1 needs wasm/examples/fixture_results.rs to emit R rows for airmass_kasten1966/disc_kn/disc (wasm names added 57-59); python FUNCTIONS has them. checking example
edit: added disc.tsv both! to fixture_results.rs; removed DISC exemption in replay.mjs. next: run example + pytest
edit2: python/tests/test_replay.py NAMES keep perez (index=wasm number), add REPLAYED, add 3 DISC FUNCTIONS
