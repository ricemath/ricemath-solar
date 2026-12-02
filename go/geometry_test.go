package solar

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func geometryEval[T Float](name string, a []T) (T, error) {
	switch name {
	case "cos_angle_of_incidence":
		return CosAngleOfIncidence(a[0], a[1], a[2], a[3])
	case "relative_air_mass":
		return RelativeAirMass(a[0])
	case "absolute_air_mass":
		return AbsoluteAirMass(a[0], a[1])
	case "extraterrestrial_irradiance":
		return ExtraterrestrialIrradiance(a[0], a[1])
	case "profile_angle":
		return ProfileAngle(a[0], a[1], a[2])
	case "masking_angle":
		return MaskingAngle(a[0], a[1], a[2])
	case "row_shaded_fraction":
		return RowShadedFraction(a[0], a[1], a[2])
	case "masked_sky_view_factor":
		return MaskedSkyViewFactor(a[0], a[1])
	case "tracker_ideal_rotation":
		return TrackerIdealRotation(a[0], a[1], a[2], a[3])
	case "tracker_rotation":
		return TrackerRotation(a[0], a[1], a[2], a[3], a[4], a[5], a[6] != 0)
	default:
		tilt, az, err := TrackerSurface(a[0], a[1], a[2])
		if name == "tracker_surface" {
			return tilt, err
		}
		return az, err
	}
}

func replayGeometry[T Float](t *testing.T) {
	path := "../tests/fixtures/values.tsv"
	incidence := 576
	if is32[T]() {
		path = "../tests/fixtures/values_f32.tsv"
		incidence = 509
	}
	for _, c := range []struct {
		name      string
		rows, bad int
	}{
		{"cos_angle_of_incidence", incidence, 16},
		{"relative_air_mass", 19, 6},
		{"absolute_air_mass", 24, 8},
		{"extraterrestrial_irradiance", 30, 8},
	} {
		rows, bad, worst := replay(t, path, c.name, func(_ string, a []T) (T, error) { return geometryEval(c.name, a) })
		t.Logf("%s %s: rows=%d error rows=%d worst=%g", path, c.name, rows, bad, worst)
		if rows != c.rows || bad != c.bad {
			t.Errorf("%s counts: %d %d", c.name, rows, bad)
		}
	}
}

func geometryGap(name string, a, b float64) float64 {
	d := math.Abs(a - b)
	if name == "tracker_surface_azimuth" {
		return math.Min(d, 360-d)
	}
	return d
}

// These two generated formats differ from the main fixture header and column order.
func replayGeometryExtra[T Float](t *testing.T, tracker bool) {
	file, want, e := "row_shading", 28, 4
	if tracker {
		file, want, e = "tracker", 1680, 8
	}
	if is32[T]() {
		file += "_f32"
	}
	path := "../tests/data/" + file + ".tsv"
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	rows, bad, worst := 0, 0, 0.0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function") {
			continue
		}
		c := strings.Split(line, "\t")
		a := make([]T, e-1)
		for i := range a {
			if c[i+1] != "-" {
				a[i] = T(num(c[i+1]))
			}
		}
		y, err := geometryEval(c[0], a)
		rows++
		if c[e] != "-" {
			bad++
			expected := c[e]
			if !tracker && expected != "NoValue" {
				expected = "InvalidInput:" + expected
			}
			if !replayError(expected, err) {
				t.Errorf("%s: %s: %v", path, line, err)
			}
			continue
		}
		if err != nil {
			t.Errorf("%s: %s: %v", path, line, err)
			continue
		}
		worst = math.Max(worst, geometryExtraValue(t, path, line, c, e, y))
	}
	t.Logf("%s rows=%d error rows=%d worst=%g", path, rows, bad, worst)
	if rows != want {
		t.Errorf("got %d rows, want %d", rows, want)
	}
}

func geometryExtraValue[T Float](t *testing.T, path, line string, c []string, e int, y T) float64 {
	returnGap := 0.0
	o, scale, k, x := num(c[e+1]), num(c[e+2]), num(c[e+3]), num(c[e+4])
	unit := float64(epsilon[T]()) * scale
	bound := k * unit
	gap := geometryGap(c[0], float64(y), o)
	if unit > 0 {
		returnGap = gap / unit
	}
	if gap > bound || geometryGap(c[0], float64(y), x) > bound+geometryGap(c[0], x, o) {
		t.Errorf("%s: %s: got %g bound %g", path, line, y, bound)
	}
	return returnGap
}

func TestCosAngleOfIncidenceReplayF64(t *testing.T) { replayGeometry[float64](t) }
func TestCosAngleOfIncidenceReplayF32(t *testing.T) { replayGeometry[float32](t) }
func TestRowShadedFractionReplayBothTypes(t *testing.T) {
	replayGeometryExtra[float64](t, false)
	replayGeometryExtra[float32](t, false)
	rowProperties[float64](t)
	rowProperties[float32](t)
}
func TestTrackerReplayF64(t *testing.T) { replayGeometryExtra[float64](t, true) }
func TestTrackerReplayF32(t *testing.T) { replayGeometryExtra[float32](t, true) }

