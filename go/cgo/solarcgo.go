//go:build cgo

package solarcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_solar_capi.a -ldl -lpthread -lm
#include "ricemath_solar.h"
typedef int32_t (*fn1d)(double, double *, rm_solar_error_detail *);
static int32_t call1d(fn1d f, double a0, double *out, rm_solar_error_detail *detail) { return f(a0, out, detail); }
typedef int32_t (*fn1f)(float, float *, rm_solar_error_detail *);
static int32_t call1f(fn1f f, float a0, float *out, rm_solar_error_detail *detail) { return f(a0, out, detail); }
typedef int32_t (*fn2d)(double, double, double *, rm_solar_error_detail *);
static int32_t call2d(fn2d f, double a0, double a1, double *out, rm_solar_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn2f)(float, float, float *, rm_solar_error_detail *);
static int32_t call2f(fn2f f, float a0, float a1, float *out, rm_solar_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn3d)(double, double, double, double *, rm_solar_error_detail *);
static int32_t call3d(fn3d f, double a0, double a1, double a2, double *out, rm_solar_error_detail *detail) { return f(a0, a1, a2, out, detail); }
typedef int32_t (*fn3f)(float, float, float, float *, rm_solar_error_detail *);
static int32_t call3f(fn3f f, float a0, float a1, float a2, float *out, rm_solar_error_detail *detail) { return f(a0, a1, a2, out, detail); }
typedef int32_t (*fn4d)(double, double, double, double, double *, rm_solar_error_detail *);
static int32_t call4d(fn4d f, double a0, double a1, double a2, double a3, double *out, rm_solar_error_detail *detail) { return f(a0, a1, a2, a3, out, detail); }
typedef int32_t (*fn4f)(float, float, float, float, float *, rm_solar_error_detail *);
static int32_t call4f(fn4f f, float a0, float a1, float a2, float a3, float *out, rm_solar_error_detail *detail) { return f(a0, a1, a2, a3, out, detail); }
typedef int32_t (*fn5d)(double, double, double, double, double, double *, rm_solar_error_detail *);
static int32_t call5d(fn5d f, double a0, double a1, double a2, double a3, double a4, double *out, rm_solar_error_detail *detail) { return f(a0, a1, a2, a3, a4, out, detail); }
typedef int32_t (*fn5f)(float, float, float, float, float, float *, rm_solar_error_detail *);
static int32_t call5f(fn5f f, float a0, float a1, float a2, float a3, float a4, float *out, rm_solar_error_detail *detail) { return f(a0, a1, a2, a3, a4, out, detail); }
typedef int32_t (*fn6d)(double, double, double, double, double, double, double *, rm_solar_error_detail *);
static int32_t call6d(fn6d f, double a0, double a1, double a2, double a3, double a4, double a5, double *out, rm_solar_error_detail *detail) { return f(a0, a1, a2, a3, a4, a5, out, detail); }
typedef int32_t (*fn6f)(float, float, float, float, float, float, float *, rm_solar_error_detail *);
static int32_t call6f(fn6f f, float a0, float a1, float a2, float a3, float a4, float a5, float *out, rm_solar_error_detail *detail) { return f(a0, a1, a2, a3, a4, a5, out, detail); }
typedef int32_t (*fn7d)(double, double, double, double, double, double, double, double *, rm_solar_error_detail *);
static int32_t call7d(fn7d f, double a0, double a1, double a2, double a3, double a4, double a5, double a6, double *out, rm_solar_error_detail *detail) { return f(a0, a1, a2, a3, a4, a5, a6, out, detail); }
typedef int32_t (*fn7f)(float, float, float, float, float, float, float, float *, rm_solar_error_detail *);
static int32_t call7f(fn7f f, float a0, float a1, float a2, float a3, float a4, float a5, float a6, float *out, rm_solar_error_detail *detail) { return f(a0, a1, a2, a3, a4, a5, a6, out, detail); }
*/
import "C"

