package solar

import (
	"errors"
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
			for _, v := range []string{"hour_angle", "right_ascension", "declination", "elevation_uncorrected", "elevation", "zenith", "azimuth"} {
				geometryCheck(t, math.Float64bits(positionField(p, v)) == math.Float64bits(positionField(q, v)), v, p, q)
			}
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
		var invalid *InvalidInputError
		geometryCheck(t, errors.As(e, &invalid) && invalid.Name == "jd", e)
	}
	_, e := Position(2451545, 8001, &s)
	geometryCheck(t, replayError("InvalidInput:delta_t", e), e)
	_, e = Position(2451545, 67, &s)
	geometryCheck(t, replayError("InvalidInput:latitude", e), e)
}

func sunGeometryEval[T Float](name string, a []T) (T, error) {
	switch name {
	case "hour_angle":
		return HourAngle(a[0], a[1], a[2])
	case "analytic_sun_position", "azimuth":
		z, az, e := AnalyticSunPosition(a[0], a[1], a[2])
		if name == "azimuth" {
			return az, e
		}
		return z, e
	case "sunset_hour_angle":
		return SunsetHourAngle(a[0], a[1])
	default:
		return DailyExtraterrestrialHorizontal(a[0], a[1], a[2])
	}
}

func TestHourAngleAnalyticSunPositionDailyExtraterrestrialHorizontal(t *testing.T) {
	replayExtra[float64](t, "sun_geometry", 25, sunGeometryEval[float64])
	replayExtra[float32](t, "sun_geometry", 25, sunGeometryEval[float32])
	for _, p := range []float64{-90, -70, -40, 0, 40, 70, 90} {
		for _, d := range []float64{-24, -10, 0, 10, 24} {
			z, _, e := AnalyticSunPosition(p, d, 0)
			geometryCheck(t, e == nil && math.Abs(z-math.Abs(p-d)) < 1e-6, z, e)
			for _, h := range []float64{20, 80, 150} {
				_, a, e := AnalyticSunPosition(p, d, h)
				_, b, f := AnalyticSunPosition(p, d, -h)
				gap := math.Abs(a - math.Mod(360-b, 360))
				geometryCheck(t, e == nil && f == nil && math.Min(gap, math.Abs(360-gap)) < 1e-10, a, b, e, f)
			}
			ws, e := SunsetHourAngle(p, d)
			geometryCheck(t, e == nil, e)
			if ws > 0 && ws < 180 {
				z, _, e := AnalyticSunPosition(p, d, ws)
				geometryCheck(t, e == nil && math.Abs(math.Cos(z*math.Pi/180)) < 1e-14, z, e)
			}
			q, e := DailyExtraterrestrialHorizontal(p, d, 1361)
			other, f := DailyExtraterrestrialHorizontal(-p, -d, 1361)
			geometryCheck(t, e == nil && f == nil && q >= 0 && math.Abs(q-other) < 1e-10, q, other, e, f)
		}
	}
}
