//go:build cgo

package solarcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_solar_capi.a -ldl -lpthread -lm
#include "ricemath_solar.h"
typedef void (*model)(void);
// Calls restore the model's exact prototype; C performs scalar argument conversions.
#define EXPAND(...) __VA_ARGS__
#define CALL(D,F,A) if (f32) { float y = 0; int32_t code = ((int32_t (*)(EXPAND F, float *, rm_solar_error_detail *))f)(EXPAND A, &y, detail); *out = y; return code; } return ((int32_t (*)(EXPAND D, double *, rm_solar_error_detail *))f)(EXPAND A, out, detail)
static int32_t evaluate(model f, int n, int f32, double *a, double *out, rm_solar_error_detail *detail) {
 switch (n) {
 case 1: CALL((double), (float), (a[0]));
 case 2: CALL((double, double), (float, float), (a[0], a[1]));
 case 3: CALL((double, double, double), (float, float, float), (a[0], a[1], a[2]));
 case 4: CALL((double, double, double, double), (float, float, float, float), (a[0], a[1], a[2], a[3]));
 case 5: CALL((double, double, double, double, double), (float, float, float, float, float), (a[0], a[1], a[2], a[3], a[4]));
 case 6: CALL((double, double, double, double, double, double), (float, float, float, float, float, float), (a[0], a[1], a[2], a[3], a[4], a[5]));
 case 7: CALL((double, double, double, double, double, double, double), (float, float, float, float, float, float, float), (a[0], a[1], a[2], a[3], a[4], a[5], a[6]));
 }
 return RM_SOLAR_UNKNOWN_ERROR;
}
*/
import "C"

import (
	"fmt"

	solar "github.com/ricemath/ricemath-solar-rust/go"
)

// call owns its output and error record for the duration of one C call.
func call[T, R any](f func(*T, *C.rm_solar_error_detail) C.int32_t, convert func(T) R) (R, error) {
	var out T
	var detail C.rm_solar_error_detail
	code := f(&out, &detail)
	return convert(out), statusError(code, &detail)
}