import (
	"fmt"
	"strings"

	solar "github.com/ricemath/ricemath-solar-rust/go"
)

// call owns its output and error record for the duration of one C call.
func call[T, R any](names string, f func(*T, *C.rm_solar_error_detail) C.int32_t, convert func(T) R) (R, error) {
	var out T
	var detail C.rm_solar_error_detail
	code := f(&out, &detail)
	return convert(out), statusError(code, &detail, names)
}

func statusError(code C.int32_t, detail *C.rm_solar_error_detail, names string) error {
	if code == C.RM_SOLAR_OK {
		return nil
	}
	reason := C.GoString(&detail.reason[0])
	switch C.rm_solar_error_kind(code) {
	case C.RM_SOLAR_INVALID_INPUT:
		name := C.GoString(&detail.field[0])
		if name == "" {
			arguments := strings.Fields(names)
			position := int(code)/256 - 1
			if position >= 0 && position < len(arguments) {
				name = arguments[position]
			}
		}
		return &solar.InvalidInputError{Name: name, Reason: reason}
	case C.RM_SOLAR_NO_VALUE:
		return &solar.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("solar C status %s (%d): %s", C.GoString(C.rm_solar_error_kind_name(code)), int32(code), reason)
	}
}

func cSite(v *solar.Site) *C.rm_solar_site {
	if v == nil {
		return nil
	}
	return &C.rm_solar_site{
		latitude:               C.double(v.Latitude),
		longitude:              C.double(v.Longitude),
		elevation:              C.double(v.Elevation),
		pressure:               C.double(v.Pressure),
		temperature:            C.double(v.Temperature),
		atmospheric_refraction: C.double(v.AtmosphericRefraction),
	}
}

func cGeocentric(v *solar.Geocentric) *C.rm_solar_geocentric {
	if v == nil {
		return nil
	}
	return &C.rm_solar_geocentric{
		heliocentric_longitude: C.double(v.HeliocentricLongitude),
		heliocentric_latitude:  C.double(v.HeliocentricLatitude),
		radius_vector:          C.double(v.RadiusVector),
		nutation_longitude:     C.double(v.NutationLongitude),
		nutation_obliquity:     C.double(v.NutationObliquity),
		true_obliquity:         C.double(v.TrueObliquity),
		apparent_longitude:     C.double(v.ApparentLongitude),
		apparent_sidereal_time: C.double(v.ApparentSiderealTime),
		right_ascension:        C.double(v.RightAscension),
		declination:            C.double(v.Declination),
		equation_of_time:       C.double(v.EquationOfTime),
	}
}

func fromGeocentric(v C.rm_solar_geocentric) solar.Geocentric {
	return solar.Geocentric{
		HeliocentricLongitude: float64(v.heliocentric_longitude),
		HeliocentricLatitude:  float64(v.heliocentric_latitude),
		RadiusVector:          float64(v.radius_vector),
		NutationLongitude:     float64(v.nutation_longitude),
		NutationObliquity:     float64(v.nutation_obliquity),
		TrueObliquity:         float64(v.true_obliquity),
		ApparentLongitude:     float64(v.apparent_longitude),
		ApparentSiderealTime:  float64(v.apparent_sidereal_time),
		RightAscension:        float64(v.right_ascension),
		Declination:           float64(v.declination),
		EquationOfTime:        float64(v.equation_of_time),
	}
}

func fromTopocentric(v C.rm_solar_topocentric) solar.Topocentric {
	return solar.Topocentric{
		HourAngle:            float64(v.hour_angle),
		RightAscension:       float64(v.right_ascension),
		Declination:          float64(v.declination),
		ElevationUncorrected: float64(v.elevation_uncorrected),
		Elevation:            float64(v.elevation),
		Zenith:               float64(v.zenith),
		Azimuth:              float64(v.azimuth),
	}
}

func fromComponents(v C.rm_solar_components) solar.Components[float64] {
	return solar.Components[float64]{
		Ghi: float64(v.ghi),
		Dni: float64(v.dni),
		Dhi: float64(v.dhi),
	}
}