func TestCosAngleOfIncidenceProperties(t *testing.T) {
	for _, z := range []float64{0, 10, 45, 80, 120} {
		c, err := CosAngleOfIncidence(0, 180, z, 37)
		if err != nil || math.Abs(c-math.Cos(z*math.Pi/180)) > 4*epsilon[float64]() {
			t.Fatalf("horizontal %g %v", z, err)
		}
		for _, a := range [][3]float64{{30, 180, 135}, {75, 90, 300}} {
			p, e := CosAngleOfIncidence(a[0], a[1], z, a[2])
			q, f := CosAngleOfIncidence(z, a[2], a[0], a[1])
			if e != nil || f != nil || math.Abs(p-q) > 8*epsilon[float64]() || p < -1 || p > 1 {
				t.Fatal("incidence symmetry", p, q, e, f)
			}
		}
	}
}

func TestRelativeAirMassAndExtraterrestrialProperties(t *testing.T) {
	am0, e := RelativeAirMass(0.0)
	am60, f := RelativeAirMass(60.0)
	half, g := AbsoluteAirMass(am60, 101325.0/2)
	if e != nil || f != nil || g != nil || math.Abs(am0-1) >= 1e-3 || math.Abs(am60-2) >= 1e-2 || math.Abs(2*half-am60) > 4*epsilon[float64]()*am60 {
		t.Fatal("air mass", am0, am60, half, e, f, g)
	}
	jan, e := ExtraterrestrialIrradiance(3.0, 1361)
	jul, f := ExtraterrestrialIrradiance(185.0, 1361)
	if e != nil || f != nil || jan <= jul {
		t.Fatal("seasonal irradiance", jan, jul, e, f)
	}
	for _, d := range []float64{1, 60, 120, 200, 300, 366.5} {
		v, e := ExtraterrestrialIrradiance(d, 1361)
		if e != nil || math.Abs(v/1361-1) >= 0.036 {
			t.Fatal("irradiance", d, v, e)
		}
	}
}

func TestRelativeAirMassF32AgreesWithF64(t *testing.T) {
	for _, z := range []float32{0, 20, 50, 70, 85} {
		a, e := RelativeAirMass(z)
		b, f := RelativeAirMass(float64(z))
		c, g := CosAngleOfIncidence(30, 180, z, 150)
		d, h := CosAngleOfIncidence(30.0, 180, float64(z), 150)
		if e != nil || f != nil || g != nil || h != nil || math.Abs(float64(a)-b) > 64*float64(epsilon[float32]())*b || math.Abs(float64(c)-d) > 16*float64(epsilon[float32]()) {
			t.Fatal("precision agreement", z)
		}
	}
}

func TestCosAngleOfIncidenceInputsAreCheckedInOrder(t *testing.T) {
	for i, name := range []string{"surface_tilt", "surface_azimuth", "solar_zenith", "solar_azimuth"} {
		for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -361, 361} {
			a := []float64{0, 0, 0, 0}
			a[i] = v
			for j := i + 1; j < len(a); j++ {
				a[j] = 400
			}
			_, err := geometryEval("cos_angle_of_incidence", a)
			var invalid *InvalidInputError
			if !errors.As(err, &invalid) || invalid.Name != name {
				t.Fatalf("input %s: %v", name, err)
			}
		}
	}
	_, err := AbsoluteAirMass(float32(-1), 0)
	if !replayError("InvalidInput:relative_air_mass", err) {
		t.Fatal(err)
	}
}

func rowInputProperties[T Float](t *testing.T) {
	for _, signature := range []string{"profile_angle solar_zenith solar_azimuth surface_azimuth", "masking_angle surface_tilt gcr slant_height", "row_shaded_fraction profile_angle surface_tilt gcr", "masked_sky_view_factor surface_tilt masking_angle"} {
		fields := strings.Fields(signature)
		for i, field := range fields[1:] {
			for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -361, 361} {
				a := []T{30, 0.5, 0.5}
				a[i] = T(bad)
				_, err := geometryEval(fields[0], a)
				if !replayError("InvalidInput:"+field, err) {
					t.Fatalf("%s %s: %v", fields[0], field, err)
				}
			}
		}
	}
}

