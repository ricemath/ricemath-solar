//go:build cgo

package solarcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_solar_capi.a -ldl -lpthread -lm
#include "ricemath_solar.h"
*/
import "C"

import (
	"fmt"
	"strings"

	solar "github.com/ricemath/ricemath-solar-rust/go"
)

// call owns its output and error record for the duration of one C call.
func call[T any](names string, f func(*T, *C.rm_solar_error_detail) C.int32_t) (T, error) {
	var out T
	var detail C.rm_solar_error_detail
	code := f(&out, &detail)
	return out, statusError(code, &detail, names)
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

// JulianDay calls the Rust implementation of solar.JulianDay through C.
func JulianDay(year int32, month uint32, day float64) (float64, error) {
	y, err := call("year month day", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_julian_day(C.int32_t(year), C.uint32_t(month), C.double(day), out, detail)
	})
	return float64(y), err
}

// UnixToJulianDay calls the Rust implementation of solar.UnixToJulianDay through C.
func UnixToJulianDay(seconds float64) (float64, error) {
	y, err := call("seconds", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_unix_to_julian_day(C.double(seconds), out, detail)
	})
	return float64(y), err
}

// SpaGeocentric calls the Rust implementation of solar.SpaGeocentric through C.
func SpaGeocentric(jd float64, deltaT float64) (solar.Geocentric, error) {
	y, err := call("jd delta_t", func(out *C.rm_solar_geocentric, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_spa_geocentric(C.double(jd), C.double(deltaT), out, detail)
	})
	return fromGeocentric(y), err
}

// SpaTopocentric calls the Rust implementation of solar.SpaTopocentric through C.
func SpaTopocentric(geocentric *solar.Geocentric, site *solar.Site) (solar.Topocentric, error) {
	y, err := call("geocentric site", func(out *C.rm_solar_topocentric, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_spa_topocentric(cGeocentric(geocentric), cSite(site), out, detail)
	})
	return fromTopocentric(y), err
}

// Position calls the Rust implementation of solar.Position through C.
func Position(jd float64, deltaT float64, site *solar.Site) (solar.Topocentric, error) {
	y, err := call("jd delta_t site", func(out *C.rm_solar_topocentric, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_solar_position(C.double(jd), C.double(deltaT), cSite(site), out, detail)
	})
	return fromTopocentric(y), err
}

// CosAngleOfIncidence calls the Rust implementation of solar.CosAngleOfIncidence through C.
func CosAngleOfIncidence(surfaceTilt float64, surfaceAzimuth float64, solarZenith float64, solarAzimuth float64) (float64, error) {
	y, err := call("surface_tilt surface_azimuth solar_zenith solar_azimuth", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_cos_angle_of_incidence(C.double(surfaceTilt), C.double(surfaceAzimuth), C.double(solarZenith), C.double(solarAzimuth), out, detail)
	})
	return float64(y), err
}

// CosAngleOfIncidenceF32 calls the Rust implementation of solar.CosAngleOfIncidence through C.
func CosAngleOfIncidenceF32(surfaceTilt float32, surfaceAzimuth float32, solarZenith float32, solarAzimuth float32) (float32, error) {
	y, err := call("surface_tilt surface_azimuth solar_zenith solar_azimuth", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_cos_angle_of_incidence_f32(C.float(surfaceTilt), C.float(surfaceAzimuth), C.float(solarZenith), C.float(solarAzimuth), out, detail)
	})
	return float32(y), err
}

// RelativeAirMass calls the Rust implementation of solar.RelativeAirMass through C.
func RelativeAirMass(zenith float64) (float64, error) {
	y, err := call("zenith", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_relative_air_mass(C.double(zenith), out, detail)
	})
	return float64(y), err
}

// RelativeAirMassF32 calls the Rust implementation of solar.RelativeAirMass through C.
func RelativeAirMassF32(zenith float32) (float32, error) {
	y, err := call("zenith", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_relative_air_mass_f32(C.float(zenith), out, detail)
	})
	return float32(y), err
}

