package solar

// JulianDay converts a calendar date to Julian days using integer calendar terms
// followed by (n0+day)-0.5. Dates before 1582-10-15 use the Julian calendar.
// InvalidInputError checks year in [-2000,6000], month in [1,12], and finite
// day in [1,32), in that order. Days past a month end roll forward.
// NoValueError reports a nonfinite result.
func JulianDay(year int32, month uint32, day float64) (float64, error) {
	if year < -2000 || year > 6000 {
		return 0, &InvalidInputError{Name: "year", Reason: "must be in [-2000, 6000]"}
	}
	if month < 1 || month > 12 {
		return 0, &InvalidInputError{Name: "month", Reason: "must be in [1, 12]"}
	}
	if err := checkHalfOpen("day", day, 1, 32); err != nil {
		return 0, err
	}
	y, m := year, int32(month)
	if m < 3 {
		y--
		m += 12
	}
	n0 := (36525*(y+4716))/100 + (306001*(m+1))/10000 - 1524
	if year > 1582 || (year == 1582 && (month > 10 || (month == 10 && day >= 15))) {
		a := y / 100
		n0 += 2 - a + a/4
	}
	return value((float64(n0) + day) - 0.5)
}

// UnixToJulianDay returns seconds/86400+2440587.5 in UTC Julian days.
// Seconds count from 1970-01-01 UTC without leap seconds. InvalidInputError
// names seconds when nonfinite; NoValueError reports a nonfinite result.
func UnixToJulianDay(seconds float64) (float64, error) {
	if err := checkFinite("seconds", seconds); err != nil {
		return 0, err
	}
	return value(seconds/86400 + 2440587.5)
}
