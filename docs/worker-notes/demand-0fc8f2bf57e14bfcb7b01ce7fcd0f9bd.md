Implement native fixture records, Node declaration checks and wasm bit replay.
Keep changes within the named task paths plus this required progress note.
Verify negative controls, focused scripts, then the declared project gate.
Confirmed Node and wasm target are installed; CodeGraph has no indexed symbols, so inspected the named files directly.
Added the Node checks first; the initial check fails because the gate has not built/copied solar.wasm yet. Native record implementation now includes all 19 fixture files.
Native example completed successfully; release wasm build passed. Running Node checks and clippy before the full gate.
Focused checks passed: 11,101 equal-bit records (0.31 s); types check has 3 exports and 55 members (0.14 s). Split native error validation to satisfy the 80-line lint limit.
