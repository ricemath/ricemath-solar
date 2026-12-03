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
}

func TestPositionInputOrder(t *testing.T) {
	s := Site{91, 200, math.NaN(), 0, -300, 9}
	for _, c := range []struct {
		jd, dt float64
		name   string
	}{{990557, 67, "jd"}, {3912881, 67, "jd"}, {math.NaN(), 67, "jd"}, {math.Inf(1), 67, "jd"}, {math.Inf(-1), 67, "jd"}, {2451545, 8001, "delta_t"}, {2451545, 67, "latitude"}} {
		_, e := Position(c.jd, c.dt, &s)
		geometryCheck(t, replayError("InvalidInput:"+c.name, e), e)
	}
}

func TestHourAngleAnalyticSunPositionDailyExtraterrestrialHorizontal(t *testing.T) {
	replayExtra[float64](t, "sun_geometry", 25, portEval[float64])
	replayExtra[float32](t, "sun_geometry", 25, portEval[float32])
}
