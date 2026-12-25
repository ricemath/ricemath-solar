"""C layouts, export prototypes and the repository library loader."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The requested library or the repository build could not be found."""


KINDS = {
    "d": ct.c_double,
    "f": ct.c_float,
    "i": ct.c_int32,
    "u": ct.c_uint32,
    "q": ct.c_uint64,
    "s": ct.c_char_p,
    "c32": ct.c_char * 32,
    "c128": ct.c_char * 128,
}
_STRUCTURES = """
rm_solar_site latitude:d longitude:d elevation:d pressure:d temperature:d
    atmospheric_refraction:d
rm_solar_geocentric heliocentric_longitude:d heliocentric_latitude:d radius_vector:d
    nutation_longitude:d nutation_obliquity:d true_obliquity:d apparent_longitude:d
    apparent_sidereal_time:d right_ascension:d declination:d equation_of_time:d
rm_solar_topocentric hour_angle:d right_ascension:d declination:d elevation_uncorrected:d
    elevation:d zenith:d azimuth:d
rm_solar_components ghi:d dni:d dhi:d
rm_solar_components_f32 ghi:f dni:f dhi:f
rm_solar_desoto il:d i0:d a:d rs:d rsh:d
rm_solar_desoto_f32 il:f i0:f a:f rs:f rsh:f
rm_solar_max_power v_mp:d i_mp:d p_mp:d i_sc:d v_oc:d fill_factor:d
rm_solar_max_power_f32 v_mp:f i_mp:f p_mp:f i_sc:f v_oc:f fill_factor:f
rm_solar_error_detail code:i set:u expected:q found:q index:q expected_value:d found_value:d
    field:c32 reason:c128
rm_solar_perez_parts isotropic:d circumsolar:d horizon:d
rm_solar_perez_parts_f32 isotropic:f circumsolar:f horizon:f
rm_solar_surface_orientation surface_tilt:d surface_azimuth:d
rm_solar_surface_orientation_f32 surface_tilt:f surface_azimuth:f
"""
for _row in _STRUCTURES.replace("\n    ", " ").splitlines():
    if _row:
        _name, *_fields = _row.split()
        KINDS[_name] = type(
            _name,
            (ct.Structure,),
            {"_fields_": [(n, KINDS[t]) for n, t in (v.split(":") for v in _fields)]},
        )