// AbsoluteAirMass calls the Rust implementation of solar.AbsoluteAirMass through C.
func AbsoluteAirMass(relativeAirMass float64, pressure float64) (float64, error) {
	y, err := call("relative_air_mass pressure", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_absolute_air_mass(C.double(relativeAirMass), C.double(pressure), out, detail)
	})
	return float64(y), err
}

// AbsoluteAirMassF32 calls the Rust implementation of solar.AbsoluteAirMass through C.
func AbsoluteAirMassF32(relativeAirMass float32, pressure float32) (float32, error) {
	y, err := call("relative_air_mass pressure", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_absolute_air_mass_f32(C.float(relativeAirMass), C.float(pressure), out, detail)
	})
	return float32(y), err
}

// ExtraterrestrialIrradiance calls the Rust implementation of solar.ExtraterrestrialIrradiance through C.
func ExtraterrestrialIrradiance(dayOfYear float64, solarConstant float64) (float64, error) {
	y, err := call("day_of_year solar_constant", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_extraterrestrial_irradiance(C.double(dayOfYear), C.double(solarConstant), out, detail)
	})
	return float64(y), err
}

// ExtraterrestrialIrradianceF32 calls the Rust implementation of solar.ExtraterrestrialIrradiance through C.
func ExtraterrestrialIrradianceF32(dayOfYear float32, solarConstant float32) (float32, error) {
	y, err := call("day_of_year solar_constant", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_extraterrestrial_irradiance_f32(C.float(dayOfYear), C.float(solarConstant), out, detail)
	})
	return float32(y), err
}

// HaurwitzGhi calls the Rust implementation of solar.HaurwitzGhi through C.
func HaurwitzGhi(zenith float64) (float64, error) {
	y, err := call("zenith", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_haurwitz_ghi(C.double(zenith), out, detail)
	})
	return float64(y), err
}

// HaurwitzGhiF32 calls the Rust implementation of solar.HaurwitzGhi through C.
func HaurwitzGhiF32(zenith float32) (float32, error) {
	y, err := call("zenith", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_haurwitz_ghi_f32(C.float(zenith), out, detail)
	})
	return float32(y), err
}

// IneichenPerez calls the Rust implementation of solar.IneichenPerez through C.
func IneichenPerez(zenith float64, airMass float64, linkeTurbidity float64, altitude float64, dniExtra float64) (solar.Components[float64], error) {
	y, err := call("zenith air_mass linke_turbidity altitude dni_extra", func(out *C.rm_solar_components, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_ineichen_perez(C.double(zenith), C.double(airMass), C.double(linkeTurbidity), C.double(altitude), C.double(dniExtra), out, detail)
	})
	return fromComponents(y), err
}

// IneichenPerezF32 calls the Rust implementation of solar.IneichenPerez through C.
func IneichenPerezF32(zenith float32, airMass float32, linkeTurbidity float32, altitude float32, dniExtra float32) (solar.Components[float32], error) {
	y, err := call("zenith air_mass linke_turbidity altitude dni_extra", func(out *C.rm_solar_components_f32, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_ineichen_perez_f32(C.float(zenith), C.float(airMass), C.float(linkeTurbidity), C.float(altitude), C.float(dniExtra), out, detail)
	})
	return fromComponentsF32(y), err
}

// ClearnessIndex calls the Rust implementation of solar.ClearnessIndex through C.
func ClearnessIndex(ghi float64, zenith float64, dniExtra float64) (float64, error) {
	y, err := call("ghi zenith dni_extra", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_clearness_index(C.double(ghi), C.double(zenith), C.double(dniExtra), out, detail)
	})
	return float64(y), err
}

// ClearnessIndexF32 calls the Rust implementation of solar.ClearnessIndex through C.
func ClearnessIndexF32(ghi float32, zenith float32, dniExtra float32) (float32, error) {
	y, err := call("ghi zenith dni_extra", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_clearness_index_f32(C.float(ghi), C.float(zenith), C.float(dniExtra), out, detail)
	})
	return float32(y), err
}

