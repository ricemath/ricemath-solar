# Worker notes: SOLAR-MUTANTS-3-FLOAT-GEOMETRY

Plan: kill the narrow() NaN-payload mutants (line 138) with bit-exact NaN tests in the float.rs test module.
Lines 145 and 154 (`|` to `^`) look equivalent: the operands have no common set bit.
Lines 345 and 347 (tracker_rotation) look equivalent: at the boundary the turn is 0 or the branch is not reachable.
Line 408 (tracker_surface azimuth `<` to `<=`) differs only for azimuth -0.0; check it and decide.
- the cargo-mutants run needed a permission prompt and was refused; I worked by hand from the list.
- added the NaN payload test; applied both line-138 mutants by hand, the test failed for each, then restored the code.
- line 408: the real code returns azimuth -0.0 for tracker_surface(-0.0, 0, 0) and the mutant returns +0.0, so I reported it as a real-code finding and did not lock -0.0 in a test.
- wrote docs/mutants/3-float-geometry.md; running tools/gate.sh next.
- tools/gate.sh needed a permission prompt and was refused. Ran cargo fmt --check, clippy -D warnings (fixed float_cmp by comparing bits) and cargo test --offline; all pass.
- last: done. The owner should run tools/gate.sh and the cargo-mutants command to confirm the result.