# One row per export in source order, including the three fixed exports.
_DECLARATIONS = """
delta_t i year:d out:*d detail:*rm_solar_error_detail
delta_t_f32 i year:f out:*f detail:*rm_solar_error_detail
julian_day i year:i month:u day:d out:*d detail:*rm_solar_error_detail
unix_to_julian_day i seconds:d out:*d detail:*rm_solar_error_detail
spa_geocentric i jd:d delta_t:d out:*rm_solar_geocentric detail:*rm_solar_error_detail
spa_topocentric i geocentric:*rm_solar_geocentric site:*rm_solar_site out:*rm_solar_topocentric
    detail:*rm_solar_error_detail
solar_position i jd:d delta_t:d site:*rm_solar_site out:*rm_solar_topocentric
    detail:*rm_solar_error_detail
cos_angle_of_incidence i surface_tilt:d surface_azimuth:d solar_zenith:d solar_azimuth:d out:*d
    detail:*rm_solar_error_detail
cos_angle_of_incidence_f32 i surface_tilt:f surface_azimuth:f solar_zenith:f solar_azimuth:f
    out:*f detail:*rm_solar_error_detail
relative_air_mass i zenith:d out:*d detail:*rm_solar_error_detail
relative_air_mass_f32 i zenith:f out:*f detail:*rm_solar_error_detail
absolute_air_mass i relative_air_mass:d pressure:d out:*d detail:*rm_solar_error_detail
absolute_air_mass_f32 i relative_air_mass:f pressure:f out:*f detail:*rm_solar_error_detail
extraterrestrial_irradiance i day_of_year:d solar_constant:d out:*d
    detail:*rm_solar_error_detail
extraterrestrial_irradiance_f32 i day_of_year:f solar_constant:f out:*f
    detail:*rm_solar_error_detail
haurwitz_ghi i zenith:d out:*d detail:*rm_solar_error_detail
haurwitz_ghi_f32 i zenith:f out:*f detail:*rm_solar_error_detail
ineichen_perez i zenith:d air_mass:d linke_turbidity:d altitude:d dni_extra:d
    out:*rm_solar_components detail:*rm_solar_error_detail
ineichen_perez_f32 i zenith:f air_mass:f linke_turbidity:f altitude:f dni_extra:f
    out:*rm_solar_components_f32 detail:*rm_solar_error_detail
clearness_index i ghi:d zenith:d dni_extra:d out:*d detail:*rm_solar_error_detail
clearness_index_f32 i ghi:f zenith:f dni_extra:f out:*f detail:*rm_solar_error_detail
erbs_diffuse_fraction i clearness_index:d out:*d detail:*rm_solar_error_detail
erbs_diffuse_fraction_f32 i clearness_index:f out:*f detail:*rm_solar_error_detail
airmass_kasten1966 i zenith:d out:*d detail:*rm_solar_error_detail
airmass_kasten1966_f32 i zenith:f out:*f detail:*rm_solar_error_detail
disc_kn i kt:d airmass:d out:*d detail:*rm_solar_error_detail
disc_kn_f32 i kt:f airmass:f out:*f detail:*rm_solar_error_detail
disc i ghi:d zenith:d i0_normal:d airmass_absolute:d out:*d detail:*rm_solar_error_detail
disc_f32 i ghi:f zenith:f i0_normal:f airmass_absolute:f out:*f detail:*rm_solar_error_detail
erbs i ghi:d zenith:d dni_extra:d out:*rm_solar_components detail:*rm_solar_error_detail
erbs_f32 i ghi:f zenith:f dni_extra:f out:*rm_solar_components_f32 detail:*rm_solar_error_detail
isotropic_sky_diffuse i surface_tilt:d dhi:d out:*d detail:*rm_solar_error_detail
isotropic_sky_diffuse_f32 i surface_tilt:f dhi:f out:*f detail:*rm_solar_error_detail
ground_diffuse i surface_tilt:d ghi:d albedo:d out:*d detail:*rm_solar_error_detail
ground_diffuse_f32 i surface_tilt:f ghi:f albedo:f out:*f detail:*rm_solar_error_detail
beam_component i surface_tilt:d surface_azimuth:d solar_zenith:d solar_azimuth:d dni:d out:*d
    detail:*rm_solar_error_detail
beam_component_f32 i surface_tilt:f surface_azimuth:f solar_zenith:f solar_azimuth:f dni:f
    out:*f detail:*rm_solar_error_detail
hay_davies_sky_diffuse i surface_tilt:d surface_azimuth:d solar_zenith:d solar_azimuth:d dni:d
    dhi:d dni_extra:d out:*d detail:*rm_solar_error_detail
hay_davies_sky_diffuse_f32 i surface_tilt:f surface_azimuth:f solar_zenith:f solar_azimuth:f
    dni:f dhi:f dni_extra:f out:*f detail:*rm_solar_error_detail
ashrae_iam i aoi:d b0:d out:*d detail:*rm_solar_error_detail
ashrae_iam_f32 i aoi:f b0:f out:*f detail:*rm_solar_error_detail
martin_ruiz_iam i aoi:d a_r:d out:*d detail:*rm_solar_error_detail
martin_ruiz_iam_f32 i aoi:f a_r:f out:*f detail:*rm_solar_error_detail
physical_iam i aoi:d n:d extinction:d thickness:d out:*d detail:*rm_solar_error_detail
physical_iam_f32 i aoi:f n:f extinction:f thickness:f out:*f detail:*rm_solar_error_detail
sandia_module_temperature i poa_global:d temp_air:d wind_speed:d a:d b:d out:*d
    detail:*rm_solar_error_detail
sandia_module_temperature_f32 i poa_global:f temp_air:f wind_speed:f a:f b:f out:*f
    detail:*rm_solar_error_detail
sandia_cell_temperature i poa_global:d temp_air:d wind_speed:d a:d b:d delta_t:d out:*d
    detail:*rm_solar_error_detail
sandia_cell_temperature_f32 i poa_global:f temp_air:f wind_speed:f a:f b:f delta_t:f out:*f
    detail:*rm_solar_error_detail
faiman_temperature i poa_global:d temp_air:d wind_speed:d u0:d u1:d out:*d
    detail:*rm_solar_error_detail
faiman_temperature_f32 i poa_global:f temp_air:f wind_speed:f u0:f u1:f out:*f
    detail:*rm_solar_error_detail
pvsyst_temperature i poa_global:d temp_air:d wind_speed:d u_c:d u_v:d module_efficiency:d
    alpha_absorption:d out:*d detail:*rm_solar_error_detail
pvsyst_temperature_f32 i poa_global:f temp_air:f wind_speed:f u_c:f u_v:f module_efficiency:f
    alpha_absorption:f out:*f detail:*rm_solar_error_detail
error_kind i code:i
error_kind_name s code:i
version s
ross_temperature i poa_global:d temp_air:d noct:d out:*d detail:*rm_solar_error_detail
ross_temperature_f32 i poa_global:f temp_air:f noct:f out:*f detail:*rm_solar_error_detail
noct_simple_temperature i poa_global:d temp_air:d noct:d module_efficiency:d
    transmittance_absorptance:d out:*d detail:*rm_solar_error_detail
noct_simple_temperature_f32 i poa_global:f temp_air:f noct:f module_efficiency:f
    transmittance_absorptance:f out:*f detail:*rm_solar_error_detail
generic_linear_temperature i poa_global:d temp_air:d wind_speed:d u_const:d du_wind:d
    module_efficiency:d absorptance:d out:*d detail:*rm_solar_error_detail
generic_linear_temperature_f32 i poa_global:f temp_air:f wind_speed:f u_const:f du_wind:f
    module_efficiency:f absorptance:f out:*f detail:*rm_solar_error_detail
boland_diffuse_fraction i clearness_index:d a:d b:d out:*d detail:*rm_solar_error_detail
boland_diffuse_fraction_f32 i clearness_index:f a:f b:f out:*f detail:*rm_solar_error_detail
boland i ghi:d zenith:d dni_extra:d a:d b:d out:*rm_solar_components
    detail:*rm_solar_error_detail
boland_f32 i ghi:f zenith:f dni_extra:f a:f b:f out:*rm_solar_components_f32
    detail:*rm_solar_error_detail
orgill_hollands_diffuse_fraction i clearness_index:d out:*d detail:*rm_solar_error_detail
orgill_hollands_diffuse_fraction_f32 i clearness_index:f out:*f detail:*rm_solar_error_detail
orgill_hollands i ghi:d zenith:d dni_extra:d out:*rm_solar_components
    detail:*rm_solar_error_detail
orgill_hollands_f32 i ghi:f zenith:f dni_extra:f out:*rm_solar_components_f32
    detail:*rm_solar_error_detail
closure_dni i ghi:d dhi:d zenith:d out:*d detail:*rm_solar_error_detail
closure_dni_f32 i ghi:f dhi:f zenith:f out:*f detail:*rm_solar_error_detail
closure_ghi i dni:d dhi:d zenith:d out:*d detail:*rm_solar_error_detail
closure_ghi_f32 i dni:f dhi:f zenith:f out:*f detail:*rm_solar_error_detail
closure_dhi i ghi:d dni:d zenith:d out:*d detail:*rm_solar_error_detail
closure_dhi_f32 i ghi:f dni:f zenith:f out:*f detail:*rm_solar_error_detail
clearsky_index i ghi:d clearsky_ghi:d max_index:d out:*d detail:*rm_solar_error_detail
clearsky_index_f32 i ghi:f clearsky_ghi:f max_index:f out:*f detail:*rm_solar_error_detail
tracker_ideal_rotation i solar_zenith:d solar_azimuth:d axis_tilt:d axis_azimuth:d out:*d
    detail:*rm_solar_error_detail
tracker_ideal_rotation_f32 i solar_zenith:f solar_azimuth:f axis_tilt:f axis_azimuth:f out:*f
    detail:*rm_solar_error_detail
profile_angle i solar_zenith:d solar_azimuth:d surface_azimuth:d out:*d
    detail:*rm_solar_error_detail
profile_angle_f32 i solar_zenith:f solar_azimuth:f surface_azimuth:f out:*f
    detail:*rm_solar_error_detail
masking_angle i surface_tilt:d gcr:d slant_height:d out:*d detail:*rm_solar_error_detail
masking_angle_f32 i surface_tilt:f gcr:f slant_height:f out:*f detail:*rm_solar_error_detail
row_shaded_fraction i profile_angle:d surface_tilt:d gcr:d out:*d detail:*rm_solar_error_detail
row_shaded_fraction_f32 i profile_angle:f surface_tilt:f gcr:f out:*f
    detail:*rm_solar_error_detail
masked_sky_view_factor i surface_tilt:d masking_angle:d out:*d detail:*rm_solar_error_detail
masked_sky_view_factor_f32 i surface_tilt:f masking_angle:f out:*f detail:*rm_solar_error_detail
tracker_rotation i solar_zenith:d solar_azimuth:d axis_tilt:d axis_azimuth:d max_angle:d gcr:d
    backtrack:i out:*d detail:*rm_solar_error_detail
tracker_surface i rotation:d axis_tilt:d axis_azimuth:d out:*rm_solar_surface_orientation
    detail:*rm_solar_error_detail
tracker_rotation_f32 i solar_zenith:f solar_azimuth:f axis_tilt:f axis_azimuth:f max_angle:f
    gcr:f backtrack:i out:*f detail:*rm_solar_error_detail
tracker_surface_f32 i rotation:f axis_tilt:f axis_azimuth:f out:*rm_solar_surface_orientation_f32
    detail:*rm_solar_error_detail
desoto_parameters i
    s:d t_cell:d alpha_sc:d a_ref:d il_ref:d i0_ref:d rsh_ref:d rs:d
    eg_ref:d deg_dt:d out:*rm_solar_desoto detail:*rm_solar_error_detail
current_at_voltage i
    v:d il:d i0:d a:d rs:d rsh:d out:*d detail:*rm_solar_error_detail
voltage_at_current i
    i:d il:d i0:d a:d rs:d rsh:d out:*d detail:*rm_solar_error_detail
open_circuit_voltage i
    il:d i0:d a:d rs:d rsh:d out:*d detail:*rm_solar_error_detail
short_circuit_current i
    il:d i0:d a:d rs:d rsh:d out:*d detail:*rm_solar_error_detail
max_power_point i
    il:d i0:d a:d rs:d rsh:d out:*rm_solar_max_power detail:*rm_solar_error_detail
desoto_parameters_f32 i
    s:f t_cell:f alpha_sc:f a_ref:f il_ref:f i0_ref:f rsh_ref:f rs:f
    eg_ref:f deg_dt:f out:*rm_solar_desoto_f32 detail:*rm_solar_error_detail
current_at_voltage_f32 i
    v:f il:f i0:f a:f rs:f rsh:f out:*f detail:*rm_solar_error_detail
voltage_at_current_f32 i
    i:f il:f i0:f a:f rs:f rsh:f out:*f detail:*rm_solar_error_detail
open_circuit_voltage_f32 i
    il:f i0:f a:f rs:f rsh:f out:*f detail:*rm_solar_error_detail
short_circuit_current_f32 i
    il:f i0:f a:f rs:f rsh:f out:*f detail:*rm_solar_error_detail
max_power_point_f32 i
    il:f i0:f a:f rs:f rsh:f out:*rm_solar_max_power_f32 detail:*rm_solar_error_detail
"""