// ErbsDiffuseFraction calls the Rust implementation of solar.ErbsDiffuseFraction through C.
func ErbsDiffuseFraction(clearnessIndex float64) (float64, error) {
	y, err := call("clearness_index", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_erbs_diffuse_fraction(C.double(clearnessIndex), out, detail)
	})
	return float64(y), err
}

// ErbsDiffuseFractionF32 calls the Rust implementation of solar.ErbsDiffuseFraction through C.
func ErbsDiffuseFractionF32(clearnessIndex float32) (float32, error) {
	y, err := call("clearness_index", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_erbs_diffuse_fraction_f32(C.float(clearnessIndex), out, detail)
	})
	return float32(y), err
}

// Erbs calls the Rust implementation of solar.Erbs through C.
func Erbs(ghi float64, zenith float64, dniExtra float64) (solar.Components[float64], error) {
	y, err := call("ghi zenith dni_extra", func(out *C.rm_solar_components, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_erbs(C.double(ghi), C.double(zenith), C.double(dniExtra), out, detail)
	})
	return fromComponents(y), err
}

// ErbsF32 calls the Rust implementation of solar.Erbs through C.
func ErbsF32(ghi float32, zenith float32, dniExtra float32) (solar.Components[float32], error) {
	y, err := call("ghi zenith dni_extra", func(out *C.rm_solar_components_f32, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_erbs_f32(C.float(ghi), C.float(zenith), C.float(dniExtra), out, detail)
	})
	return fromComponentsF32(y), err
}

// IsotropicSkyDiffuse calls the Rust implementation of solar.IsotropicSkyDiffuse through C.
func IsotropicSkyDiffuse(surfaceTilt float64, dhi float64) (float64, error) {
	y, err := call("surface_tilt dhi", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_isotropic_sky_diffuse(C.double(surfaceTilt), C.double(dhi), out, detail)
	})
	return float64(y), err
}

// IsotropicSkyDiffuseF32 calls the Rust implementation of solar.IsotropicSkyDiffuse through C.
func IsotropicSkyDiffuseF32(surfaceTilt float32, dhi float32) (float32, error) {
	y, err := call("surface_tilt dhi", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_isotropic_sky_diffuse_f32(C.float(surfaceTilt), C.float(dhi), out, detail)
	})
	return float32(y), err
}

// GroundDiffuse calls the Rust implementation of solar.GroundDiffuse through C.
func GroundDiffuse(surfaceTilt float64, ghi float64, albedo float64) (float64, error) {
	y, err := call("surface_tilt ghi albedo", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_ground_diffuse(C.double(surfaceTilt), C.double(ghi), C.double(albedo), out, detail)
	})
	return float64(y), err
}

// GroundDiffuseF32 calls the Rust implementation of solar.GroundDiffuse through C.
func GroundDiffuseF32(surfaceTilt float32, ghi float32, albedo float32) (float32, error) {
	y, err := call("surface_tilt ghi albedo", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_ground_diffuse_f32(C.float(surfaceTilt), C.float(ghi), C.float(albedo), out, detail)
	})
	return float32(y), err
}

// BeamComponent calls the Rust implementation of solar.BeamComponent through C.
func BeamComponent(surfaceTilt float64, surfaceAzimuth float64, solarZenith float64, solarAzimuth float64, dni float64) (float64, error) {
	y, err := call("surface_tilt surface_azimuth solar_zenith solar_azimuth dni", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_beam_component(C.double(surfaceTilt), C.double(surfaceAzimuth), C.double(solarZenith), C.double(solarAzimuth), C.double(dni), out, detail)
	})
	return float64(y), err
}

// BeamComponentF32 calls the Rust implementation of solar.BeamComponent through C.
func BeamComponentF32(surfaceTilt float32, surfaceAzimuth float32, solarZenith float32, solarAzimuth float32, dni float32) (float32, error) {
	y, err := call("surface_tilt surface_azimuth solar_zenith solar_azimuth dni", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_beam_component_f32(C.float(surfaceTilt), C.float(surfaceAzimuth), C.float(solarZenith), C.float(solarAzimuth), C.float(dni), out, detail)
	})
	return float32(y), err
}

