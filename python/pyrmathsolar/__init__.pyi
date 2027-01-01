from collections.abc import Sequence
from dataclasses import dataclass
from fractions import Fraction
from typing import Protocol, TypeVar, overload

from ._errors import ErrorKind as ErrorKind
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import SolarError as SolarError
from ._errors import UnknownError as UnknownError
from ._native import LibraryNotFoundError as LibraryNotFoundError

class UncertainScalar(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_U = TypeVar("_U", bound=UncertainScalar)

class NearLimitWarning(UserWarning): ...

__version__: str

@dataclass(frozen=True)
class UncertainAnalyticPosition:
    unavailable: dict[str, str]

@dataclass(frozen=True)
class UncertainComponents:
    unavailable: dict[str, str]

@dataclass(frozen=True)
class UncertainGeocentric:
    unavailable: dict[str, str]

@dataclass(frozen=True)
class UncertainSunTimes:
    unavailable: dict[str, str]

@dataclass(frozen=True)
class UncertainTopocentric:
    unavailable: dict[str, str]

@dataclass(frozen=True)
class UncertainTrackerSurface:
    unavailable: dict[str, str]

@dataclass(frozen=True)
class Components:
    ghi: float
    dni: float
    dhi: float

@dataclass(frozen=True)
class DesotoParameters:
    il: float
    i0: float
    a: float
    rs: float
    rsh: float

@dataclass(frozen=True)
class MaxPowerPoint:
    v_mp: float
    i_mp: float
    p_mp: float
    i_sc: float
    v_oc: float
    fill_factor: float

@dataclass(frozen=True)
class PerezComponents:
    isotropic: float
    circumsolar: float
    horizon: float

@dataclass(frozen=True)
class TrackerSurface:
    surface_tilt: float
    surface_azimuth: float

@overload
def cos_angle_of_incidence(  # pyright: ignore[reportOverlappingOverload]
    surface_tilt: float, surface_azimuth: float, solar_zenith: float, solar_azimuth: float
) -> float: ...
@overload
def cos_angle_of_incidence(
    surface_tilt: float | _U,
    surface_azimuth: float | _U,
    solar_zenith: float | _U,
    solar_azimuth: float | _U,
) -> _U: ...
def cos_angle_of_incidence_f32(
    surface_tilt: float, surface_azimuth: float, solar_zenith: float, solar_azimuth: float
) -> float: ...
@overload
def relative_air_mass(zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def relative_air_mass(zenith: float | _U) -> _U: ...
def relative_air_mass_f32(zenith: float) -> float: ...
@overload
def absolute_air_mass(relative_air_mass: float, pressure: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def absolute_air_mass(relative_air_mass: float | _U, pressure: float | _U) -> _U: ...
def absolute_air_mass_f32(relative_air_mass: float, pressure: float) -> float: ...
@overload
def extraterrestrial_irradiance(day_of_year: float, solar_constant: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def extraterrestrial_irradiance(day_of_year: float | _U, solar_constant: float | _U) -> _U: ...
def extraterrestrial_irradiance_f32(day_of_year: float, solar_constant: float) -> float: ...
@overload
def haurwitz_ghi(zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def haurwitz_ghi(zenith: float | _U) -> _U: ...
def haurwitz_ghi_f32(zenith: float) -> float: ...
@overload
def ineichen_perez(  # pyright: ignore[reportOverlappingOverload]
    zenith: float, air_mass: float, linke_turbidity: float, altitude: float, dni_extra: float
) -> Components: ...
@overload
def ineichen_perez(
    zenith: float | _U,
    air_mass: float | _U,
    linke_turbidity: float | _U,
    altitude: float | _U,
    dni_extra: float | _U,
) -> UncertainComponents: ...
def ineichen_perez_f32(
    zenith: float, air_mass: float, linke_turbidity: float, altitude: float, dni_extra: float
) -> Components: ...
@overload
def clearness_index(ghi: float, zenith: float, dni_extra: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def clearness_index(ghi: float | _U, zenith: float | _U, dni_extra: float | _U) -> _U: ...
def clearness_index_f32(ghi: float, zenith: float, dni_extra: float) -> float: ...
@overload
def erbs_diffuse_fraction(clearness_index: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def erbs_diffuse_fraction(clearness_index: float | _U) -> _U: ...
def erbs_diffuse_fraction_f32(clearness_index: float) -> float: ...
def airmass_kasten1966(zenith: float) -> float: ...
def airmass_kasten1966_f32(zenith: float) -> float: ...
def disc_kn(kt: float, airmass: float) -> float: ...
def disc_kn_f32(kt: float, airmass: float) -> float: ...
def disc(ghi: float, zenith: float, i0_normal: float, airmass_absolute: float) -> float: ...
def disc_f32(ghi: float, zenith: float, i0_normal: float, airmass_absolute: float) -> float: ...
@overload
def erbs(ghi: float, zenith: float, dni_extra: float) -> Components: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def erbs(ghi: float | _U, zenith: float | _U, dni_extra: float | _U) -> UncertainComponents: ...
def erbs_f32(ghi: float, zenith: float, dni_extra: float) -> Components: ...
@overload
def sandia_module_temperature(  # pyright: ignore[reportOverlappingOverload]
    poa_global: float, temp_air: float, wind_speed: float, a: float, b: float
) -> float: ...
@overload
def sandia_module_temperature(
    poa_global: float | _U,
    temp_air: float | _U,
    wind_speed: float | _U,
    a: float | _U,
    b: float | _U,
) -> _U: ...
def sandia_module_temperature_f32(
    poa_global: float, temp_air: float, wind_speed: float, a: float, b: float
) -> float: ...
@overload
def sandia_cell_temperature(  # pyright: ignore[reportOverlappingOverload]
    poa_global: float, temp_air: float, wind_speed: float, a: float, b: float, delta_t: float
) -> float: ...
@overload
def sandia_cell_temperature(
    poa_global: float | _U,
    temp_air: float | _U,
    wind_speed: float | _U,
    a: float | _U,
    b: float | _U,
    delta_t: float | _U,
) -> _U: ...
def sandia_cell_temperature_f32(
    poa_global: float, temp_air: float, wind_speed: float, a: float, b: float, delta_t: float
) -> float: ...
@overload
def faiman_temperature(  # pyright: ignore[reportOverlappingOverload]
    poa_global: float, temp_air: float, wind_speed: float, u0: float, u1: float
) -> float: ...
@overload
def faiman_temperature(
    poa_global: float | _U,
    temp_air: float | _U,
    wind_speed: float | _U,
    u0: float | _U,
    u1: float | _U,
) -> _U: ...
def faiman_temperature_f32(
    poa_global: float, temp_air: float, wind_speed: float, u0: float, u1: float
) -> float: ...
@overload
def pvsyst_temperature(  # pyright: ignore[reportOverlappingOverload]
    poa_global: float,
    temp_air: float,
    wind_speed: float,
    u_c: float,
    u_v: float,
    module_efficiency: float,
    alpha_absorption: float,
) -> float: ...
@overload
def pvsyst_temperature(
    poa_global: float | _U,
    temp_air: float | _U,
    wind_speed: float | _U,
    u_c: float | _U,
    u_v: float | _U,
    module_efficiency: float | _U,
    alpha_absorption: float | _U,
) -> _U: ...
def pvsyst_temperature_f32(
    poa_global: float,
    temp_air: float,
    wind_speed: float,
    u_c: float,
    u_v: float,
    module_efficiency: float,
    alpha_absorption: float,
) -> float: ...
@overload
def ross_temperature(poa_global: float, temp_air: float, noct: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def ross_temperature(poa_global: float | _U, temp_air: float | _U, noct: float | _U) -> _U: ...
def ross_temperature_f32(poa_global: float, temp_air: float, noct: float) -> float: ...
@overload
def noct_simple_temperature(  # pyright: ignore[reportOverlappingOverload]
    poa_global: float,
    temp_air: float,
    noct: float,
    module_efficiency: float,
    transmittance_absorptance: float,
) -> float: ...
@overload
def noct_simple_temperature(
    poa_global: float | _U,
    temp_air: float | _U,
    noct: float | _U,
    module_efficiency: float | _U,
    transmittance_absorptance: float | _U,
) -> _U: ...
def noct_simple_temperature_f32(
    poa_global: float,
    temp_air: float,
    noct: float,
    module_efficiency: float,
    transmittance_absorptance: float,
) -> float: ...
@overload
def generic_linear_temperature(  # pyright: ignore[reportOverlappingOverload]
    poa_global: float,
    temp_air: float,
    wind_speed: float,
    u_const: float,
    du_wind: float,
    module_efficiency: float,
    absorptance: float,
) -> float: ...
@overload
def generic_linear_temperature(
    poa_global: float | _U,
    temp_air: float | _U,
    wind_speed: float | _U,
    u_const: float | _U,
    du_wind: float | _U,
    module_efficiency: float | _U,
    absorptance: float | _U,
) -> _U: ...
def generic_linear_temperature_f32(
    poa_global: float,
    temp_air: float,
    wind_speed: float,
    u_const: float,
    du_wind: float,
    module_efficiency: float,
    absorptance: float,
) -> float: ...
@overload
def boland_diffuse_fraction(clearness_index: float, a: float, b: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def boland_diffuse_fraction(clearness_index: float | _U, a: float | _U, b: float | _U) -> _U: ...
def boland_diffuse_fraction_f32(clearness_index: float, a: float, b: float) -> float: ...
@overload
def boland(ghi: float, zenith: float, dni_extra: float, a: float, b: float) -> Components: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def boland(
    ghi: float | _U, zenith: float | _U, dni_extra: float | _U, a: float | _U, b: float | _U
) -> UncertainComponents: ...
def boland_f32(ghi: float, zenith: float, dni_extra: float, a: float, b: float) -> Components: ...
@overload
def orgill_hollands_diffuse_fraction(clearness_index: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def orgill_hollands_diffuse_fraction(clearness_index: float | _U) -> _U: ...
def orgill_hollands_diffuse_fraction_f32(clearness_index: float) -> float: ...
@overload
def orgill_hollands(ghi: float, zenith: float, dni_extra: float) -> Components: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def orgill_hollands(
    ghi: float | _U, zenith: float | _U, dni_extra: float | _U
) -> UncertainComponents: ...
def orgill_hollands_f32(ghi: float, zenith: float, dni_extra: float) -> Components: ...
@overload
def closure_dni(ghi: float, dhi: float, zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def closure_dni(ghi: float | _U, dhi: float | _U, zenith: float | _U) -> _U: ...
def closure_dni_f32(ghi: float, dhi: float, zenith: float) -> float: ...
@overload
def closure_ghi(dni: float, dhi: float, zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def closure_ghi(dni: float | _U, dhi: float | _U, zenith: float | _U) -> _U: ...
def closure_ghi_f32(dni: float, dhi: float, zenith: float) -> float: ...
@overload
def closure_dhi(ghi: float, dni: float, zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def closure_dhi(ghi: float | _U, dni: float | _U, zenith: float | _U) -> _U: ...
def closure_dhi_f32(ghi: float, dni: float, zenith: float) -> float: ...
@overload
def clearsky_index(ghi: float, clearsky_ghi: float, max_index: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def clearsky_index(ghi: float | _U, clearsky_ghi: float | _U, max_index: float | _U) -> _U: ...
def clearsky_index_f32(ghi: float, clearsky_ghi: float, max_index: float) -> float: ...
@overload
def tracker_ideal_rotation(  # pyright: ignore[reportOverlappingOverload]
    solar_zenith: float, solar_azimuth: float, axis_tilt: float, axis_azimuth: float
) -> float: ...
@overload
def tracker_ideal_rotation(
    solar_zenith: float | _U,
    solar_azimuth: float | _U,
    axis_tilt: float | _U,
    axis_azimuth: float | _U,
) -> _U: ...
def tracker_ideal_rotation_f32(
    solar_zenith: float, solar_azimuth: float, axis_tilt: float, axis_azimuth: float
) -> float: ...
@overload
def profile_angle(solar_zenith: float, solar_azimuth: float, surface_azimuth: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def profile_angle(
    solar_zenith: float | _U, solar_azimuth: float | _U, surface_azimuth: float | _U
) -> _U: ...
def profile_angle_f32(
    solar_zenith: float, solar_azimuth: float, surface_azimuth: float
) -> float: ...
@overload
def masking_angle(surface_tilt: float, gcr: float, slant_height: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def masking_angle(surface_tilt: float | _U, gcr: float | _U, slant_height: float | _U) -> _U: ...
def masking_angle_f32(surface_tilt: float, gcr: float, slant_height: float) -> float: ...
@overload
def row_shaded_fraction(profile_angle: float, surface_tilt: float, gcr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def row_shaded_fraction(
    profile_angle: float | _U, surface_tilt: float | _U, gcr: float | _U
) -> _U: ...
def row_shaded_fraction_f32(profile_angle: float, surface_tilt: float, gcr: float) -> float: ...
@overload
def masked_sky_view_factor(surface_tilt: float, masking_angle: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def masked_sky_view_factor(surface_tilt: float | _U, masking_angle: float | _U) -> _U: ...
def masked_sky_view_factor_f32(surface_tilt: float, masking_angle: float) -> float: ...
@overload
def tracker_rotation(  # pyright: ignore[reportOverlappingOverload]
    solar_zenith: float,
    solar_azimuth: float,
    axis_tilt: float,
    axis_azimuth: float,
    max_angle: float,
    gcr: float,
    backtrack: bool,
) -> float: ...
@overload
def tracker_rotation(
    solar_zenith: float | _U,
    solar_azimuth: float | _U,
    axis_tilt: float | _U,
    axis_azimuth: float | _U,
    max_angle: float | _U,
    gcr: float | _U,
    backtrack: bool,
) -> _U: ...
@overload
def tracker_surface(rotation: float, axis_tilt: float, axis_azimuth: float) -> TrackerSurface: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def tracker_surface(
    rotation: float | _U, axis_tilt: float | _U, axis_azimuth: float | _U
) -> UncertainTrackerSurface: ...
def tracker_rotation_f32(
    solar_zenith: float,
    solar_azimuth: float,
    axis_tilt: float,
    axis_azimuth: float,
    max_angle: float,
    gcr: float,
    backtrack: bool,
) -> float: ...
def tracker_surface_f32(
    rotation: float, axis_tilt: float, axis_azimuth: float
) -> TrackerSurface: ...

@dataclass(frozen=True)
class Site:
    latitude: float
    longitude: float
    elevation: float
    pressure: float
    temperature: float
    atmospheric_refraction: float

@dataclass(frozen=True)
class Geocentric:
    heliocentric_longitude: float
    heliocentric_latitude: float
    radius_vector: float
    nutation_longitude: float
    nutation_obliquity: float
    true_obliquity: float
    apparent_longitude: float
    apparent_sidereal_time: float
    right_ascension: float
    declination: float
    equation_of_time: float

@dataclass(frozen=True)
class Topocentric:
    hour_angle: float
    right_ascension: float
    declination: float
    elevation_uncorrected: float
    elevation: float
    zenith: float
    azimuth: float

@dataclass(frozen=True)
class SunTimes:
    transit: float
    sunrise: float
    sunset: float

@dataclass(frozen=True)
class AnalyticPosition:
    zenith: float
    azimuth: float

def julian_day(year: int, month: int, day: float) -> float: ...
@overload
def unix_to_julian_day(seconds: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def unix_to_julian_day(seconds: float | _U) -> _U: ...
@overload
def spa_geocentric(jd: float, delta_t: float) -> Geocentric: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def spa_geocentric(jd: float | _U, delta_t: float | _U) -> UncertainGeocentric: ...
def spa_topocentric(geocentric: Geocentric, site: Site) -> Topocentric: ...
@overload
def solar_position(jd: float, delta_t: float, site: Site) -> Topocentric: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def solar_position(jd: float | _U, delta_t: float | _U, site: Site) -> UncertainTopocentric: ...
@overload
def isotropic_sky_diffuse(surface_tilt: float, dhi: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def isotropic_sky_diffuse(surface_tilt: float | _U, dhi: float | _U) -> _U: ...
def isotropic_sky_diffuse_f32(surface_tilt: float, dhi: float) -> float: ...
@overload
def ground_diffuse(surface_tilt: float, ghi: float, albedo: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def ground_diffuse(surface_tilt: float | _U, ghi: float | _U, albedo: float | _U) -> _U: ...
def ground_diffuse_f32(surface_tilt: float, ghi: float, albedo: float) -> float: ...
@overload
def beam_component(  # pyright: ignore[reportOverlappingOverload]
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    dni: float,
) -> float: ...
@overload
def beam_component(
    surface_tilt: float | _U,
    surface_azimuth: float | _U,
    solar_zenith: float | _U,
    solar_azimuth: float | _U,
    dni: float | _U,
) -> _U: ...
def beam_component_f32(
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    dni: float,
) -> float: ...
@overload
def hay_davies_sky_diffuse(  # pyright: ignore[reportOverlappingOverload]
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    dni: float,
    dhi: float,
    dni_extra: float,
) -> float: ...
@overload
def hay_davies_sky_diffuse(
    surface_tilt: float | _U,
    surface_azimuth: float | _U,
    solar_zenith: float | _U,
    solar_azimuth: float | _U,
    dni: float | _U,
    dhi: float | _U,
    dni_extra: float | _U,
) -> _U: ...
def hay_davies_sky_diffuse_f32(
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    dni: float,
    dhi: float,
    dni_extra: float,
) -> float: ...
@overload
def ashrae_iam(aoi: float, b0: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def ashrae_iam(aoi: float | _U, b0: float | _U) -> _U: ...
def ashrae_iam_f32(aoi: float, b0: float) -> float: ...
@overload
def martin_ruiz_iam(aoi: float, a_r: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def martin_ruiz_iam(aoi: float | _U, a_r: float | _U) -> _U: ...
def martin_ruiz_iam_f32(aoi: float, a_r: float) -> float: ...
@overload
def physical_iam(aoi: float, n: float, extinction: float, thickness: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def physical_iam(
    aoi: float | _U, n: float | _U, extinction: float | _U, thickness: float | _U
) -> _U: ...
def physical_iam_f32(aoi: float, n: float, extinction: float, thickness: float) -> float: ...
@overload
def schlick_iam(aoi: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def schlick_iam(aoi: float | _U) -> _U: ...
@overload
def hour_angle(hours_ut: float, longitude: float, equation_of_time: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def hour_angle(hours_ut: float | _U, longitude: float | _U, equation_of_time: float | _U) -> _U: ...
@overload
def sunset_hour_angle(latitude: float, declination: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sunset_hour_angle(latitude: float | _U, declination: float | _U) -> _U: ...
@overload
def daily_extraterrestrial_horizontal(  # pyright: ignore[reportOverlappingOverload]
    latitude: float, declination: float, dni_extra: float
) -> float: ...
@overload
def daily_extraterrestrial_horizontal(
    latitude: float | _U, declination: float | _U, dni_extra: float | _U
) -> _U: ...
@overload
def reindl_sky_diffuse(  # pyright: ignore[reportOverlappingOverload]
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    dni: float,
    ghi: float,
    dhi: float,
    dni_extra: float,
) -> float: ...
@overload
def reindl_sky_diffuse(
    surface_tilt: float | _U,
    surface_azimuth: float | _U,
    solar_zenith: float | _U,
    solar_azimuth: float | _U,
    dni: float | _U,
    ghi: float | _U,
    dhi: float | _U,
    dni_extra: float | _U,
) -> _U: ...
@overload
def perez_sky_diffuse(  # pyright: ignore[reportOverlappingOverload]
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    dni: float,
    dhi: float,
    dni_extra: float,
    airmass_absolute: float,
) -> float: ...
@overload
def perez_sky_diffuse(
    surface_tilt: float | _U,
    surface_azimuth: float | _U,
    solar_zenith: float | _U,
    solar_azimuth: float | _U,
    dni: float | _U,
    dhi: float | _U,
    dni_extra: float | _U,
    airmass_absolute: float | _U,
) -> _U: ...
def perez_components(
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    dni: float,
    dhi: float,
    dni_extra: float,
    airmass_absolute: float,
) -> PerezComponents: ...
@overload
def klucher_sky_diffuse(  # pyright: ignore[reportOverlappingOverload]
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    ghi: float,
    dhi: float,
) -> float: ...
@overload
def klucher_sky_diffuse(
    surface_tilt: float | _U,
    surface_azimuth: float | _U,
    solar_zenith: float | _U,
    solar_azimuth: float | _U,
    ghi: float | _U,
    dhi: float | _U,
) -> _U: ...
@overload
def king_sky_diffuse(surface_tilt: float, solar_zenith: float, ghi: float, dhi: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def king_sky_diffuse(
    surface_tilt: float | _U, solar_zenith: float | _U, ghi: float | _U, dhi: float | _U
) -> _U: ...
@overload
def analytic_sun_position(  # pyright: ignore[reportOverlappingOverload]
    latitude: float, declination: float, hour_angle: float
) -> AnalyticPosition: ...
@overload
def analytic_sun_position(
    latitude: float | _U, declination: float | _U, hour_angle: float | _U
) -> UncertainAnalyticPosition: ...
def sapm_iam(aoi: float, b: list[float]) -> float: ...
def table_iam(aoi: float, angles: list[float], values: list[float]) -> float: ...
def schlick_iam_f32(aoi: float) -> float: ...
def hour_angle_f32(hours_ut: float, longitude: float, equation_of_time: float) -> float: ...
def sunset_hour_angle_f32(latitude: float, declination: float) -> float: ...
def daily_extraterrestrial_horizontal_f32(
    latitude: float, declination: float, dni_extra: float
) -> float: ...
def reindl_sky_diffuse_f32(
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    dni: float,
    ghi: float,
    dhi: float,
    dni_extra: float,
) -> float: ...
def perez_sky_diffuse_f32(
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    dni: float,
    dhi: float,
    dni_extra: float,
    airmass_absolute: float,
) -> float: ...
def perez_components_f32(
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    dni: float,
    dhi: float,
    dni_extra: float,
    airmass_absolute: float,
) -> PerezComponents: ...
def klucher_sky_diffuse_f32(
    surface_tilt: float,
    surface_azimuth: float,
    solar_zenith: float,
    solar_azimuth: float,
    ghi: float,
    dhi: float,
) -> float: ...
def king_sky_diffuse_f32(
    surface_tilt: float, solar_zenith: float, ghi: float, dhi: float
) -> float: ...
def analytic_sun_position_f32(
    latitude: float, declination: float, hour_angle: float
) -> AnalyticPosition: ...
def sapm_iam_f32(aoi: float, b: list[float]) -> float: ...
def table_iam_f32(aoi: float, angles: list[float], values: list[float]) -> float: ...
@overload
def sun_rise_transit_set(jd_0h_ut: float, delta_t: float, site: Site) -> SunTimes: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sun_rise_transit_set(
    jd_0h_ut: float | _U, delta_t: float | _U, site: Site
) -> UncertainSunTimes: ...
@overload
def delta_t(year: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def delta_t(year: float | _U) -> _U: ...
def delta_t_f32(year: float) -> float: ...
def desoto_parameters(
    s: float,
    t_cell: float,
    alpha_sc: float,
    a_ref: float,
    il_ref: float,
    i0_ref: float,
    rsh_ref: float,
    rs: float,
    eg_ref: float,
    deg_dt: float,
) -> DesotoParameters: ...
def desoto_parameters_f32(
    s: float,
    t_cell: float,
    alpha_sc: float,
    a_ref: float,
    il_ref: float,
    i0_ref: float,
    rsh_ref: float,
    rs: float,
    eg_ref: float,
    deg_dt: float,
) -> DesotoParameters: ...
def current_at_voltage(
    v: float, il: float, i0: float, a: float, rs: float, rsh: float
) -> float: ...
def current_at_voltage_f32(
    v: float, il: float, i0: float, a: float, rs: float, rsh: float
) -> float: ...
def voltage_at_current(
    i: float, il: float, i0: float, a: float, rs: float, rsh: float
) -> float: ...
def voltage_at_current_f32(
    i: float, il: float, i0: float, a: float, rs: float, rsh: float
) -> float: ...
def open_circuit_voltage(il: float, i0: float, a: float, rs: float, rsh: float) -> float: ...
def open_circuit_voltage_f32(il: float, i0: float, a: float, rs: float, rsh: float) -> float: ...
def short_circuit_current(il: float, i0: float, a: float, rs: float, rsh: float) -> float: ...
def short_circuit_current_f32(il: float, i0: float, a: float, rs: float, rsh: float) -> float: ...
def max_power_point(il: float, i0: float, a: float, rs: float, rsh: float) -> MaxPowerPoint: ...
def max_power_point_f32(il: float, i0: float, a: float, rs: float, rsh: float) -> MaxPowerPoint: ...
def bulk_function_id(name: str) -> int: ...

class Summary:
    count: int
    failed: int
    mean: float
    std_dev: float
    min: float | None
    min_row: int | None
    max: float | None
    max_row: int | None

class Statistics:
    @property
    def summary(self) -> Summary | None: ...
    @property
    def limits(self) -> list[tuple[float, int, int]] | None: ...
    @property
    def histogram(self) -> dict[str, object] | None: ...
    @property
    def groups(self) -> list[Summary] | None: ...
    def merge(self, other: Statistics) -> Statistics: ...

def call_batch(
    function: str | int,
    inputs: Sequence[object],
    outputs: Sequence[object],
    row_status: object,
    *,
    summary: bool = ...,
    limits: Sequence[float] | None = ...,
    histogram: tuple[float, float, int] | None = ...,
    groups: Sequence[int] | None = ...,
    first_row: int = ...,
    statistics: Statistics | None = ...,
) -> Statistics | None: ...
def call_array(
    name: str,
    inputs: Sequence[object],
    *,
    summary: bool = ...,
    limits: Sequence[float] | None = ...,
    histogram: tuple[float, float, int] | None = ...,
    groups: Sequence[int] | None = ...,
    values: bool = ...,
    first_row: int = ...,
    statistics: Statistics | None = ...,
) -> tuple[object, ...]: ...

@dataclass(frozen=True)
class Panel:
    tilt: float
    azimuth: float
    area_m2: float
    efficiency: float

@dataclass(frozen=True)
class ClearSky:
    linke_turbidity: float
    albedo: float
    solar_constant: float
    delta_t: float

@dataclass(frozen=True)
class PanelEnergyDay:
    beam: float
    sky_diffuse: float
    ground_reflected: float
    plane_energy: float
    horizontal_energy: float
    peak_irradiance: float
    peak_hour: float | None
    sun_hours: float
    output_kwh: float

def panel_energy_day(
    *,
    year: int,
    month: int,
    day: int,
    utc_offset_hours: float,
    site: Site,
    panel: Panel,
    sky: ClearSky,
    steps: int,
) -> PanelEnergyDay: ...

# number forms (generated by tools/gen_python_number_forms.py)
def absolute_air_mass_i64(relative_air_mass: int, pressure: int) -> Fraction: ...
def absolute_air_mass_ratio(
    relative_air_mass: Fraction | float, pressure: Fraction | float
) -> Fraction | float: ...
def faiman_temperature_i64(
    poa_global: int, temp_air: int, wind_speed: int, u0: int, u1: int
) -> Fraction: ...
def faiman_temperature_ratio(
    poa_global: Fraction | float,
    temp_air: Fraction | float,
    wind_speed: Fraction | float,
    u0: Fraction | float,
    u1: Fraction | float,
) -> Fraction | float: ...
def generic_linear_temperature_i64(
    poa_global: int,
    temp_air: int,
    wind_speed: int,
    u_const: int,
    du_wind: int,
    module_efficiency: int,
    absorptance: int,
) -> Fraction: ...
def generic_linear_temperature_ratio(
    poa_global: Fraction | float,
    temp_air: Fraction | float,
    wind_speed: Fraction | float,
    u_const: Fraction | float,
    du_wind: Fraction | float,
    module_efficiency: Fraction | float,
    absorptance: Fraction | float,
) -> Fraction | float: ...
def noct_simple_temperature_i64(
    poa_global: int,
    temp_air: int,
    noct: int,
    module_efficiency: int,
    transmittance_absorptance: int,
) -> Fraction: ...
def noct_simple_temperature_ratio(
    poa_global: Fraction | float,
    temp_air: Fraction | float,
    noct: Fraction | float,
    module_efficiency: Fraction | float,
    transmittance_absorptance: Fraction | float,
) -> Fraction | float: ...
def pvsyst_temperature_i64(
    poa_global: int,
    temp_air: int,
    wind_speed: int,
    u_c: int,
    u_v: int,
    module_efficiency: int,
    alpha_absorption: int,
) -> Fraction: ...
def pvsyst_temperature_ratio(
    poa_global: Fraction | float,
    temp_air: Fraction | float,
    wind_speed: Fraction | float,
    u_c: Fraction | float,
    u_v: Fraction | float,
    module_efficiency: Fraction | float,
    alpha_absorption: Fraction | float,
) -> Fraction | float: ...
def ross_temperature_i64(poa_global: int, temp_air: int, noct: int) -> Fraction: ...
def ross_temperature_ratio(
    poa_global: Fraction | float, temp_air: Fraction | float, noct: Fraction | float
) -> Fraction | float: ...
def unix_to_julian_day_i64(seconds: int) -> Fraction: ...
def unix_to_julian_day_ratio(seconds: Fraction | float) -> Fraction | float: ...