func fromComponentsF32(v C.rm_solar_components_f32) solar.Components[float32] {
	return solar.Components[float32]{
		Ghi: float32(v.ghi),
		Dni: float32(v.dni),
		Dhi: float32(v.dhi),
	}
}

func fromDouble(v C.double) float64 { return float64(v) }

func fromFloat(v C.float) float32 { return float32(v) }

// JulianDay calls the Rust implementation of solar.JulianDay through C.
func JulianDay(year int32, month uint32, day float64) (float64, error) {
	return call("year month day", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_julian_day(C.int32_t(year), C.uint32_t(month), C.double(day), out, detail)
	}, fromDouble)
}

// UnixToJulianDay calls the Rust implementation of solar.UnixToJulianDay through C.
func UnixToJulianDay(seconds float64) (float64, error) {
	return call("seconds", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_unix_to_julian_day(C.double(seconds), out, detail)
	}, fromDouble)
}

// SpaGeocentric calls the Rust implementation of solar.SpaGeocentric through C.
func SpaGeocentric(jd float64, deltaT float64) (solar.Geocentric, error) {
	return call("jd delta_t", func(out *C.rm_solar_geocentric, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_spa_geocentric(C.double(jd), C.double(deltaT), out, detail)
	}, fromGeocentric)
}

// SpaTopocentric calls the Rust implementation of solar.SpaTopocentric through C.
func SpaTopocentric(geocentric *solar.Geocentric, site *solar.Site) (solar.Topocentric, error) {
	return call("geocentric site", func(out *C.rm_solar_topocentric, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_spa_topocentric(cGeocentric(geocentric), cSite(site), out, detail)
	}, fromTopocentric)
}

// Position calls the Rust implementation of solar.Position through C.
func Position(jd float64, deltaT float64, site *solar.Site) (solar.Topocentric, error) {
	return call("jd delta_t site", func(out *C.rm_solar_topocentric, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_solar_position(C.double(jd), C.double(deltaT), cSite(site), out, detail)
	}, fromTopocentric)
}

func bind1d(names string, f C.fn1d) func(float64) (float64, error) {
	return func(a0 float64) (float64, error) {
		return call(names, func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call1d(f, C.double(a0), out, detail)
		}, fromDouble)
	}
}

func bind1f(names string, f C.fn1f) func(float32) (float32, error) {
	return func(a0 float32) (float32, error) {
		return call(names, func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call1f(f, C.float(a0), out, detail)
		}, fromFloat)
	}
}

func bind2d(names string, f C.fn2d) func(float64, float64) (float64, error) {
	return func(a0 float64, a1 float64) (float64, error) {
		return call(names, func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call2d(f, C.double(a0), C.double(a1), out, detail)
		}, fromDouble)
	}
}

func bind2f(names string, f C.fn2f) func(float32, float32) (float32, error) {
	return func(a0 float32, a1 float32) (float32, error) {
		return call(names, func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call2f(f, C.float(a0), C.float(a1), out, detail)
		}, fromFloat)
	}
}

func bind3d(names string, f C.fn3d) func(float64, float64, float64) (float64, error) {
	return func(a0 float64, a1 float64, a2 float64) (float64, error) {
		return call(names, func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call3d(f, C.double(a0), C.double(a1), C.double(a2), out, detail)
		}, fromDouble)
	}
}

func bind3f(names string, f C.fn3f) func(float32, float32, float32) (float32, error) {
	return func(a0 float32, a1 float32, a2 float32) (float32, error) {
		return call(names, func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call3f(f, C.float(a0), C.float(a1), C.float(a2), out, detail)
		}, fromFloat)
	}
}

func bind4d(names string, f C.fn4d) func(float64, float64, float64, float64) (float64, error) {
	return func(a0 float64, a1 float64, a2 float64, a3 float64) (float64, error) {
		return call(names, func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call4d(f, C.double(a0), C.double(a1), C.double(a2), C.double(a3), out, detail)
		}, fromDouble)
	}
}

