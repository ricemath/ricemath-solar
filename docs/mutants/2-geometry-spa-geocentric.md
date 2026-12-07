Mutants not caught before this row: 3; killed by this row: 1; listed as equivalent: 2.

Locations below refer to production source lines, which this row does not change.
The regression test is in `tests/mutants_2_geometry_spa_geocentric.rs`.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| `src/spa_geocentric.rs:191` (`spa_geocentric`) | `longitude + 180.0` to `longitude - 180.0` | `apparent_longitude_adds_180_then_wraps` compares the bits of `apparent_longitude` with the sum of the wrapped `L + 180`, the nutation and the aberration; for `L` in `[180, 360)` the mutant gives the exact `L - 180`, and the real code gives the rounded `L + 180` minus 360, so the bits differ on about half of the dates. |

## Equivalent

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/geometry.rs:302` (`tracker_rotation`) | `ratio < T::ONE` to `ratio <= T::ONE` | At `ratio == 1` the extra branch adds or subtracts `acos(1) = 0`, which leaves `theta` with the same bits (also for `-0.0`, because `-0.0 - 0.0 == -0.0`). |
| `src/geometry.rs:304` (`tracker_rotation`) | `theta < T::ZERO` to `theta <= T::ZERO` | The branch only runs when `ratio = |cos(theta)| / gcr < 1`, but `theta == 0` gives `ratio = 1 / gcr >= 1` because `gcr` is checked to be in `(0, 1]`, so the changed comparison is never reached with `theta == 0`. |

Note: the killed mutant is not a defect of the real code. The mutant is 1 ulp more accurate for
`L` in `[180, 256)`, and both results are well inside the tolerance of the fixtures.