func statusError(code C.int32_t, detail *C.rm_solar_error_detail) error {
	if code == C.RM_SOLAR_OK {
		return nil
	}
	reason := C.GoString(&detail.reason[0])
	switch C.rm_solar_error_kind(code) {
	case C.RM_SOLAR_INVALID_INPUT:
		return &solar.InvalidInputError{Name: C.GoString(&detail.field[0]), Reason: reason}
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

func fromDouble(v C.double) float64 { return float64(v) }

// scalar keeps all C storage local; float32 arguments are rounded before crossing C.
func scalar[T solar.Float](f C.model, args ...T) (T, error) {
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
	return T(out), statusError(code, &detail)
}

// bind uses the pure-Go signature as a type witness; it never calls the prototype.
func bind[T solar.Float, F any](f C.model, prototype F) F {
	var result any
	switch any(prototype).(type) {
	case func(T) (T, error):
		result = func(a T) (T, error) { return scalar(f, a) }
	case func(T, T) (T, error):
		result = func(a T, b T) (T, error) { return scalar(f, a, b) }
	case func(T, T, T) (T, error):
		result = func(a T, b T, c T) (T, error) { return scalar(f, a, b, c) }
	case func(T, T, T, T) (T, error):
		result = func(a T, b T, c T, d T) (T, error) { return scalar(f, a, b, c, d) }
	case func(T, T, T, T, T) (T, error):
		result = func(a T, b T, c T, d T, e T) (T, error) { return scalar(f, a, b, c, d, e) }
	case func(T, T, T, T, T, T) (T, error):
		result = func(a T, b T, c T, d T, e T, f T) (T, error) { return scalar(f, a, b, c, d, e, f) }
	case func(T, T, T, T, T, T, T) (T, error):
		result = func(a T, b T, c T, d T, e T, f T, g T) (T, error) { return scalar(f, a, b, c, d, e, f, g) }
	}
	return result.(F)
}

// Numerical functions call the corresponding Rust models through C; F32 selects float32.
var (
	JulianDay = func(year int32, month uint32, day float64) (float64, error) {
		return call(func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
			return C.rm_solar_julian_day(C.int32_t(year), C.uint32_t(month), C.double(day), out, detail)
		}, fromDouble)
	}
	UnixToJulianDay = bind[float64](C.model(C.rm_solar_unix_to_julian_day), solar.UnixToJulianDay)
	SpaGeocentric   = func(jd float64, deltaT float64) (solar.Geocentric, error) {
		return call(func(out *C.rm_solar_geocentric, detail *C.rm_solar_error_detail) C.int32_t {
			return C.rm_solar_spa_geocentric(C.double(jd), C.double(deltaT), out, detail)
		}, func(v C.rm_solar_geocentric) solar.Geocentric {
			return solar.Geocentric{HeliocentricLongitude: float64(v.heliocentric_longitude), HeliocentricLatitude: float64(v.heliocentric_latitude), RadiusVector: float64(v.radius_vector), NutationLongitude: float64(v.nutation_longitude), NutationObliquity: float64(v.nutation_obliquity), TrueObliquity: float64(v.true_obliquity), ApparentLongitude: float64(v.apparent_longitude), ApparentSiderealTime: float64(v.apparent_sidereal_time), RightAscension: float64(v.right_ascension), Declination: float64(v.declination), EquationOfTime: float64(v.equation_of_time)}
		})
	}
	SpaTopocentric = func(geocentric *solar.Geocentric, site *solar.Site) (solar.Topocentric, error) {
		return call(func(out *C.rm_solar_topocentric, detail *C.rm_solar_error_detail) C.int32_t {
			return C.rm_solar_spa_topocentric(cGeocentric(geocentric), cSite(site), out, detail)
		}, func(v C.rm_solar_topocentric) solar.Topocentric {
			return solar.Topocentric{HourAngle: float64(v.hour_angle), RightAscension: float64(v.right_ascension), Declination: float64(v.declination), ElevationUncorrected: float64(v.elevation_uncorrected), Elevation: float64(v.elevation), Zenith: float64(v.zenith), Azimuth: float64(v.azimuth)}
		})
	}
	Position = func(jd float64, deltaT float64, site *solar.Site) (solar.Topocentric, error) {
		return call(func(out *C.rm_solar_topocentric, detail *C.rm_solar_error_detail) C.int32_t {
			return C.rm_solar_solar_position(C.double(jd), C.double(deltaT), cSite(site), out, detail)
		}, func(v C.rm_solar_topocentric) solar.Topocentric {
			return solar.Topocentric{HourAngle: float64(v.hour_angle), RightAscension: float64(v.right_ascension), Declination: float64(v.declination), ElevationUncorrected: float64(v.elevation_uncorrected), Elevation: float64(v.elevation), Zenith: float64(v.zenith), Azimuth: float64(v.azimuth)}
		})
	}
	CosAngleOfIncidence           = bind[float64](C.model(C.rm_solar_cos_angle_of_incidence), solar.CosAngleOfIncidence[float64])
	CosAngleOfIncidenceF32        = bind[float32](C.model(C.rm_solar_cos_angle_of_incidence_f32), solar.CosAngleOfIncidence[float32])
	RelativeAirMass               = bind[float64](C.model(C.rm_solar_relative_air_mass), solar.RelativeAirMass[float64])
	RelativeAirMassF32            = bind[float32](C.model(C.rm_solar_relative_air_mass_f32), solar.RelativeAirMass[float32])
	AbsoluteAirMass               = bind[float64](C.model(C.rm_solar_absolute_air_mass), solar.AbsoluteAirMass[float64])
	AbsoluteAirMassF32            = bind[float32](C.model(C.rm_solar_absolute_air_mass_f32), solar.AbsoluteAirMass[float32])
	ExtraterrestrialIrradiance    = bind[float64](C.model(C.rm_solar_extraterrestrial_irradiance), solar.ExtraterrestrialIrradiance[float64])
	ExtraterrestrialIrradianceF32 = bind[float32](C.model(C.rm_solar_extraterrestrial_irradiance_f32), solar.ExtraterrestrialIrradiance[float32])
	HaurwitzGhi                   = bind[float64](C.model(C.rm_solar_haurwitz_ghi), solar.HaurwitzGhi[float64])
	HaurwitzGhiF32                = bind[float32](C.model(C.rm_solar_haurwitz_ghi_f32), solar.HaurwitzGhi[float32])
	ClearnessIndex                = bind[float64](C.model(C.rm_solar_clearness_index), solar.ClearnessIndex[float64])
	ClearnessIndexF32             = bind[float32](C.model(C.rm_solar_clearness_index_f32), solar.ClearnessIndex[float32])
	ErbsDiffuseFraction           = bind[float64](C.model(C.rm_solar_erbs_diffuse_fraction), solar.ErbsDiffuseFraction[float64])
	ErbsDiffuseFractionF32        = bind[float32](C.model(C.rm_solar_erbs_diffuse_fraction_f32), solar.ErbsDiffuseFraction[float32])
	IsotropicSkyDiffuse           = bind[float64](C.model(C.rm_solar_isotropic_sky_diffuse), solar.IsotropicSkyDiffuse[float64])
	IsotropicSkyDiffuseF32        = bind[float32](C.model(C.rm_solar_isotropic_sky_diffuse_f32), solar.IsotropicSkyDiffuse[float32])
	GroundDiffuse                 = bind[float64](C.model(C.rm_solar_ground_diffuse), solar.GroundDiffuse[float64])
	GroundDiffuseF32              = bind[float32](C.model(C.rm_solar_ground_diffuse_f32), solar.GroundDiffuse[float32])
	BeamComponent                 = bind[float64](C.model(C.rm_solar_beam_component), solar.BeamComponent[float64])
	BeamComponentF32              = bind[float32](C.model(C.rm_solar_beam_component_f32), solar.BeamComponent[float32])
	HayDaviesSkyDiffuse           = bind[float64](C.model(C.rm_solar_hay_davies_sky_diffuse), solar.HayDaviesSkyDiffuse[float64])
	HayDaviesSkyDiffuseF32        = bind[float32](C.model(C.rm_solar_hay_davies_sky_diffuse_f32), solar.HayDaviesSkyDiffuse[float32])
	AshraeIam                     = bind[float64](C.model(C.rm_solar_ashrae_iam), solar.AshraeIam[float64])
	AshraeIamF32                  = bind[float32](C.model(C.rm_solar_ashrae_iam_f32), solar.AshraeIam[float32])
	MartinRuizIam                 = bind[float64](C.model(C.rm_solar_martin_ruiz_iam), solar.MartinRuizIam[float64])
	MartinRuizIamF32              = bind[float32](C.model(C.rm_solar_martin_ruiz_iam_f32), solar.MartinRuizIam[float32])
	PhysicalIam                   = bind[float64](C.model(C.rm_solar_physical_iam), solar.PhysicalIam[float64])
	PhysicalIamF32                = bind[float32](C.model(C.rm_solar_physical_iam_f32), solar.PhysicalIam[float32])
	SandiaModuleTemperature       = bind[float64](C.model(C.rm_solar_sandia_module_temperature), solar.SandiaModuleTemperature[float64])
	SandiaModuleTemperatureF32    = bind[float32](C.model(C.rm_solar_sandia_module_temperature_f32), solar.SandiaModuleTemperature[float32])
	SandiaCellTemperature         = bind[float64](C.model(C.rm_solar_sandia_cell_temperature), solar.SandiaCellTemperature[float64])
	SandiaCellTemperatureF32      = bind[float32](C.model(C.rm_solar_sandia_cell_temperature_f32), solar.SandiaCellTemperature[float32])
	FaimanTemperature             = bind[float64](C.model(C.rm_solar_faiman_temperature), solar.FaimanTemperature[float64])
	FaimanTemperatureF32          = bind[float32](C.model(C.rm_solar_faiman_temperature_f32), solar.FaimanTemperature[float32])
	PvsystTemperature             = bind[float64](C.model(C.rm_solar_pvsyst_temperature), solar.PvsystTemperature[float64])
	PvsystTemperatureF32          = bind[float32](C.model(C.rm_solar_pvsyst_temperature_f32), solar.PvsystTemperature[float32])
	IneichenPerez                 = func(zenith float64, airMass float64, linkeTurbidity float64, altitude float64, dniExtra float64) (solar.Components[float64], error) {
		return call(func(out *C.rm_solar_components, detail *C.rm_solar_error_detail) C.int32_t {
			return C.rm_solar_ineichen_perez(C.double(zenith), C.double(airMass), C.double(linkeTurbidity), C.double(altitude), C.double(dniExtra), out, detail)
		}, func(v C.rm_solar_components) solar.Components[float64] {
			return solar.Components[float64]{Ghi: float64(v.ghi), Dni: float64(v.dni), Dhi: float64(v.dhi)}
		})
	}
	IneichenPerezF32 = func(zenith float32, airMass float32, linkeTurbidity float32, altitude float32, dniExtra float32) (solar.Components[float32], error) {
		return call(func(out *C.rm_solar_components_f32, detail *C.rm_solar_error_detail) C.int32_t {
			return C.rm_solar_ineichen_perez_f32(C.float(zenith), C.float(airMass), C.float(linkeTurbidity), C.float(altitude), C.float(dniExtra), out, detail)
		}, func(v C.rm_solar_components_f32) solar.Components[float32] {
			return solar.Components[float32]{Ghi: float32(v.ghi), Dni: float32(v.dni), Dhi: float32(v.dhi)}
		})
	}
	Erbs = func(ghi float64, zenith float64, dniExtra float64) (solar.Components[float64], error) {
		return call(func(out *C.rm_solar_components, detail *C.rm_solar_error_detail) C.int32_t {
			return C.rm_solar_erbs(C.double(ghi), C.double(zenith), C.double(dniExtra), out, detail)
		}, func(v C.rm_solar_components) solar.Components[float64] {
			return solar.Components[float64]{Ghi: float64(v.ghi), Dni: float64(v.dni), Dhi: float64(v.dhi)}
		})
	}
	ErbsF32 = func(ghi float32, zenith float32, dniExtra float32) (solar.Components[float32], error) {
		return call(func(out *C.rm_solar_components_f32, detail *C.rm_solar_error_detail) C.int32_t {
			return C.rm_solar_erbs_f32(C.float(ghi), C.float(zenith), C.float(dniExtra), out, detail)
		}, func(v C.rm_solar_components_f32) solar.Components[float32] {
			return solar.Components[float32]{Ghi: float32(v.ghi), Dni: float32(v.dni), Dhi: float32(v.dhi)}
		})
	}
)