func rowProperties[T Float](t *testing.T) {
	tol := T(64) * epsilon[T]()
	rowInputProperties[T](t)
	if _, err := RowShadedFraction(T(0), T(0), T(1)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	for _, b := range []T{0, 10, 45, 90} {
		for _, g := range []T{0.3, 0.5, 1} {
			top, e := MaskingAngle(b, g, 1)
			cutoff, f := MaskingAngle(b, g, 0)
			if e != nil || f != nil || abs(top) > tol {
				t.Fatal("mask limits", top, e, f)
			}
			if cutoff > tol {
				shade, e := RowShadedFraction(cutoff*T(0.5), b, g)
				edge, f := RowShadedFraction(cutoff, b, g)
				if e != nil || f != nil || shade <= 0 || edge > tol {
					t.Fatal("cutoff", shade, edge, e, f)
				}
			}
			previous := T(1)
			for a := 1; a < 90; a++ {
				shade, e := RowShadedFraction(T(a), b, g)
				if e != nil || shade > previous+tol || (T(a) >= cutoff && shade > tol) {
					t.Fatal("shade monotonicity", a, b, g, shade, e)
				}
				previous = shade
			}
		}
		sky, e := MaskedSkyViewFactor(b, 0)
		// The transposition function is not ported yet; use its independent textbook identity.
		if e != nil || abs(sky-T((1+cos(radians(b)))*T(0.5))) > tol {
			t.Fatal("open sky", sky, e)
		}
	}
}

func TestTrackerNoonIsZero(t *testing.T) {
	ideal, e := TrackerIdealRotation(40.0, 180, 0, 180)
	r, f := TrackerRotation(40.0, 180, 0, 180, 60, 0.4, true)
	if e != nil || f != nil || math.Abs(ideal) >= 1e-12 || math.Abs(r) >= 1e-12 {
		t.Fatal(ideal, r, e, f)
	}
}

func TestTrackerIdealMaximizesCosAngleOfIncidence(t *testing.T) {
	for _, axis := range [][2]float64{{0, 180}, {10, 180}, {20, 200}} {
		for _, sun := range [][2]float64{{30, 100}, {50, 140}, {70, 250}, {80, 290}} {
			ideal, e := TrackerIdealRotation(sun[0], sun[1], axis[0], axis[1])
			if e != nil {
				t.Fatal(e)
			}
			at := func(r float64) float64 {
				tilt, az, e := TrackerSurface(r, axis[0], axis[1])
				if e != nil {
					t.Fatal(e)
				}
				c, e := CosAngleOfIncidence(tilt, az, sun[0], sun[1])
				if e != nil {
					t.Fatal(e)
				}
				return c
			}
			best := at(ideal)
			for _, d := range []float64{-20, -5, -0.5, 0.5, 5, 20} {
				if best < at(ideal+d)-1e-12 {
					t.Fatal("ideal rotation", axis, sun, d)
				}
			}
		}
	}
}

func TestTrackerBacktrackingLeavesNoShade(t *testing.T) {
	for _, g := range []float64{0.3, 0.5, 1} {
		for _, sun := range [][2]float64{{20, 100}, {60, 110}, {80, 95}, {75, 265}} {
			ideal, e := TrackerIdealRotation(sun[0], sun[1], 0, 180)
			theta, f := TrackerRotation(sun[0], sun[1], 0, 180, 90, g, true)
			if e != nil || f != nil || g*math.Cos((ideal-theta)*math.Pi/180) > math.Abs(math.Cos(ideal*math.Pi/180))+1e-12 {
				t.Fatal("backtracking", g, sun, e, f)
			}
		}
	}
}

func TestTrackerSurfaceAndErrors(t *testing.T) {
	tilt, az, e := TrackerSurface(0.0, 10, 180)
	if e != nil || math.Abs(tilt-10) >= 1e-12 || math.Min(az, 360-az) >= 1e-9 {
		t.Fatal(tilt, az, e)
	}
	if _, e := TrackerRotation(90.0, 100, 0, 180, 60, 0.5, true); !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
	if _, _, e := TrackerSurface(float32(0), 90, 180); e == nil {
		t.Fatal("axis tilt accepted")
	}
}

func TestCosAngleOfIncidenceLimitsAndErrors(t *testing.T) {
	up, e := CosAngleOfIncidence(0.0, 0, 0, 0)
	down, f := CosAngleOfIncidence(float32(180), 0, 0, 0)
	if e != nil || f != nil || up != 1 || down != -1 {
		t.Fatal(up, down, e, f)
	}
	if _, e := CosAngleOfIncidence(181.0, 0, 0, 0); !replayError("InvalidInput:surface_tilt", e) {
		t.Fatal(e)
	}
	if _, e := RelativeAirMass(90.5); !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
	am, e := RelativeAirMass(float32(0))
	if e != nil || abs(am-1) >= 1e-3 {
		t.Fatal(am, e)
	}
	if _, e := AbsoluteAirMass(1.0, 0); e == nil {
		t.Fatal("zero pressure accepted")
	}
	if _, e := ExtraterrestrialIrradiance(367.0, 1361); e == nil {
		t.Fatal("day 367 accepted")
	}
}
