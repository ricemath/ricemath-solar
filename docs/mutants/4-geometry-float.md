Mutants not caught before this row: 5; killed by this row: 1; listed as equivalent: 4.

Locations refer to source lines, which this row does not change.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| `src/geometry.rs:408` (`tracker_surface`) | `azimuth < T::ZERO` to `azimuth <= T::ZERO` | The two tests of `tests/mutants_4_geometry_float.rs` call `tracker_surface(-0.0, 0.0, 0.0)`: the real code returns the azimuth `-0.0`, and the mutant adds 360 and then maps 360 to `+0.0`. |

The two zeros are equal in value and both are in `[0, 360)` by comparison. The tests fix the sign
bit, so a later change that returns `+0.0` here must update them.

## Equivalent

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/float.rs:145` (`narrow`) | `(1_u64 << 52) \| fraction` to `(1_u64 << 52) ^ fraction` | `fraction` is masked with `0x000f_ffff_ffff_ffff`, so it shares no set bit with `1 << 52`, and OR then equals XOR. |
| `src/float.rs:154` (`narrow`) | `sign \| magnitude` to `sign ^ magnitude` | `sign` can only set bit 31 and every `magnitude` branch is at most `0x7fff_ffff`, so OR equals XOR. |
| `src/geometry.rs:345` (`tracker_rotation`) | `ratio < T::ONE` to `ratio <= T::ONE` | At `ratio == 1` the extra branch adds or subtracts `acos(1) = 0`, which leaves the bits of `theta` unchanged, also for `-0.0`. |
| `src/geometry.rs:347` (`tracker_rotation`) | `theta < T::ZERO` to `theta <= T::ZERO` | `theta == 0` gives `ratio = 1 / gcr >= 1` because `gcr` is in `(0, 1]`, so this comparison is never reached with a zero `theta`. |
