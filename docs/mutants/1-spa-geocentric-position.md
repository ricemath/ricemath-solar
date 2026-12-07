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

Killed (settled by SOLAR-SVERIF-FIX-R2-6, 2026-12-07): `spa_geocentric.rs:191:33`, `+` to `-`
in the heliocentric-to-geocentric longitude rotation. Adding or subtracting 180 degrees gives
the same antipodal direction, but the wrap gives other floating-point bits, so the mutant is
not equivalent. The independent reference is the documented SPA rule `limit(L + 180)`, which is
also the rule of the oracle generator (`tools/oracle/formulas.py`,
`theta = m.limit360(lon + m.c(180))`). No crate output is frozen as a reference value: the
test recomputes the rule from the other `Geocentric` fields of each call.
`tests/sverif.rs::geocentric_rotation_mutant_is_killed` requires the bits of the reference rule
on 27000 dates, and finds 127 dates where the mutant rule `limit(L - 180)` gives other bits
in `apparent_longitude`; on those dates the mutant fails the test. The earlier
`tests/mutants_2_geometry_spa_geocentric.rs::apparent_longitude_adds_180_then_wraps`
check (see `2-geometry-spa-geocentric.md`) uses the same rule.

Reproducible commands:

- `cargo test --offline --test sverif geocentric_rotation_mutant_is_killed` (passes on the real code).
- `cargo mutants --file src/spa_geocentric.rs --re 'spa_geocentric.rs:191:33' -- --test sverif --test mutants_2_geometry_spa_geocentric`
  (expected: 1 mutant, caught). This mutation run was not done in this row: the session
  could not start `cargo-mutants` without an owner permission prompt. The classification
  rests on the test above and the bit argument, not on a recorded mutation run.

Validation: the exhaustive 866-mutation run was interrupted after scratch builds
filled `/tmp`; a focused run uses scratch storage under `target/` instead. The exact-site run tested all 21 requested mutations: 18 caught, three missed,
zero timeouts and zero unviable mutations. The three misses are the two equivalent
tracker comparisons and the geocentric rotation, which is now killed (see above).

Bound of the exhaustive sweep (SOLAR-SVERIF-FIX-R2-6): the 866-mutation sweep is not
complete and is not a gate step. It stays outside the normal gate. All mutants that earlier
runs reported as missed or timed out are now classified: two equivalent (`geometry.rs`
tracker comparisons), one killed (`spa_geocentric.rs:191:33`) and one detected as a hang
(`capi` `copy_text`, see `capi-1-from.md`). The rest of the sweep is unknown. To finish it outside
the gate, run `cargo mutants --output target/mutants-sweep -j 2` on a
machine with free scratch storage under `target/`.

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

This row was partial. SOLAR-SVERIF-FIX-R2-6 settled the geocentric rotation (killed, above).
The exhaustive mutation sweep is bounded as above but is not complete.
