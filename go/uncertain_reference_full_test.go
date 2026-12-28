package solar

import (
	"bytes"
	"os"
	"strings"
	"testing"
)

type refCompFn = func(v, u []float64, c [][]float64) (ComponentsP[float64], error)

func refOut(f refCompFn, which int) refProp {
	return func(v, u []float64) (Propagated[float64], error) {
		c, err := f(v, u, nil)
		if err != nil {
			return Propagated[float64]{}, err
		}
		o := []OutputP[float64]{c.Ghi, c.Dni, c.Dhi}[which]
		if o.Err != nil {
			return Propagated[float64]{}, o.Err
		}
		return Propagated[float64]{Value: o.Value, StdDev: o.StdDev, Gradient: o.Gradient}, nil
	}
}

type refSingleFn = func(v, u []float64, c [][]float64) (Propagated[float64], error)

// refSeamFns adds the seam-bearing functions to the smooth ones.
func refSeamFns() map[string]refProp {
	m := refFns()
	for k, f := range map[string]refSingleFn{
		"cos_angle_of_incidence":            CosAngleOfIncidencePropagate[float64],
		"beam_component":                    BeamComponentPropagate[float64],
		"hay_davies_sky_diffuse":            HayDaviesSkyDiffusePropagate[float64],
		"klucher_sky_diffuse":               KlucherSkyDiffusePropagate[float64],
		"king_sky_diffuse":                  KingSkyDiffusePropagate[float64],
		"closure_dni":                       ClosureDniPropagate[float64],
		"closure_ghi":                       ClosureGhiPropagate[float64],
		"closure_dhi":                       ClosureDhiPropagate[float64],
		"clearsky_index":                    ClearskyIndexPropagate[float64],
		"relative_air_mass":                 RelativeAirMassPropagate[float64],
		"profile_angle":                     ProfileAnglePropagate[float64],
		"row_shaded_fraction":               RowShadedFractionPropagate[float64],
		"hour_angle":                        HourAnglePropagate[float64],
		"sunset_hour_angle":                 SunsetHourAnglePropagate[float64],
		"daily_extraterrestrial_horizontal": DailyExtraterrestrialHorizontalPropagate[float64],
		"haurwitz_ghi":                      HaurwitzGhiPropagate[float64],
		"clearness_index":                   ClearnessIndexPropagate[float64],
		"erbs_diffuse_fraction":             ErbsDiffuseFractionPropagate[float64],
		"orgill_hollands_diffuse_fraction":  OrgillHollandsDiffuseFractionPropagate[float64],
		"ashrae_iam":                        AshraeIamPropagate[float64],
		"martin_ruiz_iam":                   MartinRuizIamPropagate[float64],
		"physical_iam":                      PhysicalIamPropagate[float64],
		"schlick_iam":                       SchlickIamPropagate[float64],
	} {
		m[k] = refWrap(f)
	}
	m["tracker_rotation"] = func(v, u []float64) (Propagated[float64], error) {
		return TrackerRotationPropagate(v, u, nil, true)
	}
	m["erbs.dni"], m["erbs.dhi"] = refOut(ErbsPropagate[float64], 1), refOut(ErbsPropagate[float64], 2)
	m["orgill_hollands.dni"] = refOut(OrgillHollandsPropagate[float64], 1)
	m["orgill_hollands.dhi"] = refOut(OrgillHollandsPropagate[float64], 2)
	m["boland.dni"], m["boland.dhi"] = refOut(BolandPropagate[float64], 1), refOut(BolandPropagate[float64], 2)
	for i, n := range []string{"ghi", "dni", "dhi"} {
		m["ineichen_perez."+n] = refOut(IneichenPerezPropagate[float64], i)
	}
	return m
}

// Rows of functions that have no Go uncertain form in this release: delta_t and airmass_kasten1966 have no plain Go function.
var refNoGoForm = map[string]bool{"delta_t": true, "airmass_kasten1966": true}

// refAngle picks one output of a two-angle Propagate form as a single result.
func refAngle(pick int, o *[2]OutputP[float64], err error) (Propagated[float64], error) {
	if err != nil {
		return Propagated[float64]{}, err
	}
	if o[pick].Err != nil {
		return Propagated[float64]{}, o[pick].Err
	}
	x := o[pick]
	return Propagated[float64]{Value: x.Value, StdDev: x.StdDev, Gradient: x.Gradient}, nil
}

func refNewFns(m map[string]refProp) {
	for k, f := range map[string]refSingleFn{
		"boland_diffuse_fraction": BolandDiffuseFractionPropagate[float64],
		"masking_angle":           MaskingAnglePropagate[float64],
		"unix_to_julian_day":      UnixToJulianDayPropagate,
		"tracker_ideal_rotation":  TrackerIdealRotationPropagate[float64],
	} {
		m[k] = refWrap(f)
	}
	for i, n := range []string{"zenith", "azimuth"} {
		i := i
		m["analytic_sun_position."+n] = func(v, u []float64) (Propagated[float64], error) {
			a, err := AnalyticSunPositionPropagate(v, u, nil)
			return refAngle(i, &[2]OutputP[float64]{a.Zenith, a.Azimuth}, err)
		}
	}
	for i, n := range []string{"tilt", "azimuth"} {
		i := i
		m["tracker_surface."+n] = func(v, u []float64) (Propagated[float64], error) {
			a, err := TrackerSurfacePropagate(v, u, nil)
			return refAngle(i, &[2]OutputP[float64]{a.SurfaceTilt, a.SurfaceAzimuth}, err)
		}
	}
}

func TestUncertainReferenceFullReplay(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	fns := refSeamFns()
	refNewFns(fns)
	replayed, skipped := 0, 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n")[1:] {
		f := strings.Split(line, "\t")
		if refNoGoForm[f[0]] {
			skipped++
			continue
		}
		fn, ok := fns[f[0]]
		if !ok {
			t.Fatalf("function %s has no replay entry", f[0])
		}
		refCheckRow(t, fn, f)
		replayed++
	}
	if replayed+skipped != 113 || replayed < 90 {
		t.Errorf("replayed %d and skipped %d rows of 113", replayed, skipped)
	}
}

func TestUncertainReferenceFixtureCopyIsCanonical(t *testing.T) {
	copyBytes, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	canon := repoFile(t, "tests/data/uncertain_reference.tsv")
	if !bytes.Equal(copyBytes, canon) {
		t.Error("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}
