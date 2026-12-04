Mutants not caught before this row: 4; killed by this row: 4; listed as equivalent: 0.

## Killed

Each mutant replaced a `From<(T, T)>` impl with `Default::default()`. The tests in `capi/tests/mutants_1_from.rs` call the exported function with inputs whose core result is nonzero and compare both fields with the core crate result.

| Location | Mutation | Killing test |
| --- | --- | --- |
| `RmSolarSurfaceOrientation::from` | body replaced with `Default::default()` | `tracker_surface_f64_returns_core_pair` |
| `RmSolarSurfaceOrientationF32::from` | body replaced with `Default::default()` | `tracker_surface_f32_returns_core_pair` |
| `RmSolarAnalyticPosition::from` | body replaced with `Default::default()` | `analytic_position_f64_returns_core_pair` |
| `RmSolarAnalyticPositionF32::from` | body replaced with `Default::default()` | `analytic_position_f32_returns_core_pair` |

## Equivalent

None.

## Timeout

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `copy_text` | delete `!` in `while !text.is_char_boundary(n)` | No limit stops it. With `!` removed the loop runs while `n` is a boundary. For ASCII text `n` falls to 0 through `saturating_sub`, and index 0 is always a boundary, so the loop never ends. A test that copies any text into a buffer sees this as a hang, so the mutant is detected by the existing tests. The real code is bounded: the loop stops at the first boundary at or below `n`, and index 0 is one. |
