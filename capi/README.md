# C library

See [the C API page](../docs/c-api.md) for build instructions and the complete API.

## Number types

C accepts three forms for a real input. The plain function uses `double`. A name ending in
`_f32` takes and returns `float`. A name ending in `_ratio` takes `rm_ratio { int64_t num;
int64_t den; }` for each real input and returns the exact reduced ratio. A zero denominator
is an invalid input. A result whose numerator or positive denominator does not fit in
`int64_t` gives a no-value error and leaves the output untouched.

The `_i64` form takes `int64_t` for each real input and gives the same exact ratio as
`_ratio`. An `int32_t` enters it without loss. This form is necessary because C silently
converts `int64_t` to `double`, including integers above 2^53 that `double` cannot hold.
The exact forms preserve 2^53 + 1 when the result fits; they never round it to 2^53.

```c
float single = 0;
rm_ratio ratio = {0, 1};
rm_solar_absolute_air_mass_f32(2, 101325, &single, NULL); /* 2 */
rm_solar_absolute_air_mass_ratio((rm_ratio){2, 1}, (rm_ratio){101325, 1},
                                &ratio, NULL); /* 2/1 */
rm_solar_absolute_air_mass_i64(2, 101325, &ratio, NULL); /* 2/1 */
printf("f32 %.0f ratio %lld/%lld\n", (double)single,
       (long long)ratio.num, (long long)ratio.den);
```

```text
f32 2 ratio 2/1
```

The [shared index](../docs/number-forms.tsv) decides which forms exist: `-` means no form.
The [C omissions](../docs/c-number-form-omissions.md) name the batch forms without a C entry point;
converting their lists needs caller workspace. Existing C array functions keep their native
`float` forms. No library allocation is needed. The batch rows are the only rounded ratio
rows in the present index, and have no C ratio form.

