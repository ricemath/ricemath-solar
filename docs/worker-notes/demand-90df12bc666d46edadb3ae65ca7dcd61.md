# Worker notes: SOLAR-MUTANTS-3-FLOAT-GEOMETRY

Plan: kill the narrow() NaN-payload mutants (line 138) with bit-exact NaN tests in the float.rs test module.
Lines 145 and 154 (`|` to `^`) look equivalent: the operands have no common set bit.
Lines 345 and 347 (tracker_rotation) look equivalent: at the boundary the turn is 0 or the branch is not reachable.
Line 408 (tracker_surface azimuth `<` to `<=`) differs only for azimuth -0.0; check it and decide.
- started cargo-mutants baseline run in the background.