func bind4f(names string, f C.fn4f) func(float32, float32, float32, float32) (float32, error) {
	return func(a0 float32, a1 float32, a2 float32, a3 float32) (float32, error) {
		return call(names, func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call4f(f, C.float(a0), C.float(a1), C.float(a2), C.float(a3), out, detail)
		}, fromFloat)
	}
}

func bind5d(names string, f C.fn5d) func(float64, float64, float64, float64, float64) (float64, error) {
	return func(a0 float64, a1 float64, a2 float64, a3 float64, a4 float64) (float64, error) {
		return call(names, func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call5d(f, C.double(a0), C.double(a1), C.double(a2), C.double(a3), C.double(a4), out, detail)
		}, fromDouble)
	}
}

func bind5f(names string, f C.fn5f) func(float32, float32, float32, float32, float32) (float32, error) {
	return func(a0 float32, a1 float32, a2 float32, a3 float32, a4 float32) (float32, error) {
		return call(names, func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call5f(f, C.float(a0), C.float(a1), C.float(a2), C.float(a3), C.float(a4), out, detail)
		}, fromFloat)
	}
}

func bind6d(names string, f C.fn6d) func(float64, float64, float64, float64, float64, float64) (float64, error) {
	return func(a0 float64, a1 float64, a2 float64, a3 float64, a4 float64, a5 float64) (float64, error) {
		return call(names, func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call6d(f, C.double(a0), C.double(a1), C.double(a2), C.double(a3), C.double(a4), C.double(a5), out, detail)
		}, fromDouble)
	}
}

func bind6f(names string, f C.fn6f) func(float32, float32, float32, float32, float32, float32) (float32, error) {
	return func(a0 float32, a1 float32, a2 float32, a3 float32, a4 float32, a5 float32) (float32, error) {
		return call(names, func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call6f(f, C.float(a0), C.float(a1), C.float(a2), C.float(a3), C.float(a4), C.float(a5), out, detail)
		}, fromFloat)
	}
}

func bind7d(names string, f C.fn7d) func(float64, float64, float64, float64, float64, float64, float64) (float64, error) {
	return func(a0 float64, a1 float64, a2 float64, a3 float64, a4 float64, a5 float64, a6 float64) (float64, error) {
		return call(names, func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call7d(f, C.double(a0), C.double(a1), C.double(a2), C.double(a3), C.double(a4), C.double(a5), C.double(a6), out, detail)
		}, fromDouble)
	}
}

func bind7f(names string, f C.fn7f) func(float32, float32, float32, float32, float32, float32, float32) (float32, error) {
	return func(a0 float32, a1 float32, a2 float32, a3 float32, a4 float32, a5 float32, a6 float32) (float32, error) {
		return call(names, func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
			return C.call7f(f, C.float(a0), C.float(a1), C.float(a2), C.float(a3), C.float(a4), C.float(a5), C.float(a6), out, detail)
		}, fromFloat)
	}
}

