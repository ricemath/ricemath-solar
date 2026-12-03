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

func TestPositionEqualsPartsAndPaper(t *testing.T) {
	sites := []Site{{39.742476, -105.1786, 1830.14, 820, 11, 0.5667}, {78.2, 15.6, 50, 1005, -10, 0.5667}}
	for _, c := range []struct {
		y     int32
		m     uint32
		d, dt float64
	}{{2003, 10, 17 + 70230.0/86400, 67}, {2000, 1, 1.5, 64}, {-2000, 1, 1, -8000}, {6000, 1, 1, 8000}, {2024, 6, 21.5, 69}} {
		jd, e := JulianDay(c.y, c.m, c.d)
		geometryCheck(t, e == nil, e)
		for _, s := range sites {
			p, e := Position(jd, c.dt, &s)
			g, f := SpaGeocentric(jd, c.dt)
			q, h := SpaTopocentric(&g, &s)
			geometryCheck(t, e == nil && f == nil && h == nil, e, f, h)
			geometryCheck(t, p == q, p, q)
			geometryCheck(t, math.Abs(p.Zenith+p.Elevation-90) <= 1e-12, p)
			if c.y == 2003 && s == sites[0] {
				geometryCheck(t, math.Abs(p.Zenith-50.11162) <= 1e-5 && math.Abs(p.Azimuth-194.34024) <= 1e-5, p)
			}
		}
	}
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
