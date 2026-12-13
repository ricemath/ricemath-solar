Mutants not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs line 145 (narrow), `(1_u64 << 52) \| fraction` | `\|` to `^` | `fraction` is masked to 52 bits, so bit 52 is never set in it and OR equals XOR. |
| src/float.rs line 154 (narrow), `sign \| magnitude` | `\|` to `^` | `sign` only holds bit 31 and `magnitude` never exceeds 0x7f80_0000, so the two share no bit and OR equals XOR. |
| src/geometry.rs line 345 (tracker_rotation), `ratio < T::ONE` | `<` to `<=` | At `ratio == 1` the turn is `acos(1) = 0`, so theta is unchanged either way. |
| src/geometry.rs line 347 (tracker_rotation), `theta < T::ZERO` | `<` to `<=` | `theta == 0` has `ratio = 1/gcr >= 1` because gcr is in (0, 1], so the backtrack branch is never reached with a zero theta. |
