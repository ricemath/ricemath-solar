# Methods: time

## julian_day

**What it calculates.** The Julian day (days since noon UT on 4713 BC January 1, Julian calendar) of a calendar date, as `f64`. The day of the month may carry a fraction.

**Equation.** With `Y` year and `M` month; if `M < 3` use `Y - 1` and `M + 12`: `JD = floor(365.25 (Y + 4716)) + floor(30.6001 (M + 1)) + D - 1524.5 + B`. For a Gregorian date `B = 2 - floor(Y / 100) + floor(Y / 400)`; for a Julian-calendar date `B = 0`. The code computes the two integer parts in integer arithmetic (`36525 (Y + 4716) / 100` and `306001 (M + 1) / 10000`).

**Steps the code does.** Check `year` in `[-2000, 6000]`, `month` in `[1, 12]`, `day` in `[1, 32)`. Shift January and February. Sum the integer parts. If the date is 1582-10-15 or later, add `B` (the Gregorian rule). Add the day and subtract 0.5. Check that the result is finite.

**Valid range and errors.** As in the checks. The code does not check that the day exists in the month. Dates 1582-10-05 to 1582-10-14 are treated as Julian-calendar dates.

**Source.** The Julian day equation of Reda and Andreas (2004), `reda2004`. The work was not read here, so the locator is missing; this section was written from the code. The `floor` of a negative year in integer arithmetic truncates toward zero, so the result for years before -4716 would differ; the range of the check excludes them.

## unix_to_julian_day

**What it calculates.** The Julian day of a Unix time (seconds since 1970-01-01T00:00:00 UTC, with no leap seconds).

**Equation.** `JD = s / 86400 + 2440587.5`.

**Steps the code does.** Check that `s` is finite. Evaluate the equation. Check that the result is finite.

**Valid range and errors.** Any finite `s`; a non-finite result gives `NoValue`.

**Source.** A definition. A day has 86400 s, and the Unix epoch is Julian day 2440587.5. Leap seconds are not counted, as in Unix time itself.
