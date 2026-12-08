Mutants not caught before this row: 7; killed by this row: 2; listed as equivalent: 4; not killed, real-code finding: 1.

Locations below refer to production source lines, which this row does not change.
The `narrow` test is `narrowing_keeps_the_high_nan_payload_bits_and_quiets` in the test module of
`src/float.rs`, because `narrow` is private. The `tracker_surface` tests are in
`tests/mutants_3_float_geometry.rs`.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| `src/float.rs:138` (`narrow`) | `0x7fc0_0000 \| (fraction >> 29)` to `0x7fc0_0000 ^ (fraction >> 29)` | The quiet NaN `0x7ff8_0000_0000_0000` has fraction bit 51 set, which shifts onto the quiet bit `0x0040_0000`; XOR clears it and gives `0x7f80_0000` (infinity) in place of `0x7fc0_0000`. |
| `src/float.rs:138` (`narrow`) | `fraction >> 29` to `fraction << 29` | The NaN `0x7ff0_0000_0000_0001` must narrow to `0x7fc0_0000`; the left shift moves fraction bit 0 to bit 29 of the result and gives `0x7fe0_0000`. |

## Equivalent

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/float.rs:145` (`narrow`) | `(1_u64 << 52) \| fraction` to `(1_u64 << 52) ^ fraction` | `fraction` is masked with `0x000f_ffff_ffff_ffff`, so it has no bit at position 52, and OR equals XOR for operands with no common set bit. |
| `src/float.rs:154` (`narrow`) | `sign \| magnitude` to `sign ^ magnitude` | `sign` is only bit 31, and every `magnitude` branch is at most `0x7fff_ffff` (infinity `0x7f80_0000`, NaN `0x7fc0_0000 \| (fraction >> 29)` with `fraction >> 29 < 2^23`, a normal value whose rounding carry stops at `0x7f80_0000` because `exponent < 1151`, or a subnormal), so the operands share no set bit. |
| `src/geometry.rs:345` (`tracker_rotation`) | `ratio < T::ONE` to `ratio <= T::ONE` | At `ratio == 1` the extra branch adds or subtracts `acos(1) = 0`, which leaves `theta` with the same bits (also for `-0.0`, because `-0.0 - 0.0 == -0.0`). |
| `src/geometry.rs:347` (`tracker_rotation`) | `theta < T::ZERO` to `theta <= T::ZERO` | The branch only runs when `ratio = \|cos(theta)\| / gcr < 1`, but `theta == 0` gives `ratio = 1 / gcr >= 1` because `gcr` is checked to be in `(0, 1]`, so the changed comparison is never reached with `theta == 0`. |

## Not killed: real-code finding

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/geometry.rs:408` (`tracker_surface`) | `azimuth < T::ZERO` to `azimuth <= T::ZERO` | The only input that tells them apart is `azimuth == -0.0`: `tracker_surface(-0.0, 0.0, 0.0)` gives `east = -0.0`, `north = +0.0` and `atan2(-0.0, +0.0) = -0.0`, which the real code returns, while the mutant adds 360 and then maps 360 to `+0.0`. |

A test that kills this mutant would have to require the azimuth `-0.0`, which is outside the
documented range `[0, 360)` by its sign bit; the mutant gives the documented `+0.0`. This row does not
change the code, so no test locks in either sign of zero. The flat-panel test in
`tests/mutants_3_float_geometry.rs` checks only the value (`0` or `180`). Also, the documentation
says that a flat panel gives azimuth 0, but `tracker_surface(0.0, 0.0, 0.0)` gives 180, because
`atan2(+0.0, -0.0) = 180` degrees.