var (
	// CosAngleOfIncidence and CosAngleOfIncidenceF32 call the corresponding Rust model.
	CosAngleOfIncidence, CosAngleOfIncidenceF32 = bind4d("surface_tilt surface_azimuth solar_zenith solar_azimuth", C.fn4d(C.rm_solar_cos_angle_of_incidence)), bind4f("surface_tilt surface_azimuth solar_zenith solar_azimuth", C.fn4f(C.rm_solar_cos_angle_of_incidence_f32))
	// RelativeAirMass and RelativeAirMassF32 call the corresponding Rust model.
	RelativeAirMass, RelativeAirMassF32 = bind1d("zenith", C.fn1d(C.rm_solar_relative_air_mass)), bind1f("zenith", C.fn1f(C.rm_solar_relative_air_mass_f32))
	// AbsoluteAirMass and AbsoluteAirMassF32 call the corresponding Rust model.
	AbsoluteAirMass, AbsoluteAirMassF32 = bind2d("relative_air_mass pressure", C.fn2d(C.rm_solar_absolute_air_mass)), bind2f("relative_air_mass pressure", C.fn2f(C.rm_solar_absolute_air_mass_f32))
	// ExtraterrestrialIrradiance and ExtraterrestrialIrradianceF32 call the corresponding Rust model.
	ExtraterrestrialIrradiance, ExtraterrestrialIrradianceF32 = bind2d("day_of_year solar_constant", C.fn2d(C.rm_solar_extraterrestrial_irradiance)), bind2f("day_of_year solar_constant", C.fn2f(C.rm_solar_extraterrestrial_irradiance_f32))
	// HaurwitzGhi and HaurwitzGhiF32 call the corresponding Rust model.
	HaurwitzGhi, HaurwitzGhiF32 = bind1d("zenith", C.fn1d(C.rm_solar_haurwitz_ghi)), bind1f("zenith", C.fn1f(C.rm_solar_haurwitz_ghi_f32))
	// ClearnessIndex and ClearnessIndexF32 call the corresponding Rust model.
	ClearnessIndex, ClearnessIndexF32 = bind3d("ghi zenith dni_extra", C.fn3d(C.rm_solar_clearness_index)), bind3f("ghi zenith dni_extra", C.fn3f(C.rm_solar_clearness_index_f32))
	// ErbsDiffuseFraction and ErbsDiffuseFractionF32 call the corresponding Rust model.
	ErbsDiffuseFraction, ErbsDiffuseFractionF32 = bind1d("clearness_index", C.fn1d(C.rm_solar_erbs_diffuse_fraction)), bind1f("clearness_index", C.fn1f(C.rm_solar_erbs_diffuse_fraction_f32))
	// IsotropicSkyDiffuse and IsotropicSkyDiffuseF32 call the corresponding Rust model.
	IsotropicSkyDiffuse, IsotropicSkyDiffuseF32 = bind2d("surface_tilt dhi", C.fn2d(C.rm_solar_isotropic_sky_diffuse)), bind2f("surface_tilt dhi", C.fn2f(C.rm_solar_isotropic_sky_diffuse_f32))
	// GroundDiffuse and GroundDiffuseF32 call the corresponding Rust model.
	GroundDiffuse, GroundDiffuseF32 = bind3d("surface_tilt ghi albedo", C.fn3d(C.rm_solar_ground_diffuse)), bind3f("surface_tilt ghi albedo", C.fn3f(C.rm_solar_ground_diffuse_f32))
	// BeamComponent and BeamComponentF32 call the corresponding Rust model.
	BeamComponent, BeamComponentF32 = bind5d("surface_tilt surface_azimuth solar_zenith solar_azimuth dni", C.fn5d(C.rm_solar_beam_component)), bind5f("surface_tilt surface_azimuth solar_zenith solar_azimuth dni", C.fn5f(C.rm_solar_beam_component_f32))
	// HayDaviesSkyDiffuse and HayDaviesSkyDiffuseF32 call the corresponding Rust model.
	HayDaviesSkyDiffuse, HayDaviesSkyDiffuseF32 = bind7d("surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra", C.fn7d(C.rm_solar_hay_davies_sky_diffuse)), bind7f("surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra", C.fn7f(C.rm_solar_hay_davies_sky_diffuse_f32))
	// AshraeIam and AshraeIamF32 call the corresponding Rust model.
	AshraeIam, AshraeIamF32 = bind2d("aoi b0", C.fn2d(C.rm_solar_ashrae_iam)), bind2f("aoi b0", C.fn2f(C.rm_solar_ashrae_iam_f32))
	// MartinRuizIam and MartinRuizIamF32 call the corresponding Rust model.
	MartinRuizIam, MartinRuizIamF32 = bind2d("aoi a_r", C.fn2d(C.rm_solar_martin_ruiz_iam)), bind2f("aoi a_r", C.fn2f(C.rm_solar_martin_ruiz_iam_f32))
	// PhysicalIam and PhysicalIamF32 call the corresponding Rust model.
	PhysicalIam, PhysicalIamF32 = bind4d("aoi n extinction thickness", C.fn4d(C.rm_solar_physical_iam)), bind4f("aoi n extinction thickness", C.fn4f(C.rm_solar_physical_iam_f32))
	// SandiaModuleTemperature and SandiaModuleTemperatureF32 call the corresponding Rust model.
	SandiaModuleTemperature, SandiaModuleTemperatureF32 = bind5d("poa_global temp_air wind_speed a b", C.fn5d(C.rm_solar_sandia_module_temperature)), bind5f("poa_global temp_air wind_speed a b", C.fn5f(C.rm_solar_sandia_module_temperature_f32))
	// SandiaCellTemperature and SandiaCellTemperatureF32 call the corresponding Rust model.
	SandiaCellTemperature, SandiaCellTemperatureF32 = bind6d("poa_global temp_air wind_speed a b delta_t", C.fn6d(C.rm_solar_sandia_cell_temperature)), bind6f("poa_global temp_air wind_speed a b delta_t", C.fn6f(C.rm_solar_sandia_cell_temperature_f32))
	// FaimanTemperature and FaimanTemperatureF32 call the corresponding Rust model.
	FaimanTemperature, FaimanTemperatureF32 = bind5d("poa_global temp_air wind_speed u0 u1", C.fn5d(C.rm_solar_faiman_temperature)), bind5f("poa_global temp_air wind_speed u0 u1", C.fn5f(C.rm_solar_faiman_temperature_f32))
	// PvsystTemperature and PvsystTemperatureF32 call the corresponding Rust model.
	PvsystTemperature, PvsystTemperatureF32 = bind7d("poa_global temp_air wind_speed u_c u_v module_efficiency alpha_absorption", C.fn7d(C.rm_solar_pvsyst_temperature)), bind7f("poa_global temp_air wind_speed u_c u_v module_efficiency alpha_absorption", C.fn7f(C.rm_solar_pvsyst_temperature_f32))
)

