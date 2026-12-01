# Convert calendar dates and Unix time to Julian day

Convert a calendar date or Unix timestamp to Julian day (JD, in days) with `julian_day` or `unix_to_julian_day`. The calendar conversion uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date onward.

## Convert a date and print Julian day

This complete test body uses `f64`. In an application, put it in a function returning `Result<(), Error>`; `?` passes errors to the caller.

```rust
use ricemath_solar::{Error, julian_day, unix_to_julian_day};
let jd = julian_day(2000, 1, 1.5)?; // January 1 at noon, UT.
let epoch = unix_to_julian_day(0.0)?; // Seconds since 1970-01-01 UTC.
println!("Calendar JD: {jd} days; Unix epoch JD: {epoch} days");
assert!(jd.is_finite() && epoch.is_finite());
assert!(matches!(
    julian_day(2000, 1, 32.0),
    Err(Error::InvalidInput { .. })
));
Ok::<(), Error>(())
```

## Inputs

Ranges come from the [time spec](../../spec/time.yaml) and [rustdoc](../../src/time.rs). All floating inputs must be finite. Brackets include an endpoint; parentheses exclude it.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `year` | astronomical year | [−2000, 6000] | `InvalidInput` |
| `month` | month number | [1, 12] | `InvalidInput` |
| `day` | day of month, with fraction | [1, 32) | `InvalidInput` |
| `seconds` | s since 1970-01-01 UTC, without leap seconds | any finite value | `InvalidInput` |

## Handle errors

`InvalidInput { name, reason }` identifies the invalid argument. Correct that argument before retrying. Use `?` as above to propagate the root `Error` type, or display its `Display` message to the caller. The enum is non-exhaustive; include a fallback arm when matching it in an application. A valid Unix timestamp can produce a JD outside the accepted SPA range.

## Accuracy

The [validation report](../validation-report.json) records `worst = 0` for both functions: 36 `julian_day` rows (8 error rows) and 10 Unix rows (2 error rows). `worst` is error divided by `eps × scale`, with scale defined in [PLAN](../../PLAN.md). Zero is the observed fixture result, not a guarantee for every input. The [spec](../../spec/time.yaml) uses route S in place of unavailable route X values.

## Pitfalls

A day past the month's end rolls into the next month; this is not a civil-date validator. Year 0 means 1 BC. Convert local clock time to the intended time scale before passing the fractional day; these functions do not accept a time zone. SPA needs UT; Unix conversion returns UTC, treated as UT by the crate. Time and SPA accept only `f64`: near JD 2.45e6, `f32` resolves only 0.25 day ([PLAN](../../PLAN.md)).

## Related

Use [SPA solar position](solar-position-spa.md) with the resulting JD. See [`julian_day` and `unix_to_julian_day`](../../src/time.rs) for both conversions, and [air mass and extraterrestrial irradiance](air-mass-and-extraterrestrial-irradiance.md) for day-of-year inputs, which are different from JD.
