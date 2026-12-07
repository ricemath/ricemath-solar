package solar

import (
	"math"
	"testing"
)

func TestPositionReplay(t *testing.T) {
	r, e, w := replay(t, "../tests/fixtures/values.tsv", "solar_position", func(v string, a []float64) (float64, error) {
		s := Site{a[2], a[3], a[4], a[5], a[6], a[7]}
		p, e := Position(a[0], a[1], &s)
		return map[string]float64{"hour_angle": p.HourAngle, "right_ascension": p.RightAscension, "declination": p.Declination, "elevation_uncorrected": p.ElevationUncorrected, "elevation": p.Elevation, "zenith": p.Zenith, "azimuth": p.Azimuth}[v], e
	})
	t.Logf("Position rows=%d errors=%d worst=%g", r, e, w)
	geometryCheck(t, r == 291 && e == 32, r, e)
	jd, err := JulianDay(2003, 10, 17+70230.0/86400)
	p, failure := Position(jd, 67, &Site{39.742476, -105.1786, 1830.14, 820, 11, 0.5667})
	geometryCheck(t, err == nil && failure == nil && math.Abs(p.Zenith-50.11162) <= 1e-5 && math.Abs(p.Azimuth-194.34024) <= 1e-5, p, err, failure)
}

func TestPositionInputOrder(t *testing.T) {
	s := Site{91, 200, math.NaN(), 0, -300, 9}
	for _, jd := range []float64{990557, 3912881, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, e := Position(jd, 67, &s)
		geometryCheck(t, replayError("InvalidInput:jd", e), e)
	}
}

func TestHourAngleAnalyticSunPositionDailyExtraterrestrialHorizontal(t *testing.T) {
	replayExtra[float64](t, "sun_geometry", 28, portEval[float64])
	replayExtra[float32](t, "sun_geometry", 28, portEval[float32])
}