// IneichenPerez calls the Rust implementation of solar.IneichenPerez through C.
func IneichenPerez(zenith float64, airMass float64, linkeTurbidity float64, altitude float64, dniExtra float64) (solar.Components[float64], error) {
	return call("zenith air_mass linke_turbidity altitude dni_extra", func(out *C.rm_solar_components, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_ineichen_perez(C.double(zenith), C.double(airMass), C.double(linkeTurbidity), C.double(altitude), C.double(dniExtra), out, detail)
	}, fromComponents)
}

// IneichenPerezF32 calls the Rust implementation of solar.IneichenPerez through C.
func IneichenPerezF32(zenith float32, airMass float32, linkeTurbidity float32, altitude float32, dniExtra float32) (solar.Components[float32], error) {
	return call("zenith air_mass linke_turbidity altitude dni_extra", func(out *C.rm_solar_components_f32, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_ineichen_perez_f32(C.float(zenith), C.float(airMass), C.float(linkeTurbidity), C.float(altitude), C.float(dniExtra), out, detail)
	}, fromComponentsF32)
}

// Erbs calls the Rust implementation of solar.Erbs through C.
func Erbs(ghi float64, zenith float64, dniExtra float64) (solar.Components[float64], error) {
	return call("ghi zenith dni_extra", func(out *C.rm_solar_components, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_erbs(C.double(ghi), C.double(zenith), C.double(dniExtra), out, detail)
	}, fromComponents)
}

// ErbsF32 calls the Rust implementation of solar.Erbs through C.
func ErbsF32(ghi float32, zenith float32, dniExtra float32) (solar.Components[float32], error) {
	return call("ghi zenith dni_extra", func(out *C.rm_solar_components_f32, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_erbs_f32(C.float(ghi), C.float(zenith), C.float(dniExtra), out, detail)
	}, fromComponentsF32)
}
