//go:build cgo

package solarcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_solar_capi.a -ldl -lpthread -lm
#include "ricemath_solar.h"
typedef void (*model)(void);
#define P1(t) t
#define A1(t) (t)a[0]
#define P2(t) P1(t), t
#define A2(t) A1(t), (t)a[1]
#define P3(t) P2(t), t
#define A3(t) A2(t), (t)a[2]
#define P4(t) P3(t), t
#define A4(t) A3(t), (t)a[3]
#define P5(t) P4(t), t
#define A5(t) A4(t), (t)a[4]
#define P6(t) P5(t), t
#define A6(t) A5(t), (t)a[5]
#define P7(t) P6(t), t
#define A7(t) A6(t), (t)a[6]
// Each model is cast back to its exact signature before it is called.
#define CALL(n) case n: if (f32) { float y = 0; int32_t code = ((int32_t (*)(P##n(float), float *, rm_solar_error_detail *))f)(A##n(float), &y, detail); *out = y; return code; } return ((int32_t (*)(P##n(double), double *, rm_solar_error_detail *))f)(A##n(double), out, detail);
static int32_t evaluate(model f, int n, int f32, double *a, double *out, rm_solar_error_detail *detail) {
 switch (n) { CALL(1) CALL(2) CALL(3) CALL(4) CALL(5) CALL(6) CALL(7) }
 return RM_SOLAR_UNKNOWN_ERROR;
}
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
	return &C.rm_solar_site{latitude: C.double(v.Latitude), longitude: C.double(v.Longitude), elevation: C.double(v.Elevation), pressure: C.double(v.Pressure), temperature: C.double(v.Temperature), atmospheric_refraction: C.double(v.AtmosphericRefraction)}
}

func cGeocentric(v *solar.Geocentric) *C.rm_solar_geocentric {
	if v == nil {
		return nil
	}
	return &C.rm_solar_geocentric{heliocentric_longitude: C.double(v.HeliocentricLongitude), heliocentric_latitude: C.double(v.HeliocentricLatitude), radius_vector: C.double(v.RadiusVector), nutation_longitude: C.double(v.NutationLongitude), nutation_obliquity: C.double(v.NutationObliquity), true_obliquity: C.double(v.TrueObliquity), apparent_longitude: C.double(v.ApparentLongitude), apparent_sidereal_time: C.double(v.ApparentSiderealTime), right_ascension: C.double(v.RightAscension), declination: C.double(v.Declination), equation_of_time: C.double(v.EquationOfTime)}
}

func fromGeocentric(v C.rm_solar_geocentric) solar.Geocentric {
	return solar.Geocentric{HeliocentricLongitude: float64(v.heliocentric_longitude), HeliocentricLatitude: float64(v.heliocentric_latitude), RadiusVector: float64(v.radius_vector), NutationLongitude: float64(v.nutation_longitude), NutationObliquity: float64(v.nutation_obliquity), TrueObliquity: float64(v.true_obliquity), ApparentLongitude: float64(v.apparent_longitude), ApparentSiderealTime: float64(v.apparent_sidereal_time), RightAscension: float64(v.right_ascension), Declination: float64(v.declination), EquationOfTime: float64(v.equation_of_time)}
}

func fromTopocentric(v C.rm_solar_topocentric) solar.Topocentric {
	return solar.Topocentric{HourAngle: float64(v.hour_angle), RightAscension: float64(v.right_ascension), Declination: float64(v.declination), ElevationUncorrected: float64(v.elevation_uncorrected), Elevation: float64(v.elevation), Zenith: float64(v.zenith), Azimuth: float64(v.azimuth)}
}

func fromComponents(v C.rm_solar_components) solar.Components[float64] {
	return solar.Components[float64]{Ghi: float64(v.ghi), Dni: float64(v.dni), Dhi: float64(v.dhi)}
}

