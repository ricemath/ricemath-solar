! Fortran binding of the ricemath-solar C library (capi/include/ricemath_solar.h).
! Every function is an iso_c_binding interface to the C function of the same name.
! A scalar input is passed by value. The last argument "detail" is optional: leave it out
! and the C library does not write error detail. The result of each function is a status:
! 0 is success, any other value is an error and the process goes on.
module ricemath_solar
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: rm_solar_error_name, rm_solar_version_string, rm_solar_field_string

  integer(c_int32_t), parameter, public :: RM_SOLAR_OK = 0
  integer(c_int32_t), parameter, public :: RM_SOLAR_INVALID_INPUT = 1
  integer(c_int32_t), parameter, public :: RM_SOLAR_NO_VALUE = 2
  integer(c_int32_t), parameter, public :: RM_SOLAR_NULL_POINTER = 3
  integer(c_int32_t), parameter, public :: RM_SOLAR_PANIC = 4
  integer(c_int32_t), parameter, public :: RM_SOLAR_UNKNOWN_ERROR = 5
  integer(c_int32_t), parameter, public :: RM_SOLAR_DETAIL_EXPECTED = 1
  integer(c_int32_t), parameter, public :: RM_SOLAR_DETAIL_FOUND = 2
  integer(c_int32_t), parameter, public :: RM_SOLAR_DETAIL_INDEX = 4
  integer(c_int32_t), parameter, public :: RM_SOLAR_DETAIL_EXPECTED_VALUE = 8
  integer(c_int32_t), parameter, public :: RM_SOLAR_DETAIL_FOUND_VALUE = 16

  type, bind(C), public :: rm_solar_site
    real(c_double) :: latitude
    real(c_double) :: longitude
    real(c_double) :: elevation
    real(c_double) :: pressure
    real(c_double) :: temperature
    real(c_double) :: atmospheric_refraction
  end type rm_solar_site

  type, bind(C), public :: rm_solar_geocentric
    real(c_double) :: heliocentric_longitude
    real(c_double) :: heliocentric_latitude
    real(c_double) :: radius_vector
    real(c_double) :: nutation_longitude
    real(c_double) :: nutation_obliquity
    real(c_double) :: true_obliquity
    real(c_double) :: apparent_longitude
    real(c_double) :: apparent_sidereal_time
    real(c_double) :: right_ascension
    real(c_double) :: declination
    real(c_double) :: equation_of_time
  end type rm_solar_geocentric

  type, bind(C), public :: rm_solar_topocentric
    real(c_double) :: hour_angle
    real(c_double) :: right_ascension
    real(c_double) :: declination
    real(c_double) :: elevation_uncorrected
    real(c_double) :: elevation
    real(c_double) :: zenith
    real(c_double) :: azimuth
  end type rm_solar_topocentric

  type, bind(C), public :: rm_solar_components
    real(c_double) :: ghi
    real(c_double) :: dni
    real(c_double) :: dhi
  end type rm_solar_components

  type, bind(C), public :: rm_solar_components_f32
    real(c_float) :: ghi
    real(c_float) :: dni
    real(c_float) :: dhi
  end type rm_solar_components_f32

  type, bind(C), public :: rm_solar_perez_parts
    real(c_double) :: isotropic
    real(c_double) :: circumsolar
    real(c_double) :: horizon
  end type rm_solar_perez_parts

  type, bind(C), public :: rm_solar_perez_parts_f32
    real(c_float) :: isotropic
    real(c_float) :: circumsolar
    real(c_float) :: horizon
  end type rm_solar_perez_parts_f32

  type, bind(C), public :: rm_solar_desoto
    real(c_double) :: il
    real(c_double) :: i0
    real(c_double) :: a
    real(c_double) :: rs
    real(c_double) :: rsh
  end type rm_solar_desoto

  type, bind(C), public :: rm_solar_desoto_f32
    real(c_float) :: il
    real(c_float) :: i0
    real(c_float) :: a
    real(c_float) :: rs
    real(c_float) :: rsh
  end type rm_solar_desoto_f32

  type, bind(C), public :: rm_solar_max_power
    real(c_double) :: v_mp
    real(c_double) :: i_mp
    real(c_double) :: p_mp
    real(c_double) :: i_sc
    real(c_double) :: v_oc
    real(c_double) :: fill_factor
  end type rm_solar_max_power

  type, bind(C), public :: rm_solar_max_power_f32
    real(c_float) :: v_mp
    real(c_float) :: i_mp
    real(c_float) :: p_mp
    real(c_float) :: i_sc
    real(c_float) :: v_oc
    real(c_float) :: fill_factor
  end type rm_solar_max_power_f32

  type, bind(C), public :: rm_solar_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char), dimension(32) :: field
    character(kind=c_char), dimension(128) :: reason
  end type rm_solar_error_detail

  type, bind(C), public :: rm_solar_surface_orientation
    real(c_double) :: surface_tilt
    real(c_double) :: surface_azimuth
  end type rm_solar_surface_orientation

  type, bind(C), public :: rm_solar_surface_orientation_f32
    real(c_float) :: surface_tilt
    real(c_float) :: surface_azimuth
  end type rm_solar_surface_orientation_f32

  type, bind(C), public :: rm_solar_sun_times
    real(c_double) :: transit
    real(c_double) :: sunrise
    real(c_double) :: sunset
  end type rm_solar_sun_times

  type, bind(C), public :: rm_solar_panel
    real(c_double) :: tilt
    real(c_double) :: azimuth
    real(c_double) :: area_m2
    real(c_double) :: efficiency
  end type rm_solar_panel

  type, bind(C), public :: rm_solar_clear_sky
    real(c_double) :: linke_turbidity
    real(c_double) :: albedo
    real(c_double) :: solar_constant
    real(c_double) :: delta_t
  end type rm_solar_clear_sky

  type, bind(C), public :: rm_solar_panel_energy_day_record
    real(c_double) :: beam
    real(c_double) :: sky_diffuse
    real(c_double) :: ground_reflected
    real(c_double) :: plane_energy
    real(c_double) :: horizontal_energy
    real(c_double) :: peak_irradiance
    real(c_double) :: peak_hour
    real(c_double) :: sun_hours
    real(c_double) :: output_kwh
    integer(c_int32_t) :: has_peak_hour
  end type rm_solar_panel_energy_day_record

  type, bind(C), public :: rm_solar_analytic_position
    real(c_double) :: zenith
    real(c_double) :: azimuth
  end type rm_solar_analytic_position

  type, bind(C), public :: rm_solar_analytic_position_f32
    real(c_float) :: zenith
    real(c_float) :: azimuth
  end type rm_solar_analytic_position_f32

  interface
    function rm_solar_julian_day( &
      year, &
      month, &
      day, &
      out, &
      detail) &
      bind(C, name="rm_solar_julian_day") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_int32_t), value :: year
      integer(c_int32_t), value :: month
      real(c_double), value :: day
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_julian_day
    function rm_solar_unix_to_julian_day( &
      seconds, &
      out, &
      detail) &
      bind(C, name="rm_solar_unix_to_julian_day") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: seconds
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_unix_to_julian_day
    function rm_solar_spa_geocentric( &
      jd, &
      delta_t, &
      out, &
      detail) &
      bind(C, name="rm_solar_spa_geocentric") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: jd
      real(c_double), value :: delta_t
      type(rm_solar_geocentric), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_spa_geocentric
    function rm_solar_spa_topocentric( &
      geocentric, &
      site, &
      out, &
      detail) &
      bind(C, name="rm_solar_spa_topocentric") result(status)
      import
      integer(c_int32_t) :: status
      type(rm_solar_geocentric), intent(in) :: geocentric
      type(rm_solar_site), intent(in) :: site
      type(rm_solar_topocentric), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_spa_topocentric
    function rm_solar_solar_position( &
      jd, &
      delta_t, &
      site, &
      out, &
      detail) &
      bind(C, name="rm_solar_solar_position") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: jd
      real(c_double), value :: delta_t
      type(rm_solar_site), intent(in) :: site
      type(rm_solar_topocentric), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_solar_position
    function rm_solar_cos_angle_of_incidence( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      out, &
      detail) &
      bind(C, name="rm_solar_cos_angle_of_incidence") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: surface_azimuth
      real(c_double), value :: solar_zenith
      real(c_double), value :: solar_azimuth
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_cos_angle_of_incidence
    function rm_solar_cos_angle_of_incidence_f32( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      out, &
      detail) &
      bind(C, name="rm_solar_cos_angle_of_incidence_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: surface_azimuth
      real(c_float), value :: solar_zenith
      real(c_float), value :: solar_azimuth
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_cos_angle_of_incidence_f32
    function rm_solar_relative_air_mass( &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_relative_air_mass") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: zenith
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_relative_air_mass
    function rm_solar_relative_air_mass_f32( &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_relative_air_mass_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: zenith
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_relative_air_mass_f32
    function rm_solar_absolute_air_mass( &
      relative_air_mass, &
      pressure, &
      out, &
      detail) &
      bind(C, name="rm_solar_absolute_air_mass") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: relative_air_mass
      real(c_double), value :: pressure
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_absolute_air_mass
    function rm_solar_absolute_air_mass_f32( &
      relative_air_mass, &
      pressure, &
      out, &
      detail) &
      bind(C, name="rm_solar_absolute_air_mass_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: relative_air_mass
      real(c_float), value :: pressure
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_absolute_air_mass_f32
    function rm_solar_extraterrestrial_irradiance( &
      day_of_year, &
      solar_constant, &
      out, &
      detail) &
      bind(C, name="rm_solar_extraterrestrial_irradiance") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: day_of_year
      real(c_double), value :: solar_constant
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_extraterrestrial_irradiance
    function rm_solar_extraterrestrial_irradiance_f32( &
      day_of_year, &
      solar_constant, &
      out, &
      detail) &
      bind(C, name="rm_solar_extraterrestrial_irradiance_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: day_of_year
      real(c_float), value :: solar_constant
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_extraterrestrial_irradiance_f32
    function rm_solar_haurwitz_ghi( &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_haurwitz_ghi") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: zenith
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_haurwitz_ghi
    function rm_solar_haurwitz_ghi_f32( &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_haurwitz_ghi_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: zenith
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_haurwitz_ghi_f32
    function rm_solar_ineichen_perez( &
      zenith, &
      air_mass, &
      linke_turbidity, &
      altitude, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_ineichen_perez") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: zenith
      real(c_double), value :: air_mass
      real(c_double), value :: linke_turbidity
      real(c_double), value :: altitude
      real(c_double), value :: dni_extra
      type(rm_solar_components), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_ineichen_perez
    function rm_solar_ineichen_perez_f32( &
      zenith, &
      air_mass, &
      linke_turbidity, &
      altitude, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_ineichen_perez_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: zenith
      real(c_float), value :: air_mass
      real(c_float), value :: linke_turbidity
      real(c_float), value :: altitude
      real(c_float), value :: dni_extra
      type(rm_solar_components_f32), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_ineichen_perez_f32
    function rm_solar_clearness_index( &
      ghi, &
      zenith, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_clearness_index") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: ghi
      real(c_double), value :: zenith
      real(c_double), value :: dni_extra
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_clearness_index
    function rm_solar_clearness_index_f32( &
      ghi, &
      zenith, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_clearness_index_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: ghi
      real(c_float), value :: zenith
      real(c_float), value :: dni_extra
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_clearness_index_f32
    function rm_solar_erbs_diffuse_fraction( &
      clearness_index, &
      out, &
      detail) &
      bind(C, name="rm_solar_erbs_diffuse_fraction") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: clearness_index
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_erbs_diffuse_fraction
    function rm_solar_erbs_diffuse_fraction_f32( &
      clearness_index, &
      out, &
      detail) &
      bind(C, name="rm_solar_erbs_diffuse_fraction_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: clearness_index
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_erbs_diffuse_fraction_f32
    function rm_solar_erbs( &
      ghi, &
      zenith, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_erbs") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: ghi
      real(c_double), value :: zenith
      real(c_double), value :: dni_extra
      type(rm_solar_components), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_erbs
    function rm_solar_erbs_f32( &
      ghi, &
      zenith, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_erbs_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: ghi
      real(c_float), value :: zenith
      real(c_float), value :: dni_extra
      type(rm_solar_components_f32), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_erbs_f32
    function rm_solar_isotropic_sky_diffuse( &
      surface_tilt, &
      dhi, &
      out, &
      detail) &
      bind(C, name="rm_solar_isotropic_sky_diffuse") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: dhi
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_isotropic_sky_diffuse
    function rm_solar_isotropic_sky_diffuse_f32( &
      surface_tilt, &
      dhi, &
      out, &
      detail) &
      bind(C, name="rm_solar_isotropic_sky_diffuse_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: dhi
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_isotropic_sky_diffuse_f32
    function rm_solar_ground_diffuse( &
      surface_tilt, &
      ghi, &
      albedo, &
      out, &
      detail) &
      bind(C, name="rm_solar_ground_diffuse") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: ghi
      real(c_double), value :: albedo
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_ground_diffuse
    function rm_solar_ground_diffuse_f32( &
      surface_tilt, &
      ghi, &
      albedo, &
      out, &
      detail) &
      bind(C, name="rm_solar_ground_diffuse_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: ghi
      real(c_float), value :: albedo
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_ground_diffuse_f32
    function rm_solar_beam_component( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      dni, &
      out, &
      detail) &
      bind(C, name="rm_solar_beam_component") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: surface_azimuth
      real(c_double), value :: solar_zenith
      real(c_double), value :: solar_azimuth
      real(c_double), value :: dni
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_beam_component
    function rm_solar_beam_component_f32( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      dni, &
      out, &
      detail) &
      bind(C, name="rm_solar_beam_component_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: surface_azimuth
      real(c_float), value :: solar_zenith
      real(c_float), value :: solar_azimuth
      real(c_float), value :: dni
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_beam_component_f32
    function rm_solar_hay_davies_sky_diffuse( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      dni, &
      dhi, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_hay_davies_sky_diffuse") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: surface_azimuth
      real(c_double), value :: solar_zenith
      real(c_double), value :: solar_azimuth
      real(c_double), value :: dni
      real(c_double), value :: dhi
      real(c_double), value :: dni_extra
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_hay_davies_sky_diffuse
    function rm_solar_hay_davies_sky_diffuse_f32( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      dni, &
      dhi, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_hay_davies_sky_diffuse_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: surface_azimuth
      real(c_float), value :: solar_zenith
      real(c_float), value :: solar_azimuth
      real(c_float), value :: dni
      real(c_float), value :: dhi
      real(c_float), value :: dni_extra
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_hay_davies_sky_diffuse_f32
    function rm_solar_ashrae_iam( &
      aoi, &
      b0, &
      out, &
      detail) &
      bind(C, name="rm_solar_ashrae_iam") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: aoi
      real(c_double), value :: b0
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_ashrae_iam
    function rm_solar_ashrae_iam_f32( &
      aoi, &
      b0, &
      out, &
      detail) &
      bind(C, name="rm_solar_ashrae_iam_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: aoi
      real(c_float), value :: b0
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_ashrae_iam_f32
    function rm_solar_martin_ruiz_iam( &
      aoi, &
      a_r, &
      out, &
      detail) &
      bind(C, name="rm_solar_martin_ruiz_iam") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: aoi
      real(c_double), value :: a_r
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_martin_ruiz_iam
    function rm_solar_martin_ruiz_iam_f32( &
      aoi, &
      a_r, &
      out, &
      detail) &
      bind(C, name="rm_solar_martin_ruiz_iam_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: aoi
      real(c_float), value :: a_r
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_martin_ruiz_iam_f32
    function rm_solar_physical_iam( &
      aoi, &
      n, &
      extinction, &
      thickness, &
      out, &
      detail) &
      bind(C, name="rm_solar_physical_iam") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: aoi
      real(c_double), value :: n
      real(c_double), value :: extinction
      real(c_double), value :: thickness
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_physical_iam
    function rm_solar_physical_iam_f32( &
      aoi, &
      n, &
      extinction, &
      thickness, &
      out, &
      detail) &
      bind(C, name="rm_solar_physical_iam_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: aoi
      real(c_float), value :: n
      real(c_float), value :: extinction
      real(c_float), value :: thickness
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_physical_iam_f32
    function rm_solar_sandia_module_temperature( &
      poa_global, &
      temp_air, &
      wind_speed, &
      a, &
      b, &
      out, &
      detail) &
      bind(C, name="rm_solar_sandia_module_temperature") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: poa_global
      real(c_double), value :: temp_air
      real(c_double), value :: wind_speed
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_sandia_module_temperature
    function rm_solar_sandia_module_temperature_f32( &
      poa_global, &
      temp_air, &
      wind_speed, &
      a, &
      b, &
      out, &
      detail) &
      bind(C, name="rm_solar_sandia_module_temperature_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: poa_global
      real(c_float), value :: temp_air
      real(c_float), value :: wind_speed
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_sandia_module_temperature_f32
    function rm_solar_sandia_cell_temperature( &
      poa_global, &
      temp_air, &
      wind_speed, &
      a, &
      b, &
      delta_t, &
      out, &
      detail) &
      bind(C, name="rm_solar_sandia_cell_temperature") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: poa_global
      real(c_double), value :: temp_air
      real(c_double), value :: wind_speed
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: delta_t
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_sandia_cell_temperature
    function rm_solar_sandia_cell_temperature_f32( &
      poa_global, &
      temp_air, &
      wind_speed, &
      a, &
      b, &
      delta_t, &
      out, &
      detail) &
      bind(C, name="rm_solar_sandia_cell_temperature_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: poa_global
      real(c_float), value :: temp_air
      real(c_float), value :: wind_speed
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: delta_t
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_sandia_cell_temperature_f32
    function rm_solar_faiman_temperature( &
      poa_global, &
      temp_air, &
      wind_speed, &
      u0, &
      u1, &
      out, &
      detail) &
      bind(C, name="rm_solar_faiman_temperature") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: poa_global
      real(c_double), value :: temp_air
      real(c_double), value :: wind_speed
      real(c_double), value :: u0
      real(c_double), value :: u1
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_faiman_temperature
    function rm_solar_faiman_temperature_f32( &
      poa_global, &
      temp_air, &
      wind_speed, &
      u0, &
      u1, &
      out, &
      detail) &
      bind(C, name="rm_solar_faiman_temperature_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: poa_global
      real(c_float), value :: temp_air
      real(c_float), value :: wind_speed
      real(c_float), value :: u0
      real(c_float), value :: u1
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_faiman_temperature_f32
    function rm_solar_pvsyst_temperature( &
      poa_global, &
      temp_air, &
      wind_speed, &
      u_c, &
      u_v, &
      module_efficiency, &
      alpha_absorption, &
      out, &
      detail) &
      bind(C, name="rm_solar_pvsyst_temperature") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: poa_global
      real(c_double), value :: temp_air
      real(c_double), value :: wind_speed
      real(c_double), value :: u_c
      real(c_double), value :: u_v
      real(c_double), value :: module_efficiency
      real(c_double), value :: alpha_absorption
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_pvsyst_temperature
    function rm_solar_pvsyst_temperature_f32( &
      poa_global, &
      temp_air, &
      wind_speed, &
      u_c, &
      u_v, &
      module_efficiency, &
      alpha_absorption, &
      out, &
      detail) &
      bind(C, name="rm_solar_pvsyst_temperature_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: poa_global
      real(c_float), value :: temp_air
      real(c_float), value :: wind_speed
      real(c_float), value :: u_c
      real(c_float), value :: u_v
      real(c_float), value :: module_efficiency
      real(c_float), value :: alpha_absorption
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_pvsyst_temperature_f32
    function rm_solar_ross_temperature( &
      poa_global, &
      temp_air, &
      noct, &
      out, &
      detail) &
      bind(C, name="rm_solar_ross_temperature") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: poa_global
      real(c_double), value :: temp_air
      real(c_double), value :: noct
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_ross_temperature
    function rm_solar_ross_temperature_f32( &
      poa_global, &
      temp_air, &
      noct, &
      out, &
      detail) &
      bind(C, name="rm_solar_ross_temperature_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: poa_global
      real(c_float), value :: temp_air
      real(c_float), value :: noct
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_ross_temperature_f32
    function rm_solar_noct_simple_temperature( &
      poa_global, &
      temp_air, &
      noct, &
      module_efficiency, &
      transmittance_absorptance, &
      out, &
      detail) &
      bind(C, name="rm_solar_noct_simple_temperature") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: poa_global
      real(c_double), value :: temp_air
      real(c_double), value :: noct
      real(c_double), value :: module_efficiency
      real(c_double), value :: transmittance_absorptance
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_noct_simple_temperature
    function rm_solar_noct_simple_temperature_f32( &
      poa_global, &
      temp_air, &
      noct, &
      module_efficiency, &
      transmittance_absorptance, &
      out, &
      detail) &
      bind(C, name="rm_solar_noct_simple_temperature_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: poa_global
      real(c_float), value :: temp_air
      real(c_float), value :: noct
      real(c_float), value :: module_efficiency
      real(c_float), value :: transmittance_absorptance
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_noct_simple_temperature_f32
    function rm_solar_generic_linear_temperature( &
      poa_global, &
      temp_air, &
      wind_speed, &
      u_const, &
      du_wind, &
      module_efficiency, &
      absorptance, &
      out, &
      detail) &
      bind(C, name="rm_solar_generic_linear_temperature") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: poa_global
      real(c_double), value :: temp_air
      real(c_double), value :: wind_speed
      real(c_double), value :: u_const
      real(c_double), value :: du_wind
      real(c_double), value :: module_efficiency
      real(c_double), value :: absorptance
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_generic_linear_temperature
    function rm_solar_generic_linear_temperature_f32( &
      poa_global, &
      temp_air, &
      wind_speed, &
      u_const, &
      du_wind, &
      module_efficiency, &
      absorptance, &
      out, &
      detail) &
      bind(C, name="rm_solar_generic_linear_temperature_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: poa_global
      real(c_float), value :: temp_air
      real(c_float), value :: wind_speed
      real(c_float), value :: u_const
      real(c_float), value :: du_wind
      real(c_float), value :: module_efficiency
      real(c_float), value :: absorptance
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_generic_linear_temperature_f32
    function rm_solar_boland_diffuse_fraction( &
      clearness_index, &
      a, &
      b, &
      out, &
      detail) &
      bind(C, name="rm_solar_boland_diffuse_fraction") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: clearness_index
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_boland_diffuse_fraction
    function rm_solar_boland_diffuse_fraction_f32( &
      clearness_index, &
      a, &
      b, &
      out, &
      detail) &
      bind(C, name="rm_solar_boland_diffuse_fraction_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: clearness_index
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_boland_diffuse_fraction_f32
    function rm_solar_boland( &
      ghi, &
      zenith, &
      dni_extra, &
      a, &
      b, &
      out, &
      detail) &
      bind(C, name="rm_solar_boland") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: ghi
      real(c_double), value :: zenith
      real(c_double), value :: dni_extra
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_solar_components), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_boland
    function rm_solar_boland_f32( &
      ghi, &
      zenith, &
      dni_extra, &
      a, &
      b, &
      out, &
      detail) &
      bind(C, name="rm_solar_boland_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: ghi
      real(c_float), value :: zenith
      real(c_float), value :: dni_extra
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_solar_components_f32), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_boland_f32
    function rm_solar_orgill_hollands_diffuse_fraction( &
      clearness_index, &
      out, &
      detail) &
      bind(C, name="rm_solar_orgill_hollands_diffuse_fraction") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: clearness_index
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_orgill_hollands_diffuse_fraction
    function rm_solar_orgill_hollands_diffuse_fraction_f32( &
      clearness_index, &
      out, &
      detail) &
      bind(C, name="rm_solar_orgill_hollands_diffuse_fraction_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: clearness_index
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_orgill_hollands_diffuse_fraction_f32
    function rm_solar_orgill_hollands( &
      ghi, &
      zenith, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_orgill_hollands") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: ghi
      real(c_double), value :: zenith
      real(c_double), value :: dni_extra
      type(rm_solar_components), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_orgill_hollands
    function rm_solar_orgill_hollands_f32( &
      ghi, &
      zenith, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_orgill_hollands_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: ghi
      real(c_float), value :: zenith
      real(c_float), value :: dni_extra
      type(rm_solar_components_f32), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_orgill_hollands_f32
    function rm_solar_closure_dni( &
      ghi, &
      dhi, &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_closure_dni") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: ghi
      real(c_double), value :: dhi
      real(c_double), value :: zenith
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_closure_dni
    function rm_solar_closure_dni_f32( &
      ghi, &
      dhi, &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_closure_dni_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: ghi
      real(c_float), value :: dhi
      real(c_float), value :: zenith
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_closure_dni_f32
    function rm_solar_closure_ghi( &
      dni, &
      dhi, &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_closure_ghi") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: dni
      real(c_double), value :: dhi
      real(c_double), value :: zenith
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_closure_ghi
    function rm_solar_closure_ghi_f32( &
      dni, &
      dhi, &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_closure_ghi_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: dni
      real(c_float), value :: dhi
      real(c_float), value :: zenith
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_closure_ghi_f32
    function rm_solar_closure_dhi( &
      ghi, &
      dni, &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_closure_dhi") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: ghi
      real(c_double), value :: dni
      real(c_double), value :: zenith
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_closure_dhi
    function rm_solar_closure_dhi_f32( &
      ghi, &
      dni, &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_closure_dhi_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: ghi
      real(c_float), value :: dni
      real(c_float), value :: zenith
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_closure_dhi_f32
    function rm_solar_clearsky_index( &
      ghi, &
      clearsky_ghi, &
      max_index, &
      out, &
      detail) &
      bind(C, name="rm_solar_clearsky_index") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: ghi
      real(c_double), value :: clearsky_ghi
      real(c_double), value :: max_index
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_clearsky_index
    function rm_solar_clearsky_index_f32( &
      ghi, &
      clearsky_ghi, &
      max_index, &
      out, &
      detail) &
      bind(C, name="rm_solar_clearsky_index_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: ghi
      real(c_float), value :: clearsky_ghi
      real(c_float), value :: max_index
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_clearsky_index_f32
    function rm_solar_airmass_kasten1966( &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_airmass_kasten1966") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: zenith
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_airmass_kasten1966
    function rm_solar_airmass_kasten1966_f32( &
      zenith, &
      out, &
      detail) &
      bind(C, name="rm_solar_airmass_kasten1966_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: zenith
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_airmass_kasten1966_f32
    function rm_solar_disc_kn( &
      kt, &
      airmass, &
      out, &
      detail) &
      bind(C, name="rm_solar_disc_kn") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: kt
      real(c_double), value :: airmass
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_disc_kn
    function rm_solar_disc_kn_f32( &
      kt, &
      airmass, &
      out, &
      detail) &
      bind(C, name="rm_solar_disc_kn_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: kt
      real(c_float), value :: airmass
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_disc_kn_f32
    function rm_solar_disc( &
      ghi, &
      zenith, &
      i0_normal, &
      airmass_absolute, &
      out, &
      detail) &
      bind(C, name="rm_solar_disc") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: ghi
      real(c_double), value :: zenith
      real(c_double), value :: i0_normal
      real(c_double), value :: airmass_absolute
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_disc
    function rm_solar_disc_f32( &
      ghi, &
      zenith, &
      i0_normal, &
      airmass_absolute, &
      out, &
      detail) &
      bind(C, name="rm_solar_disc_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: ghi
      real(c_float), value :: zenith
      real(c_float), value :: i0_normal
      real(c_float), value :: airmass_absolute
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_disc_f32
    function rm_solar_tracker_ideal_rotation( &
      solar_zenith, &
      solar_azimuth, &
      axis_tilt, &
      axis_azimuth, &
      out, &
      detail) &
      bind(C, name="rm_solar_tracker_ideal_rotation") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: solar_zenith
      real(c_double), value :: solar_azimuth
      real(c_double), value :: axis_tilt
      real(c_double), value :: axis_azimuth
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_tracker_ideal_rotation
    function rm_solar_tracker_ideal_rotation_f32( &
      solar_zenith, &
      solar_azimuth, &
      axis_tilt, &
      axis_azimuth, &
      out, &
      detail) &
      bind(C, name="rm_solar_tracker_ideal_rotation_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: solar_zenith
      real(c_float), value :: solar_azimuth
      real(c_float), value :: axis_tilt
      real(c_float), value :: axis_azimuth
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_tracker_ideal_rotation_f32
    function rm_solar_profile_angle( &
      solar_zenith, &
      solar_azimuth, &
      surface_azimuth, &
      out, &
      detail) &
      bind(C, name="rm_solar_profile_angle") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: solar_zenith
      real(c_double), value :: solar_azimuth
      real(c_double), value :: surface_azimuth
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_profile_angle
    function rm_solar_profile_angle_f32( &
      solar_zenith, &
      solar_azimuth, &
      surface_azimuth, &
      out, &
      detail) &
      bind(C, name="rm_solar_profile_angle_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: solar_zenith
      real(c_float), value :: solar_azimuth
      real(c_float), value :: surface_azimuth
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_profile_angle_f32
    function rm_solar_masking_angle( &
      surface_tilt, &
      gcr, &
      slant_height, &
      out, &
      detail) &
      bind(C, name="rm_solar_masking_angle") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: gcr
      real(c_double), value :: slant_height
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_masking_angle
    function rm_solar_masking_angle_f32( &
      surface_tilt, &
      gcr, &
      slant_height, &
      out, &
      detail) &
      bind(C, name="rm_solar_masking_angle_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: gcr
      real(c_float), value :: slant_height
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_masking_angle_f32
    function rm_solar_row_shaded_fraction( &
      profile_angle, &
      surface_tilt, &
      gcr, &
      out, &
      detail) &
      bind(C, name="rm_solar_row_shaded_fraction") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: profile_angle
      real(c_double), value :: surface_tilt
      real(c_double), value :: gcr
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_row_shaded_fraction
    function rm_solar_row_shaded_fraction_f32( &
      profile_angle, &
      surface_tilt, &
      gcr, &
      out, &
      detail) &
      bind(C, name="rm_solar_row_shaded_fraction_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: profile_angle
      real(c_float), value :: surface_tilt
      real(c_float), value :: gcr
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_row_shaded_fraction_f32
    function rm_solar_masked_sky_view_factor( &
      surface_tilt, &
      masking_angle, &
      out, &
      detail) &
      bind(C, name="rm_solar_masked_sky_view_factor") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: masking_angle
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_masked_sky_view_factor
    function rm_solar_masked_sky_view_factor_f32( &
      surface_tilt, &
      masking_angle, &
      out, &
      detail) &
      bind(C, name="rm_solar_masked_sky_view_factor_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: masking_angle
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_masked_sky_view_factor_f32
    function rm_solar_tracker_rotation( &
      solar_zenith, &
      solar_azimuth, &
      axis_tilt, &
      axis_azimuth, &
      max_angle, &
      gcr, &
      backtrack, &
      out, &
      detail) &
      bind(C, name="rm_solar_tracker_rotation") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: solar_zenith
      real(c_double), value :: solar_azimuth
      real(c_double), value :: axis_tilt
      real(c_double), value :: axis_azimuth
      real(c_double), value :: max_angle
      real(c_double), value :: gcr
      integer(c_int32_t), value :: backtrack
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_tracker_rotation
    function rm_solar_tracker_surface( &
      rotation, &
      axis_tilt, &
      axis_azimuth, &
      out, &
      detail) &
      bind(C, name="rm_solar_tracker_surface") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: rotation
      real(c_double), value :: axis_tilt
      real(c_double), value :: axis_azimuth
      type(rm_solar_surface_orientation), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_tracker_surface
    function rm_solar_tracker_rotation_f32( &
      solar_zenith, &
      solar_azimuth, &
      axis_tilt, &
      axis_azimuth, &
      max_angle, &
      gcr, &
      backtrack, &
      out, &
      detail) &
      bind(C, name="rm_solar_tracker_rotation_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: solar_zenith
      real(c_float), value :: solar_azimuth
      real(c_float), value :: axis_tilt
      real(c_float), value :: axis_azimuth
      real(c_float), value :: max_angle
      real(c_float), value :: gcr
      integer(c_int32_t), value :: backtrack
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_tracker_rotation_f32
    function rm_solar_tracker_surface_f32( &
      rotation, &
      axis_tilt, &
      axis_azimuth, &
      out, &
      detail) &
      bind(C, name="rm_solar_tracker_surface_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: rotation
      real(c_float), value :: axis_tilt
      real(c_float), value :: axis_azimuth
      type(rm_solar_surface_orientation_f32), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_tracker_surface_f32
    function rm_solar_schlick_iam( &
      aoi, &
      out, &
      detail) &
      bind(C, name="rm_solar_schlick_iam") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: aoi
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_schlick_iam
    function rm_solar_schlick_iam_f32( &
      aoi, &
      out, &
      detail) &
      bind(C, name="rm_solar_schlick_iam_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: aoi
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_schlick_iam_f32
    function rm_solar_hour_angle( &
      hours_ut, &
      longitude, &
      equation_of_time, &
      out, &
      detail) &
      bind(C, name="rm_solar_hour_angle") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: hours_ut
      real(c_double), value :: longitude
      real(c_double), value :: equation_of_time
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_hour_angle
    function rm_solar_hour_angle_f32( &
      hours_ut, &
      longitude, &
      equation_of_time, &
      out, &
      detail) &
      bind(C, name="rm_solar_hour_angle_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: hours_ut
      real(c_float), value :: longitude
      real(c_float), value :: equation_of_time
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_hour_angle_f32
    function rm_solar_sunset_hour_angle( &
      latitude, &
      declination, &
      out, &
      detail) &
      bind(C, name="rm_solar_sunset_hour_angle") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: latitude
      real(c_double), value :: declination
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_sunset_hour_angle
    function rm_solar_sunset_hour_angle_f32( &
      latitude, &
      declination, &
      out, &
      detail) &
      bind(C, name="rm_solar_sunset_hour_angle_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: latitude
      real(c_float), value :: declination
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_sunset_hour_angle_f32
    function rm_solar_delta_t( &
      year, &
      out, &
      detail) &
      bind(C, name="rm_solar_delta_t") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: year
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_delta_t
    function rm_solar_delta_t_f32( &
      year, &
      out, &
      detail) &
      bind(C, name="rm_solar_delta_t_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: year
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_delta_t_f32
    function rm_solar_daily_extraterrestrial_horizontal( &
      latitude, &
      declination, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_daily_extraterrestrial_horizontal") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: latitude
      real(c_double), value :: declination
      real(c_double), value :: dni_extra
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_daily_extraterrestrial_horizontal
    function rm_solar_daily_extraterrestrial_horizontal_f32( &
      latitude, &
      declination, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_daily_extraterrestrial_horizontal_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: latitude
      real(c_float), value :: declination
      real(c_float), value :: dni_extra
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_daily_extraterrestrial_horizontal_f32
    function rm_solar_reindl_sky_diffuse( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      dni, &
      ghi, &
      dhi, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_reindl_sky_diffuse") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: surface_azimuth
      real(c_double), value :: solar_zenith
      real(c_double), value :: solar_azimuth
      real(c_double), value :: dni
      real(c_double), value :: ghi
      real(c_double), value :: dhi
      real(c_double), value :: dni_extra
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_reindl_sky_diffuse
    function rm_solar_reindl_sky_diffuse_f32( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      dni, &
      ghi, &
      dhi, &
      dni_extra, &
      out, &
      detail) &
      bind(C, name="rm_solar_reindl_sky_diffuse_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: surface_azimuth
      real(c_float), value :: solar_zenith
      real(c_float), value :: solar_azimuth
      real(c_float), value :: dni
      real(c_float), value :: ghi
      real(c_float), value :: dhi
      real(c_float), value :: dni_extra
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_reindl_sky_diffuse_f32
    function rm_solar_perez_sky_diffuse( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      dni, &
      dhi, &
      dni_extra, &
      airmass_absolute, &
      out, &
      detail) &
      bind(C, name="rm_solar_perez_sky_diffuse") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: surface_azimuth
      real(c_double), value :: solar_zenith
      real(c_double), value :: solar_azimuth
      real(c_double), value :: dni
      real(c_double), value :: dhi
      real(c_double), value :: dni_extra
      real(c_double), value :: airmass_absolute
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_perez_sky_diffuse
    function rm_solar_perez_components( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      dni, &
      dhi, &
      dni_extra, &
      airmass_absolute, &
      out, &
      detail) &
      bind(C, name="rm_solar_perez_components") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: surface_azimuth
      real(c_double), value :: solar_zenith
      real(c_double), value :: solar_azimuth
      real(c_double), value :: dni
      real(c_double), value :: dhi
      real(c_double), value :: dni_extra
      real(c_double), value :: airmass_absolute
      type(rm_solar_perez_parts), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_perez_components
    function rm_solar_perez_sky_diffuse_f32( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      dni, &
      dhi, &
      dni_extra, &
      airmass_absolute, &
      out, &
      detail) &
      bind(C, name="rm_solar_perez_sky_diffuse_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: surface_azimuth
      real(c_float), value :: solar_zenith
      real(c_float), value :: solar_azimuth
      real(c_float), value :: dni
      real(c_float), value :: dhi
      real(c_float), value :: dni_extra
      real(c_float), value :: airmass_absolute
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_perez_sky_diffuse_f32
    function rm_solar_perez_components_f32( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      dni, &
      dhi, &
      dni_extra, &
      airmass_absolute, &
      out, &
      detail) &
      bind(C, name="rm_solar_perez_components_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: surface_azimuth
      real(c_float), value :: solar_zenith
      real(c_float), value :: solar_azimuth
      real(c_float), value :: dni
      real(c_float), value :: dhi
      real(c_float), value :: dni_extra
      real(c_float), value :: airmass_absolute
      type(rm_solar_perez_parts_f32), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_perez_components_f32
    function rm_solar_klucher_sky_diffuse( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      ghi, &
      dhi, &
      out, &
      detail) &
      bind(C, name="rm_solar_klucher_sky_diffuse") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: surface_azimuth
      real(c_double), value :: solar_zenith
      real(c_double), value :: solar_azimuth
      real(c_double), value :: ghi
      real(c_double), value :: dhi
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_klucher_sky_diffuse
    function rm_solar_klucher_sky_diffuse_f32( &
      surface_tilt, &
      surface_azimuth, &
      solar_zenith, &
      solar_azimuth, &
      ghi, &
      dhi, &
      out, &
      detail) &
      bind(C, name="rm_solar_klucher_sky_diffuse_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: surface_azimuth
      real(c_float), value :: solar_zenith
      real(c_float), value :: solar_azimuth
      real(c_float), value :: ghi
      real(c_float), value :: dhi
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_klucher_sky_diffuse_f32
    function rm_solar_king_sky_diffuse( &
      surface_tilt, &
      solar_zenith, &
      ghi, &
      dhi, &
      out, &
      detail) &
      bind(C, name="rm_solar_king_sky_diffuse") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: surface_tilt
      real(c_double), value :: solar_zenith
      real(c_double), value :: ghi
      real(c_double), value :: dhi
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_king_sky_diffuse
    function rm_solar_king_sky_diffuse_f32( &
      surface_tilt, &
      solar_zenith, &
      ghi, &
      dhi, &
      out, &
      detail) &
      bind(C, name="rm_solar_king_sky_diffuse_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: surface_tilt
      real(c_float), value :: solar_zenith
      real(c_float), value :: ghi
      real(c_float), value :: dhi
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_king_sky_diffuse_f32
    function rm_solar_sun_rise_transit_set( &
      jd_0h_ut, &
      delta_t, &
      site, &
      out, &
      detail) &
      bind(C, name="rm_solar_sun_rise_transit_set") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: jd_0h_ut
      real(c_double), value :: delta_t
      type(rm_solar_site), intent(in) :: site
      type(rm_solar_sun_times), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_sun_rise_transit_set
    function rm_solar_panel_energy_day( &
      year, &
      month, &
      day, &
      utc_offset_hours, &
      site, &
      panel, &
      sky, &
      steps, &
      out, &
      detail) &
      bind(C, name="rm_solar_panel_energy_day") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_int32_t), value :: year
      integer(c_int32_t), value :: month
      integer(c_int32_t), value :: day
      real(c_double), value :: utc_offset_hours
      type(rm_solar_site), intent(in) :: site
      type(rm_solar_panel), intent(in) :: panel
      type(rm_solar_clear_sky), intent(in) :: sky
      integer(c_int32_t), value :: steps
      type(rm_solar_panel_energy_day_record), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_panel_energy_day
    function rm_solar_analytic_sun_position( &
      latitude, &
      declination, &
      hour_angle, &
      out, &
      detail) &
      bind(C, name="rm_solar_analytic_sun_position") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: latitude
      real(c_double), value :: declination
      real(c_double), value :: hour_angle
      type(rm_solar_analytic_position), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_analytic_sun_position
    function rm_solar_sapm_iam( &
      aoi, &
      b, &
      out, &
      detail) &
      bind(C, name="rm_solar_sapm_iam") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: aoi
      real(c_double), intent(in) :: b(*)
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_sapm_iam
    function rm_solar_table_iam( &
      aoi, &
      angles, &
      angles_len, &
      values, &
      values_len, &
      out, &
      detail) &
      bind(C, name="rm_solar_table_iam") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: aoi
      real(c_double), intent(in) :: angles(*)
      integer(c_int32_t), value :: angles_len
      real(c_double), intent(in) :: values(*)
      integer(c_int32_t), value :: values_len
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_table_iam
    function rm_solar_analytic_sun_position_f32( &
      latitude, &
      declination, &
      hour_angle, &
      out, &
      detail) &
      bind(C, name="rm_solar_analytic_sun_position_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: latitude
      real(c_float), value :: declination
      real(c_float), value :: hour_angle
      type(rm_solar_analytic_position_f32), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_analytic_sun_position_f32
    function rm_solar_sapm_iam_f32( &
      aoi, &
      b, &
      out, &
      detail) &
      bind(C, name="rm_solar_sapm_iam_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: aoi
      real(c_float), intent(in) :: b(*)
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_sapm_iam_f32
    function rm_solar_table_iam_f32( &
      aoi, &
      angles, &
      angles_len, &
      values, &
      values_len, &
      out, &
      detail) &
      bind(C, name="rm_solar_table_iam_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: aoi
      real(c_float), intent(in) :: angles(*)
      integer(c_int32_t), value :: angles_len
      real(c_float), intent(in) :: values(*)
      integer(c_int32_t), value :: values_len
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_table_iam_f32
    function rm_solar_desoto_parameters( &
      s, &
      t_cell, &
      alpha_sc, &
      a_ref, &
      il_ref, &
      i0_ref, &
      rsh_ref, &
      rs, &
      eg_ref, &
      deg_dt, &
      out, &
      detail) &
      bind(C, name="rm_solar_desoto_parameters") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: s
      real(c_double), value :: t_cell
      real(c_double), value :: alpha_sc
      real(c_double), value :: a_ref
      real(c_double), value :: il_ref
      real(c_double), value :: i0_ref
      real(c_double), value :: rsh_ref
      real(c_double), value :: rs
      real(c_double), value :: eg_ref
      real(c_double), value :: deg_dt
      type(rm_solar_desoto), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_desoto_parameters
    function rm_solar_desoto_parameters_f32( &
      s, &
      t_cell, &
      alpha_sc, &
      a_ref, &
      il_ref, &
      i0_ref, &
      rsh_ref, &
      rs, &
      eg_ref, &
      deg_dt, &
      out, &
      detail) &
      bind(C, name="rm_solar_desoto_parameters_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: s
      real(c_float), value :: t_cell
      real(c_float), value :: alpha_sc
      real(c_float), value :: a_ref
      real(c_float), value :: il_ref
      real(c_float), value :: i0_ref
      real(c_float), value :: rsh_ref
      real(c_float), value :: rs
      real(c_float), value :: eg_ref
      real(c_float), value :: deg_dt
      type(rm_solar_desoto_f32), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_desoto_parameters_f32
    function rm_solar_current_at_voltage( &
      v, &
      il, &
      i0, &
      a, &
      rs, &
      rsh, &
      out, &
      detail) &
      bind(C, name="rm_solar_current_at_voltage") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: v
      real(c_double), value :: il
      real(c_double), value :: i0
      real(c_double), value :: a
      real(c_double), value :: rs
      real(c_double), value :: rsh
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_current_at_voltage
    function rm_solar_current_at_voltage_f32( &
      v, &
      il, &
      i0, &
      a, &
      rs, &
      rsh, &
      out, &
      detail) &
      bind(C, name="rm_solar_current_at_voltage_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: v
      real(c_float), value :: il
      real(c_float), value :: i0
      real(c_float), value :: a
      real(c_float), value :: rs
      real(c_float), value :: rsh
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_current_at_voltage_f32
    function rm_solar_voltage_at_current( &
      i, &
      il, &
      i0, &
      a, &
      rs, &
      rsh, &
      out, &
      detail) &
      bind(C, name="rm_solar_voltage_at_current") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: i
      real(c_double), value :: il
      real(c_double), value :: i0
      real(c_double), value :: a
      real(c_double), value :: rs
      real(c_double), value :: rsh
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_voltage_at_current
    function rm_solar_voltage_at_current_f32( &
      i, &
      il, &
      i0, &
      a, &
      rs, &
      rsh, &
      out, &
      detail) &
      bind(C, name="rm_solar_voltage_at_current_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: i
      real(c_float), value :: il
      real(c_float), value :: i0
      real(c_float), value :: a
      real(c_float), value :: rs
      real(c_float), value :: rsh
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_voltage_at_current_f32
    function rm_solar_open_circuit_voltage( &
      il, &
      i0, &
      a, &
      rs, &
      rsh, &
      out, &
      detail) &
      bind(C, name="rm_solar_open_circuit_voltage") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: il
      real(c_double), value :: i0
      real(c_double), value :: a
      real(c_double), value :: rs
      real(c_double), value :: rsh
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_open_circuit_voltage
    function rm_solar_open_circuit_voltage_f32( &
      il, &
      i0, &
      a, &
      rs, &
      rsh, &
      out, &
      detail) &
      bind(C, name="rm_solar_open_circuit_voltage_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: il
      real(c_float), value :: i0
      real(c_float), value :: a
      real(c_float), value :: rs
      real(c_float), value :: rsh
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_open_circuit_voltage_f32
    function rm_solar_short_circuit_current( &
      il, &
      i0, &
      a, &
      rs, &
      rsh, &
      out, &
      detail) &
      bind(C, name="rm_solar_short_circuit_current") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: il
      real(c_double), value :: i0
      real(c_double), value :: a
      real(c_double), value :: rs
      real(c_double), value :: rsh
      real(c_double), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_short_circuit_current
    function rm_solar_short_circuit_current_f32( &
      il, &
      i0, &
      a, &
      rs, &
      rsh, &
      out, &
      detail) &
      bind(C, name="rm_solar_short_circuit_current_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: il
      real(c_float), value :: i0
      real(c_float), value :: a
      real(c_float), value :: rs
      real(c_float), value :: rsh
      real(c_float), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_short_circuit_current_f32
    function rm_solar_max_power_point( &
      il, &
      i0, &
      a, &
      rs, &
      rsh, &
      out, &
      detail) &
      bind(C, name="rm_solar_max_power_point") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: il
      real(c_double), value :: i0
      real(c_double), value :: a
      real(c_double), value :: rs
      real(c_double), value :: rsh
      type(rm_solar_max_power), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_max_power_point
    function rm_solar_max_power_point_f32( &
      il, &
      i0, &
      a, &
      rs, &
      rsh, &
      out, &
      detail) &
      bind(C, name="rm_solar_max_power_point_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), value :: il
      real(c_float), value :: i0
      real(c_float), value :: a
      real(c_float), value :: rs
      real(c_float), value :: rsh
      type(rm_solar_max_power_f32), intent(out) :: out
      type(rm_solar_error_detail), optional, intent(inout) :: detail
    end function rm_solar_max_power_point_f32
    function c_error_kind(code) bind(C, name="rm_solar_error_kind") result(kind)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_error_kind
    function c_error_kind_name(code) bind(C, name="rm_solar_error_kind_name") result(text)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: text
    end function c_error_kind_name
    function c_version() bind(C, name="rm_solar_version") result(text)
      import
      type(c_ptr) :: text
    end function c_version
  end interface
  public :: c_error_kind, c_error_kind_name, c_version
  public :: rm_solar_desoto_parameters
  public :: rm_solar_desoto_parameters_f32
  public :: rm_solar_current_at_voltage
  public :: rm_solar_current_at_voltage_f32
  public :: rm_solar_voltage_at_current
  public :: rm_solar_voltage_at_current_f32
  public :: rm_solar_open_circuit_voltage
  public :: rm_solar_open_circuit_voltage_f32
  public :: rm_solar_short_circuit_current
  public :: rm_solar_short_circuit_current_f32
  public :: rm_solar_max_power_point
  public :: rm_solar_max_power_point_f32

  public :: rm_solar_julian_day, rm_solar_unix_to_julian_day, rm_solar_spa_geocentric
  public :: rm_solar_spa_topocentric, rm_solar_solar_position, rm_solar_cos_angle_of_incidence
  public :: rm_solar_cos_angle_of_incidence_f32, rm_solar_relative_air_mass, rm_solar_relative_air_mass_f32
  public :: rm_solar_absolute_air_mass, rm_solar_absolute_air_mass_f32, rm_solar_extraterrestrial_irradiance
  public :: rm_solar_extraterrestrial_irradiance_f32, rm_solar_haurwitz_ghi, rm_solar_haurwitz_ghi_f32
  public :: rm_solar_ineichen_perez, rm_solar_ineichen_perez_f32, rm_solar_clearness_index
  public :: rm_solar_clearness_index_f32, rm_solar_erbs_diffuse_fraction, rm_solar_erbs_diffuse_fraction_f32
  public :: rm_solar_erbs, rm_solar_erbs_f32, rm_solar_isotropic_sky_diffuse
  public :: rm_solar_isotropic_sky_diffuse_f32, rm_solar_ground_diffuse, rm_solar_ground_diffuse_f32
  public :: rm_solar_beam_component, rm_solar_beam_component_f32, rm_solar_hay_davies_sky_diffuse
  public :: rm_solar_hay_davies_sky_diffuse_f32, rm_solar_ashrae_iam, rm_solar_ashrae_iam_f32
  public :: rm_solar_martin_ruiz_iam, rm_solar_martin_ruiz_iam_f32, rm_solar_physical_iam
  public :: rm_solar_physical_iam_f32, rm_solar_sandia_module_temperature, rm_solar_sandia_module_temperature_f32
  public :: rm_solar_sandia_cell_temperature, rm_solar_sandia_cell_temperature_f32, rm_solar_faiman_temperature
  public :: rm_solar_faiman_temperature_f32, rm_solar_pvsyst_temperature, rm_solar_pvsyst_temperature_f32
  public :: rm_solar_ross_temperature, rm_solar_ross_temperature_f32, rm_solar_noct_simple_temperature
  public :: rm_solar_noct_simple_temperature_f32, rm_solar_generic_linear_temperature, rm_solar_generic_linear_temperature_f32
  public :: rm_solar_boland_diffuse_fraction, rm_solar_boland_diffuse_fraction_f32, rm_solar_boland
  public :: rm_solar_boland_f32, rm_solar_orgill_hollands_diffuse_fraction, rm_solar_orgill_hollands_diffuse_fraction_f32
  public :: rm_solar_orgill_hollands, rm_solar_orgill_hollands_f32, rm_solar_closure_dni
  public :: rm_solar_closure_dni_f32, rm_solar_closure_ghi, rm_solar_closure_ghi_f32
  public :: rm_solar_closure_dhi, rm_solar_closure_dhi_f32, rm_solar_clearsky_index
  public :: rm_solar_clearsky_index_f32, rm_solar_tracker_ideal_rotation, rm_solar_tracker_ideal_rotation_f32
  public :: rm_solar_airmass_kasten1966, rm_solar_airmass_kasten1966_f32, rm_solar_disc_kn
  public :: rm_solar_disc_kn_f32, rm_solar_disc, rm_solar_disc_f32
  public :: rm_solar_profile_angle, rm_solar_profile_angle_f32, rm_solar_masking_angle
  public :: rm_solar_masking_angle_f32, rm_solar_row_shaded_fraction, rm_solar_row_shaded_fraction_f32
  public :: rm_solar_masked_sky_view_factor, rm_solar_masked_sky_view_factor_f32, rm_solar_tracker_rotation
  public :: rm_solar_tracker_surface, rm_solar_tracker_rotation_f32, rm_solar_tracker_surface_f32
  public :: rm_solar_schlick_iam, rm_solar_schlick_iam_f32, rm_solar_hour_angle
  public :: rm_solar_hour_angle_f32, rm_solar_sunset_hour_angle, rm_solar_sunset_hour_angle_f32
  public :: rm_solar_delta_t, rm_solar_delta_t_f32
  public :: rm_solar_daily_extraterrestrial_horizontal, rm_solar_daily_extraterrestrial_horizontal_f32, rm_solar_reindl_sky_diffuse
  public :: rm_solar_reindl_sky_diffuse_f32, rm_solar_klucher_sky_diffuse, rm_solar_klucher_sky_diffuse_f32
  public :: rm_solar_perez_sky_diffuse, rm_solar_perez_sky_diffuse_f32, rm_solar_perez_components
  public :: rm_solar_perez_components_f32
  public :: rm_solar_king_sky_diffuse, rm_solar_king_sky_diffuse_f32, rm_solar_sun_rise_transit_set
  public :: rm_solar_panel_energy_day
  public :: rm_solar_analytic_sun_position, rm_solar_sapm_iam, rm_solar_table_iam
  public :: rm_solar_analytic_sun_position_f32, rm_solar_sapm_iam_f32, rm_solar_table_iam_f32

contains

  ! Copy a C text (ends with a zero byte) to a Fortran string.
  function from_c(text) result(s)
    type(c_ptr), intent(in) :: text
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(text)) then
      s = ''
      return
    end if
    call c_f_pointer(text, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(chars(1:n), s)
  end function from_c

  ! The short name of an error status, for example "invalid_input".
  function rm_solar_error_name(status) result(s)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: s
    s = from_c(c_error_kind_name(status))
  end function rm_solar_error_name

  ! The version of the C library.
  function rm_solar_version_string() result(s)
    character(len=:), allocatable :: s
    s = from_c(c_version())
  end function rm_solar_version_string

  ! The name of the argument that an error detail reports (a Fortran string).
  function rm_solar_field_string(detail) result(s)
    type(rm_solar_error_detail), intent(in) :: detail
    character(len=:), allocatable :: s
    integer :: n
    n = 0
    do while (n < 32)
      if (detail%field(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(detail%field(1:n), s)
  end function rm_solar_field_string

end module ricemath_solar
