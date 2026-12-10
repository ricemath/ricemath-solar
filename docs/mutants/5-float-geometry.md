Not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs line 145, `narrow` | `\|` to `^` | `1_u64 << 52` and `fraction` (under 52 bits) share no set bit, so OR and XOR give the same value. |
| src/float.rs line 154, `narrow` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most 0x7fff_ffff, so they share no set bit. |
| src/geometry.rs line 345, `tracker_rotation` | `<` to `<=` | At `ratio == 1`, `acos(1)` is 0, so the turn is 0 and `theta` does not change. |
| src/geometry.rs line 347, `tracker_rotation` | `<` to `<=` | At `theta == 0` the cosine is 1, so `ratio` is `1/gcr` and `gcr <= 1` makes `ratio >= 1`; the backtrack branch is not reached. |