// HayDaviesSkyDiffuse calls the Rust implementation of solar.HayDaviesSkyDiffuse through C.
func HayDaviesSkyDiffuse(surfaceTilt float64, surfaceAzimuth float64, solarZenith float64, solarAzimuth float64, dni float64, dhi float64, dniExtra float64) (float64, error) {
	y, err := call("surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_hay_davies_sky_diffuse(C.double(surfaceTilt), C.double(surfaceAzimuth), C.double(solarZenith), C.double(solarAzimuth), C.double(dni), C.double(dhi), C.double(dniExtra), out, detail)
	})
	return float64(y), err
}

// HayDaviesSkyDiffuseF32 calls the Rust implementation of solar.HayDaviesSkyDiffuse through C.
func HayDaviesSkyDiffuseF32(surfaceTilt float32, surfaceAzimuth float32, solarZenith float32, solarAzimuth float32, dni float32, dhi float32, dniExtra float32) (float32, error) {
	y, err := call("surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_hay_davies_sky_diffuse_f32(C.float(surfaceTilt), C.float(surfaceAzimuth), C.float(solarZenith), C.float(solarAzimuth), C.float(dni), C.float(dhi), C.float(dniExtra), out, detail)
	})
	return float32(y), err
}

// AshraeIam calls the Rust implementation of solar.AshraeIam through C.
func AshraeIam(aoi float64, b0 float64) (float64, error) {
	y, err := call("aoi b0", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_ashrae_iam(C.double(aoi), C.double(b0), out, detail)
	})
	return float64(y), err
}

// AshraeIamF32 calls the Rust implementation of solar.AshraeIam through C.
func AshraeIamF32(aoi float32, b0 float32) (float32, error) {
	y, err := call("aoi b0", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_ashrae_iam_f32(C.float(aoi), C.float(b0), out, detail)
	})
	return float32(y), err
}

// MartinRuizIam calls the Rust implementation of solar.MartinRuizIam through C.
func MartinRuizIam(aoi float64, aR float64) (float64, error) {
	y, err := call("aoi a_r", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_martin_ruiz_iam(C.double(aoi), C.double(aR), out, detail)
	})
	return float64(y), err
}

// MartinRuizIamF32 calls the Rust implementation of solar.MartinRuizIam through C.
func MartinRuizIamF32(aoi float32, aR float32) (float32, error) {
	y, err := call("aoi a_r", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_martin_ruiz_iam_f32(C.float(aoi), C.float(aR), out, detail)
	})
	return float32(y), err
}

// PhysicalIam calls the Rust implementation of solar.PhysicalIam through C.
func PhysicalIam(aoi float64, n float64, extinction float64, thickness float64) (float64, error) {
	y, err := call("aoi n extinction thickness", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_physical_iam(C.double(aoi), C.double(n), C.double(extinction), C.double(thickness), out, detail)
	})
	return float64(y), err
}

// PhysicalIamF32 calls the Rust implementation of solar.PhysicalIam through C.
func PhysicalIamF32(aoi float32, n float32, extinction float32, thickness float32) (float32, error) {
	y, err := call("aoi n extinction thickness", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_physical_iam_f32(C.float(aoi), C.float(n), C.float(extinction), C.float(thickness), out, detail)
	})
	return float32(y), err
}

// SandiaModuleTemperature calls the Rust implementation of solar.SandiaModuleTemperature through C.
func SandiaModuleTemperature(poaGlobal float64, tempAir float64, windSpeed float64, a float64, b float64) (float64, error) {
	y, err := call("poa_global temp_air wind_speed a b", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_sandia_module_temperature(C.double(poaGlobal), C.double(tempAir), C.double(windSpeed), C.double(a), C.double(b), out, detail)
	})
	return float64(y), err
}

