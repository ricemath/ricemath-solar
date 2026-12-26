Plan: resolve 21 merge conflicts keeping both sides, commit, merge base, then add 6 single-diode sections to 6 language pages + strict check in tools/check_pages.py.
Resolved 21 conflicts by taking parent side (superset, includes base 7c2dac43 and single-diode+DISC numbering); committing merge.
Merge committed (9b2ba1cc). Next: drop 6 single-diode names from RUST_ONLY in check_pages.py, add sections to 6 pages.
ada.md dup sections removed; check_pages.py strict (single-diode names out of RUST_ONLY, Go pending). Six pages already had sections from base.
