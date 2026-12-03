package solar

import (
	"math"
	"testing"
)

func positionField(p Topocentric, v string) float64 {
	return map[string]float64{"hour_angle": p.HourAngle, "right_ascension": p.RightAscension, "declination": p.Declination, "elevation_uncorrected": p.ElevationUncorrected, "elevation": p.Elevation, "zenith": p.Zenith, "azimuth": p.Azimuth}[v]
}
func TestPositionReplay(t *testing.T) {
	r, e, w := replay(t, "../tests/fixtures/values.tsv", "solar_position", func(v string, a []float64) (float64, error) {
		s := Site{a[2], a[3], a[4], a[5], a[6], a[7]}
		p, e := Position(a[0], a[1], &s)
		return positionField(p, v), e
	})
	t.Logf("Position rows=%d errors=%d worst=%g", r, e, w)
	geometryCheck(t, r == 291 && e == 32, r, e)
}
func TestPositionInputOrder(t *testing.T) {
	s := Site{91, 200, math.NaN(), 0, -300, 9}
	for _, jd := range []float64{990557, 3912881, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, e := Position(jd, 67, &s)
		geometryCheck(t, replayError("InvalidInput:jd", e), e)
	}
	_, e := Position(2451545, 8001, &s)
	geometryCheck(t, replayError("InvalidInput:delta_t", e), e)
	_, e = Position(2451545, 67, &s)
	geometryCheck(t, replayError("InvalidInput:latitude", e), e)
}
func TestHourAngleAnalyticSunPositionDailyExtraterrestrialHorizontal(t *testing.T) {
	replayExtra[float64](t, "sun_geometry", 25, portEval[float64])
	replayExtra[float32](t, "sun_geometry", 25, portEval[float32])
}