// SandiaModuleTemperatureF32 calls the Rust implementation of solar.SandiaModuleTemperature through C.
func SandiaModuleTemperatureF32(poaGlobal float32, tempAir float32, windSpeed float32, a float32, b float32) (float32, error) {
	y, err := call("poa_global temp_air wind_speed a b", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_sandia_module_temperature_f32(C.float(poaGlobal), C.float(tempAir), C.float(windSpeed), C.float(a), C.float(b), out, detail)
	})
	return float32(y), err
}

// SandiaCellTemperature calls the Rust implementation of solar.SandiaCellTemperature through C.
func SandiaCellTemperature(poaGlobal float64, tempAir float64, windSpeed float64, a float64, b float64, deltaT float64) (float64, error) {
	y, err := call("poa_global temp_air wind_speed a b delta_t", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_sandia_cell_temperature(C.double(poaGlobal), C.double(tempAir), C.double(windSpeed), C.double(a), C.double(b), C.double(deltaT), out, detail)
	})
	return float64(y), err
}

// SandiaCellTemperatureF32 calls the Rust implementation of solar.SandiaCellTemperature through C.
func SandiaCellTemperatureF32(poaGlobal float32, tempAir float32, windSpeed float32, a float32, b float32, deltaT float32) (float32, error) {
	y, err := call("poa_global temp_air wind_speed a b delta_t", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_sandia_cell_temperature_f32(C.float(poaGlobal), C.float(tempAir), C.float(windSpeed), C.float(a), C.float(b), C.float(deltaT), out, detail)
	})
	return float32(y), err
}

// FaimanTemperature calls the Rust implementation of solar.FaimanTemperature through C.
func FaimanTemperature(poaGlobal float64, tempAir float64, windSpeed float64, u0 float64, u1 float64) (float64, error) {
	y, err := call("poa_global temp_air wind_speed u0 u1", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_faiman_temperature(C.double(poaGlobal), C.double(tempAir), C.double(windSpeed), C.double(u0), C.double(u1), out, detail)
	})
	return float64(y), err
}

// FaimanTemperatureF32 calls the Rust implementation of solar.FaimanTemperature through C.
func FaimanTemperatureF32(poaGlobal float32, tempAir float32, windSpeed float32, u0 float32, u1 float32) (float32, error) {
	y, err := call("poa_global temp_air wind_speed u0 u1", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_faiman_temperature_f32(C.float(poaGlobal), C.float(tempAir), C.float(windSpeed), C.float(u0), C.float(u1), out, detail)
	})
	return float32(y), err
}

// PvsystTemperature calls the Rust implementation of solar.PvsystTemperature through C.
func PvsystTemperature(poaGlobal float64, tempAir float64, windSpeed float64, uC float64, uV float64, moduleEfficiency float64, alphaAbsorption float64) (float64, error) {
	y, err := call("poa_global temp_air wind_speed u_c u_v module_efficiency alpha_absorption", func(out *C.double, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_pvsyst_temperature(C.double(poaGlobal), C.double(tempAir), C.double(windSpeed), C.double(uC), C.double(uV), C.double(moduleEfficiency), C.double(alphaAbsorption), out, detail)
	})
	return float64(y), err
}

// PvsystTemperatureF32 calls the Rust implementation of solar.PvsystTemperature through C.
func PvsystTemperatureF32(poaGlobal float32, tempAir float32, windSpeed float32, uC float32, uV float32, moduleEfficiency float32, alphaAbsorption float32) (float32, error) {
	y, err := call("poa_global temp_air wind_speed u_c u_v module_efficiency alpha_absorption", func(out *C.float, detail *C.rm_solar_error_detail) C.int32_t {
		return C.rm_solar_pvsyst_temperature_f32(C.float(poaGlobal), C.float(tempAir), C.float(windSpeed), C.float(uC), C.float(uV), C.float(moduleEfficiency), C.float(alphaAbsorption), out, detail)
	})
	return float32(y), err
}
