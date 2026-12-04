# SOLAR-OWNER-FIX-CI-RUNS-THE-GATE-SCRIPT

Gate review still fails: exit 1 because `x86_64-pc-windows-gnu` is absent from `rustup target list --installed`, and exit 2 because the XLL wine harness prints `LoadLibraryW: 126`. corecrt.h is already gone from `excel-xll/src/xll.c` and `excel-xll/tests/harness.c`.

Plan: install the Windows GNU Rust target if this box is missing it, then rebuild the XLL, see which DLL wine cannot load, and fix only the link or DLL copy in `tools/gate.sh` so `tools/gate.sh` ends `GATE GREEN`.
