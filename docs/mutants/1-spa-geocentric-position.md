Previously not caught: 21; killed by this row: 18; equivalent: 2; unresolved: 1.

Locations below refer to production source lines, which this row does not change.
The integration regressions are in `tests/mutants_1_spa_geocentric_position.rs`;
the private equation-of-time regression is in `src/spa_geocentric.rs`.

| Location | Mutation | Classification and checkable reason |
|---|---|---|
| `geometry.rs:302:27`, `tracker_rotation` | `<` to `<=` | Equivalent: at `ratio == 1`, `acos(1)` is positive zero and adding or subtracting it leaves the finite rotation unchanged, including its zero sign. |
| `geometry.rs:304:26`, `tracker_rotation` | `<` to `<=` | Equivalent: a zero rotation has `cos(0) / gcr >= 1` because valid `gcr <= 1`, so this branch cannot execute at the only changed comparison input. |

The tangent backtracking regression exercises the first equality case as well.

| Location | Mutation(s) | Regression |
|---|---|---|
| `cell_temperature.rs:293:33` | `-` to `+`, `-` to `/` | `noct_requires_a_temperature_above_twenty` checks the exact NOCT threshold and lower inputs in both precisions. |
| `geometry.rs:361:16` | `<` to `<=` | `tracker_north_azimuth_is_zero` preserves zero azimuth instead of returning 360. |
| `geometry.rs:396:43` | `-` to `+` | `profile_angle_is_invariant_under_common_azimuth_rotation` rotates aligned sun and rows together. |
| `iam.rs:302:21` | `<` to `<=` | `table_accepts_two_knots_and_preserves_interior_knot_bits` accepts the minimum valid table length. |
| `iam.rs:350:20` | `<` to `<=` | The same test preserves a tiny interior knot that interpolation from the preceding knot rounds away. |
| `position.rs:209:33` | `-` to `+` | `hour_angle_preserves_a_small_noon_offset` preserves a correction that adding a full revolution would round away. |
| `position.rs:209:44` | `+` to `-` | The same test checks an east longitude of one degree at noon. |
| `position.rs:242:44` | `+` to `-` | `polar_azimuth_retains_the_hour_angle_offset` checks the exact polar-coordinate identity. |
| `position.rs:243:14` | `-` to `+` | `north_facing_sun_wraps_to_zero` checks the azimuth wrap at 360 degrees. |
| `position.rs:243:25` | `*` to `+` | The same north-facing test checks zero after wrapping. |
| `spa_geocentric.rs:139:16` | `>` to `>=` | `equation_of_time_wraps_only_outside_closed_limits` retains exactly +20 minutes. |
| `spa_geocentric.rs:141:23` | `<` to `<=`, `<` to `==` | The same private test retains exactly -20 minutes and wraps -24 minutes. |
| `spa_geocentric.rs:142:17` | `+` to `*`, `+` to `-` | The same private test checks that -24 minutes wraps to 1416 minutes. |
| `spa_topocentric.rs:153:20` | `<` to `<=` | `refraction_is_applied_at_the_exact_cutoff` first proves exact equality with the cutoff and then requires refraction. |
| `spa_topocentric.rs:167:13` | `+` to `-` | `topocentric_quadrature_azimuth_retains_declination` checks an equatorial quadrature identity with vanishing parallax. |

Unresolved: `spa_geocentric.rs:191:33`, `+` to `-` in the heliocentric-to-geocentric
longitude rotation. Adding or subtracting 180 degrees represents the same antipodal
direction, but normalization can produce different floating-point bits; this is not
classified as bitwise equivalent. The existing independent fixtures allow much more
than an ulp here, and no new independent reference fixture was added in this test-only row.

Validation: the exhaustive 866-mutation run was interrupted after scratch builds
filled `/tmp`; a focused run uses scratch storage under `target/` instead. The exact-site run tested all 21 requested mutations: 18 caught, three missed,
zero timeouts and zero unviable mutations. The three misses are the two equivalent
tracker comparisons and the unresolved geocentric rotation documented above.
The exhaustive 866-mutation sweep remains incomplete.

An existing boundary issue was also observed in `geometry.rs:362`:
`tracker_surface(0.0_f64, 30.0, 180.0)` returns an azimuth of 360 degrees,
outside its documented `[0, 360)` range, because the small trigonometric residual
is normalized by adding 360 and rounds to that endpoint; production code is unchanged.

The final gate exited 0 and ended with `GATE GREEN`. It ran with
`XDG_CACHE_HOME="$PWD/target/tool-cache"` and
`GOLANGCI_LINT_CACHE="$PWD/target/tool-cache/golangci-lint"` because the default
staticcheck cache is read-only. All ten new integration tests and the new private
unit test pass in both std and no_std runs, with their combined test execution
reported as 0.00 seconds. No production statement, dependency, or fixture changed.

This row is partial: the geocentric rotation still needs an independent regression
that distinguishes its rounding without copying the implementation or freezing
an unsupported reference value, and the exhaustive mutation sweep must finish.