def _prototype(row: str) -> tuple:
    name, result, *arguments = row.split()
    names, kinds = [], []
    for arg in arguments:
        field, kind = arg.split(":")
        names.append(field)
        kinds.append(ct.POINTER(KINDS[kind[1:]]) if kind.startswith("*") else KINDS[kind])
    return "rm_solar_" + name, tuple(names), tuple(kinds), KINDS[result]


PROTOTYPES = tuple(
    _prototype(row) for row in _DECLARATIONS.replace("\n    ", " ").splitlines() if row
)
ErrorDetail = KINDS["rm_solar_error_detail"]


def _module_file() -> Path | None:
    """Return the file of the pyo3 module without importing it, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> ct.CDLL:
    """Load the override, else the wheel library, else the release build, else the module file."""
    filename = {"darwin": "libricemath_solar_capi.dylib", "win32": "ricemath_solar_capi.dll"}.get(
        sys.platform, "libricemath_solar_capi.so"
    )
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target" / "release" / filename
    module = _module_file()
    override = os.environ.get("RICEMATH_SOLAR_LIB")
    if override:
        path = Path(override).resolve()
    else:
        # The pyo3 module keeps every C export (the source package has no built C library).
        path = next(
            (p for p in (bundled, default, module) if p is not None and p.is_file()), default
        )
    try:
        library = ct.CDLL(str(path))
    except OSError as error:
        message = (
            f"Cannot load RICEMATH_SOLAR_LIB={override!r}; wheel library: {bundled}; "
            f"repository library: {default}; pyo3 module file: {module}"
        )
        raise LibraryNotFoundError(message) from error
    for name, _, kinds, result in PROTOTYPES:
        function = getattr(library, name)
        function.argtypes, function.restype = kinds, result
    return library


LIB = load()