func fromComponentsF32(v C.rm_solar_components_f32) solar.Components[float32] {
	return solar.Components[float32]{Ghi: float32(v.ghi), Dni: float32(v.dni), Dhi: float32(v.dhi)}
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

// scalar keeps all C storage local; float32 arguments are rounded before crossing C.
func scalar[T solar.Float](f C.model, names string, args ...T) (T, error) {
	var out C.double
	var detail C.rm_solar_error_detail
	var a [7]C.double
	for i, v := range args {
		a[i] = C.double(v)
	}
	var f32 C.int
	if T(1)+T(0x1p-24) == T(1) {
		f32 = 1
	}
	code := C.evaluate(f, C.int(len(args)), f32, &a[0], &out, &detail)
	return T(out), statusError(code, &detail, names)
}

func bind1[T solar.Float](names string, f C.model) func(T) (T, error) {
	return func(a0 T) (T, error) { return scalar(f, names, a0) }
}

func bind2[T solar.Float](names string, f C.model) func(T, T) (T, error) {
	return func(a0 T, a1 T) (T, error) { return scalar(f, names, a0, a1) }
}

func bind3[T solar.Float](names string, f C.model) func(T, T, T) (T, error) {
	return func(a0 T, a1 T, a2 T) (T, error) { return scalar(f, names, a0, a1, a2) }
}

func bind4[T solar.Float](names string, f C.model) func(T, T, T, T) (T, error) {
	return func(a0 T, a1 T, a2 T, a3 T) (T, error) { return scalar(f, names, a0, a1, a2, a3) }
}

func bind5[T solar.Float](names string, f C.model) func(T, T, T, T, T) (T, error) {
	return func(a0 T, a1 T, a2 T, a3 T, a4 T) (T, error) { return scalar(f, names, a0, a1, a2, a3, a4) }
}

func bind6[T solar.Float](names string, f C.model) func(T, T, T, T, T, T) (T, error) {
	return func(a0 T, a1 T, a2 T, a3 T, a4 T, a5 T) (T, error) { return scalar(f, names, a0, a1, a2, a3, a4, a5) }
}

func bind7[T solar.Float](names string, f C.model) func(T, T, T, T, T, T, T) (T, error) {
	return func(a0 T, a1 T, a2 T, a3 T, a4 T, a5 T, a6 T) (T, error) {
		return scalar(f, names, a0, a1, a2, a3, a4, a5, a6)
	}
}

var (
	// CosAngleOfIncidence and CosAngleOfIncidenceF32 call the corresponding Rust model.
	CosAngleOfIncidence, CosAngleOfIncidenceF32 = bind4[float64]("surface_tilt surface_azimuth solar_zenith solar_azimuth", C.model(C.rm_solar_cos_angle_of_incidence)), bind4[float32]("surface_tilt surface_azimuth solar_zenith solar_azimuth", C.model(C.rm_solar_cos_angle_of_incidence_f32))
	// RelativeAirMass and RelativeAirMassF32 call the corresponding Rust model.
	RelativeAirMass, RelativeAirMassF32 = bind1[float64]("zenith", C.model(C.rm_solar_relative_air_mass)), bind1[float32]("zenith", C.model(C.rm_solar_relative_air_mass_f32))
	// AbsoluteAirMass and AbsoluteAirMassF32 call the corresponding Rust model.
	AbsoluteAirMass, AbsoluteAirMassF32 = bind2[float64]("relative_air_mass pressure", C.model(C.rm_solar_absolute_air_mass)), bind2[float32]("relative_air_mass pressure", C.model(C.rm_solar_absolute_air_mass_f32))
	// ExtraterrestrialIrradiance and ExtraterrestrialIrradianceF32 call the corresponding Rust model.
	ExtraterrestrialIrradiance, ExtraterrestrialIrradianceF32 = bind2[float64]("day_of_year solar_constant", C.model(C.rm_solar_extraterrestrial_irradiance)), bind2[float32]("day_of_year solar_constant", C.model(C.rm_solar_extraterrestrial_irradiance_f32))
	// HaurwitzGhi and HaurwitzGhiF32 call the corresponding Rust model.
	HaurwitzGhi, HaurwitzGhiF32 = bind1[float64]("zenith", C.model(C.rm_solar_haurwitz_ghi)), bind1[float32]("zenith", C.model(C.rm_solar_haurwitz_ghi_f32))
	// ClearnessIndex and ClearnessIndexF32 call the corresponding Rust model.
	ClearnessIndex, ClearnessIndexF32 = bind3[float64]("ghi zenith dni_extra", C.model(C.rm_solar_clearness_index)), bind3[float32]("ghi zenith dni_extra", C.model(C.rm_solar_clearness_index_f32))
	// ErbsDiffuseFraction and ErbsDiffuseFractionF32 call the corresponding Rust model.
	ErbsDiffuseFraction, ErbsDiffuseFractionF32 = bind1[float64]("clearness_index", C.model(C.rm_solar_erbs_diffuse_fraction)), bind1[float32]("clearness_index", C.model(C.rm_solar_erbs_diffuse_fraction_f32))
	// IsotropicSkyDiffuse and IsotropicSkyDiffuseF32 call the corresponding Rust model.
	IsotropicSkyDiffuse, IsotropicSkyDiffuseF32 = bind2[float64]("surface_tilt dhi", C.model(C.rm_solar_isotropic_sky_diffuse)), bind2[float32]("surface_tilt dhi", C.model(C.rm_solar_isotropic_sky_diffuse_f32))
	// GroundDiffuse and GroundDiffuseF32 call the corresponding Rust model.
	GroundDiffuse, GroundDiffuseF32 = bind3[float64]("surface_tilt ghi albedo", C.model(C.rm_solar_ground_diffuse)), bind3[float32]("surface_tilt ghi albedo", C.model(C.rm_solar_ground_diffuse_f32))
	// BeamComponent and BeamComponentF32 call the corresponding Rust model.
	BeamComponent, BeamComponentF32 = bind5[float64]("surface_tilt surface_azimuth solar_zenith solar_azimuth dni", C.model(C.rm_solar_beam_component)), bind5[float32]("surface_tilt surface_azimuth solar_zenith solar_azimuth dni", C.model(C.rm_solar_beam_component_f32))
	// HayDaviesSkyDiffuse and HayDaviesSkyDiffuseF32 call the corresponding Rust model.
	HayDaviesSkyDiffuse, HayDaviesSkyDiffuseF32 = bind7[float64]("surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra", C.model(C.rm_solar_hay_davies_sky_diffuse)), bind7[float32]("surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra", C.model(C.rm_solar_hay_davies_sky_diffuse_f32))
	// AshraeIam and AshraeIamF32 call the corresponding Rust model.
	AshraeIam, AshraeIamF32 = bind2[float64]("aoi b0", C.model(C.rm_solar_ashrae_iam)), bind2[float32]("aoi b0", C.model(C.rm_solar_ashrae_iam_f32))
	// MartinRuizIam and MartinRuizIamF32 call the corresponding Rust model.
	MartinRuizIam, MartinRuizIamF32 = bind2[float64]("aoi a_r", C.model(C.rm_solar_martin_ruiz_iam)), bind2[float32]("aoi a_r", C.model(C.rm_solar_martin_ruiz_iam_f32))
	// PhysicalIam and PhysicalIamF32 call the corresponding Rust model.
	PhysicalIam, PhysicalIamF32 = bind4[float64]("aoi n extinction thickness", C.model(C.rm_solar_physical_iam)), bind4[float32]("aoi n extinction thickness", C.model(C.rm_solar_physical_iam_f32))
	// SandiaModuleTemperature and SandiaModuleTemperatureF32 call the corresponding Rust model.
	SandiaModuleTemperature, SandiaModuleTemperatureF32 = bind5[float64]("poa_global temp_air wind_speed a b", C.model(C.rm_solar_sandia_module_temperature)), bind5[float32]("poa_global temp_air wind_speed a b", C.model(C.rm_solar_sandia_module_temperature_f32))
	// SandiaCellTemperature and SandiaCellTemperatureF32 call the corresponding Rust model.
	SandiaCellTemperature, SandiaCellTemperatureF32 = bind6[float64]("poa_global temp_air wind_speed a b delta_t", C.model(C.rm_solar_sandia_cell_temperature)), bind6[float32]("poa_global temp_air wind_speed a b delta_t", C.model(C.rm_solar_sandia_cell_temperature_f32))
	// FaimanTemperature and FaimanTemperatureF32 call the corresponding Rust model.
	FaimanTemperature, FaimanTemperatureF32 = bind5[float64]("poa_global temp_air wind_speed u0 u1", C.model(C.rm_solar_faiman_temperature)), bind5[float32]("poa_global temp_air wind_speed u0 u1", C.model(C.rm_solar_faiman_temperature_f32))
	// PvsystTemperature and PvsystTemperatureF32 call the corresponding Rust model.
	PvsystTemperature, PvsystTemperatureF32 = bind7[float64]("poa_global temp_air wind_speed u_c u_v module_efficiency alpha_absorption", C.model(C.rm_solar_pvsyst_temperature)), bind7[float32]("poa_global temp_air wind_speed u_c u_v module_efficiency alpha_absorption", C.model(C.rm_solar_pvsyst_temperature_f32))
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
