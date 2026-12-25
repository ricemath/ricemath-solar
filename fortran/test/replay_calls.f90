! Replays the rows of the native fixture results through the Fortran binding.
module replay_calls
  use, intrinsic :: iso_c_binding
  use ricemath_solar
  implicit none
  integer, parameter :: n_names = 60
  character(len=40), parameter :: names(n_names) = [character(len=40) :: &
    "julian_day", &
    "unix_to_julian_day", &
    "spa_geocentric", &
    "spa_topocentric", &
    "solar_position", &
    "cos_angle_of_incidence", &
    "relative_air_mass", &
    "absolute_air_mass", &
    "extraterrestrial_irradiance", &
    "haurwitz_ghi", &
    "ineichen_perez", &
    "clearness_index", &
    "erbs_diffuse_fraction", &
    "erbs", &
    "isotropic_sky_diffuse", &
    "ground_diffuse", &
    "beam_component", &
    "hay_davies_sky_diffuse", &
    "ashrae_iam", &
    "martin_ruiz_iam", &
    "physical_iam", &
    "sandia_module_temperature", &
    "sandia_cell_temperature", &
    "faiman_temperature", &
    "pvsyst_temperature", &
    "ross_temperature", &
    "noct_simple_temperature", &
    "generic_linear_temperature", &
    "boland_diffuse_fraction", &
    "boland", &
    "orgill_hollands_diffuse_fraction", &
    "orgill_hollands", &
    "closure_dni", &
    "closure_ghi", &
    "closure_dhi", &
    "clearsky_index", &
    "tracker_ideal_rotation", &
    "tracker_rotation", &
    "tracker_surface", &
    "profile_angle", &
    "masking_angle", &
    "row_shaded_fraction", &
    "masked_sky_view_factor", &
    "schlick_iam", &
    "sapm_iam", &
    "table_iam", &
    "sun_rise_transit_set", &
    "hour_angle", &
    "analytic_sun_position", &
    "sunset_hour_angle", &
    "daily_extraterrestrial_horizontal", &
    "reindl_sky_diffuse", &
    "klucher_sky_diffuse", &
    "king_sky_diffuse", &
    "delta_t", &
    "-", &
    "-", &
    "airmass_kasten1966", &
    "disc_kn", &
    "disc"]

contains

  ! Call the function "name" (suffix _f32 for the single precision one) with the arguments a.
  subroutine call_one(name, a, r, nres, status, det, known)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(out) :: r(:)
    integer, intent(out) :: nres
    integer(c_int32_t), intent(out) :: status
    type(rm_solar_error_detail), intent(inout) :: det
    logical, intent(out) :: known
    known = .true.
    nres = 0
    r = 0.0_c_double
    status = 0
    select case (name)
    case ("julian_day")
      block
        real(c_double) :: o_out
        status = rm_solar_julian_day( &
          nint(a(1), c_int32_t), &
          nint(a(2), c_int32_t), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("unix_to_julian_day")
      block
        real(c_double) :: o_out
        status = rm_solar_unix_to_julian_day( &
          a(1), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("spa_geocentric")
      block
        type(rm_solar_geocentric) :: o_out
        status = rm_solar_spa_geocentric( &
          a(1), &
          a(2), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%heliocentric_longitude, c_double)
          r(2) = real(o_out%heliocentric_latitude, c_double)
          r(3) = real(o_out%radius_vector, c_double)
          r(4) = real(o_out%nutation_longitude, c_double)
          r(5) = real(o_out%nutation_obliquity, c_double)
          r(6) = real(o_out%true_obliquity, c_double)
          r(7) = real(o_out%apparent_longitude, c_double)
          r(8) = real(o_out%apparent_sidereal_time, c_double)
          r(9) = real(o_out%right_ascension, c_double)
          r(10) = real(o_out%declination, c_double)
          r(11) = real(o_out%equation_of_time, c_double)
          nres = 11
        end if
      end block
    case ("spa_topocentric")
      block
        type(rm_solar_geocentric) :: s_geocentric
        type(rm_solar_site) :: s_site
        type(rm_solar_topocentric) :: o_out
        s_geocentric%heliocentric_longitude = a(1)
        s_geocentric%heliocentric_latitude = a(2)
        s_geocentric%radius_vector = a(3)
        s_geocentric%nutation_longitude = a(4)
        s_geocentric%nutation_obliquity = a(5)
        s_geocentric%true_obliquity = a(6)
        s_geocentric%apparent_longitude = a(7)
        s_geocentric%apparent_sidereal_time = a(8)
        s_geocentric%right_ascension = a(9)
        s_geocentric%declination = a(10)
        s_geocentric%equation_of_time = a(11)
        s_site%latitude = a(12)
        s_site%longitude = a(13)
        s_site%elevation = a(14)
        s_site%pressure = a(15)
        s_site%temperature = a(16)
        s_site%atmospheric_refraction = a(17)
        status = rm_solar_spa_topocentric( &
          s_geocentric, &
          s_site, &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%hour_angle, c_double)
          r(2) = real(o_out%right_ascension, c_double)
          r(3) = real(o_out%declination, c_double)
          r(4) = real(o_out%elevation_uncorrected, c_double)
          r(5) = real(o_out%elevation, c_double)
          r(6) = real(o_out%zenith, c_double)
          r(7) = real(o_out%azimuth, c_double)
          nres = 7
        end if
      end block
    case ("solar_position")
      block
        type(rm_solar_site) :: s_site
        type(rm_solar_topocentric) :: o_out
        s_site%latitude = a(3)
        s_site%longitude = a(4)
        s_site%elevation = a(5)
        s_site%pressure = a(6)
        s_site%temperature = a(7)
        s_site%atmospheric_refraction = a(8)
        status = rm_solar_solar_position( &
          a(1), &
          a(2), &
          s_site, &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%hour_angle, c_double)
          r(2) = real(o_out%right_ascension, c_double)
          r(3) = real(o_out%declination, c_double)
          r(4) = real(o_out%elevation_uncorrected, c_double)
          r(5) = real(o_out%elevation, c_double)
          r(6) = real(o_out%zenith, c_double)
          r(7) = real(o_out%azimuth, c_double)
          nres = 7
        end if
      end block
    case ("cos_angle_of_incidence")
      block
        real(c_double) :: o_out
        status = rm_solar_cos_angle_of_incidence( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("cos_angle_of_incidence_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_cos_angle_of_incidence_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("relative_air_mass")
      block
        real(c_double) :: o_out
        status = rm_solar_relative_air_mass( &
          a(1), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("relative_air_mass_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_relative_air_mass_f32( &
          real(a(1), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("absolute_air_mass")
      block
        real(c_double) :: o_out
        status = rm_solar_absolute_air_mass( &
          a(1), &
          a(2), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("absolute_air_mass_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_absolute_air_mass_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("extraterrestrial_irradiance")
      block
        real(c_double) :: o_out
        status = rm_solar_extraterrestrial_irradiance( &
          a(1), &
          a(2), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("extraterrestrial_irradiance_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_extraterrestrial_irradiance_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("haurwitz_ghi")
      block
        real(c_double) :: o_out
        status = rm_solar_haurwitz_ghi( &
          a(1), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("haurwitz_ghi_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_haurwitz_ghi_f32( &
          real(a(1), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("ineichen_perez")
      block
        type(rm_solar_components) :: o_out
        status = rm_solar_ineichen_perez( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%ghi, c_double)
          r(2) = real(o_out%dni, c_double)
          r(3) = real(o_out%dhi, c_double)
          nres = 3
        end if
      end block
    case ("ineichen_perez_f32")
      block
        type(rm_solar_components_f32) :: o_out
        status = rm_solar_ineichen_perez_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%ghi, c_double)
          r(2) = real(o_out%dni, c_double)
          r(3) = real(o_out%dhi, c_double)
          nres = 3
        end if
      end block
    case ("clearness_index")
      block
        real(c_double) :: o_out
        status = rm_solar_clearness_index( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("clearness_index_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_clearness_index_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("erbs_diffuse_fraction")
      block
        real(c_double) :: o_out
        status = rm_solar_erbs_diffuse_fraction( &
          a(1), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("erbs_diffuse_fraction_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_erbs_diffuse_fraction_f32( &
          real(a(1), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("erbs")
      block
        type(rm_solar_components) :: o_out
        status = rm_solar_erbs( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%ghi, c_double)
          r(2) = real(o_out%dni, c_double)
          r(3) = real(o_out%dhi, c_double)
          nres = 3
        end if
      end block
    case ("erbs_f32")
      block
        type(rm_solar_components_f32) :: o_out
        status = rm_solar_erbs_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%ghi, c_double)
          r(2) = real(o_out%dni, c_double)
          r(3) = real(o_out%dhi, c_double)
          nres = 3
        end if
      end block
    case ("isotropic_sky_diffuse")
      block
        real(c_double) :: o_out
        status = rm_solar_isotropic_sky_diffuse( &
          a(1), &
          a(2), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("isotropic_sky_diffuse_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_isotropic_sky_diffuse_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("ground_diffuse")
      block
        real(c_double) :: o_out
        status = rm_solar_ground_diffuse( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("ground_diffuse_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_ground_diffuse_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("beam_component")
      block
        real(c_double) :: o_out
        status = rm_solar_beam_component( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("beam_component_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_beam_component_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("hay_davies_sky_diffuse")
      block
        real(c_double) :: o_out
        status = rm_solar_hay_davies_sky_diffuse( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          a(6), &
          a(7), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("hay_davies_sky_diffuse_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_hay_davies_sky_diffuse_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          real(a(6), c_float), &
          real(a(7), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("ashrae_iam")
      block
        real(c_double) :: o_out
        status = rm_solar_ashrae_iam( &
          a(1), &
          a(2), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("ashrae_iam_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_ashrae_iam_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("martin_ruiz_iam")
      block
        real(c_double) :: o_out
        status = rm_solar_martin_ruiz_iam( &
          a(1), &
          a(2), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("martin_ruiz_iam_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_martin_ruiz_iam_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("physical_iam")
      block
        real(c_double) :: o_out
        status = rm_solar_physical_iam( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("physical_iam_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_physical_iam_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("sandia_module_temperature")
      block
        real(c_double) :: o_out
        status = rm_solar_sandia_module_temperature( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("sandia_module_temperature_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_sandia_module_temperature_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("sandia_cell_temperature")
      block
        real(c_double) :: o_out
        status = rm_solar_sandia_cell_temperature( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          a(6), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("sandia_cell_temperature_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_sandia_cell_temperature_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          real(a(6), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("faiman_temperature")
      block
        real(c_double) :: o_out
        status = rm_solar_faiman_temperature( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("faiman_temperature_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_faiman_temperature_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("pvsyst_temperature")
      block
        real(c_double) :: o_out
        status = rm_solar_pvsyst_temperature( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          a(6), &
          a(7), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("pvsyst_temperature_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_pvsyst_temperature_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          real(a(6), c_float), &
          real(a(7), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("ross_temperature")
      block
        real(c_double) :: o_out
        status = rm_solar_ross_temperature( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("ross_temperature_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_ross_temperature_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("noct_simple_temperature")
      block
        real(c_double) :: o_out
        status = rm_solar_noct_simple_temperature( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("noct_simple_temperature_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_noct_simple_temperature_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("generic_linear_temperature")
      block
        real(c_double) :: o_out
        status = rm_solar_generic_linear_temperature( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          a(6), &
          a(7), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("generic_linear_temperature_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_generic_linear_temperature_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          real(a(6), c_float), &
          real(a(7), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("boland_diffuse_fraction")
      block
        real(c_double) :: o_out
        status = rm_solar_boland_diffuse_fraction( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("boland_diffuse_fraction_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_boland_diffuse_fraction_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("boland")
      block
        type(rm_solar_components) :: o_out
        status = rm_solar_boland( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%ghi, c_double)
          r(2) = real(o_out%dni, c_double)
          r(3) = real(o_out%dhi, c_double)
          nres = 3
        end if
      end block
    case ("boland_f32")
      block
        type(rm_solar_components_f32) :: o_out
        status = rm_solar_boland_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%ghi, c_double)
          r(2) = real(o_out%dni, c_double)
          r(3) = real(o_out%dhi, c_double)
          nres = 3
        end if
      end block
    case ("orgill_hollands_diffuse_fraction")
      block
        real(c_double) :: o_out
        status = rm_solar_orgill_hollands_diffuse_fraction( &
          a(1), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("orgill_hollands_diffuse_fraction_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_orgill_hollands_diffuse_fraction_f32( &
          real(a(1), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("orgill_hollands")
      block
        type(rm_solar_components) :: o_out
        status = rm_solar_orgill_hollands( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%ghi, c_double)
          r(2) = real(o_out%dni, c_double)
          r(3) = real(o_out%dhi, c_double)
          nres = 3
        end if
      end block
    case ("orgill_hollands_f32")
      block
        type(rm_solar_components_f32) :: o_out
        status = rm_solar_orgill_hollands_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%ghi, c_double)
          r(2) = real(o_out%dni, c_double)
          r(3) = real(o_out%dhi, c_double)
          nres = 3
        end if
      end block
    case ("closure_dni")
      block
        real(c_double) :: o_out
        status = rm_solar_closure_dni( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("closure_dni_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_closure_dni_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("closure_ghi")
      block
        real(c_double) :: o_out
        status = rm_solar_closure_ghi( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("closure_ghi_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_closure_ghi_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("closure_dhi")
      block
        real(c_double) :: o_out
        status = rm_solar_closure_dhi( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("closure_dhi_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_closure_dhi_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("clearsky_index")
      block
        real(c_double) :: o_out
        status = rm_solar_clearsky_index( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("clearsky_index_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_clearsky_index_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("tracker_ideal_rotation")
      block
        real(c_double) :: o_out
        status = rm_solar_tracker_ideal_rotation( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("tracker_ideal_rotation_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_tracker_ideal_rotation_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("profile_angle")
      block
        real(c_double) :: o_out
        status = rm_solar_profile_angle( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("profile_angle_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_profile_angle_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("masking_angle")
      block
        real(c_double) :: o_out
        status = rm_solar_masking_angle( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("masking_angle_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_masking_angle_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("row_shaded_fraction")
      block
        real(c_double) :: o_out
        status = rm_solar_row_shaded_fraction( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("row_shaded_fraction_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_row_shaded_fraction_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("masked_sky_view_factor")
      block
        real(c_double) :: o_out
        status = rm_solar_masked_sky_view_factor( &
          a(1), &
          a(2), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("masked_sky_view_factor_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_masked_sky_view_factor_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("tracker_rotation")
      block
        real(c_double) :: o_out
        status = rm_solar_tracker_rotation( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          a(6), &
          nint(a(7), c_int32_t), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("tracker_surface")
      block
        type(rm_solar_surface_orientation) :: o_out
        status = rm_solar_tracker_surface( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%surface_tilt, c_double)
          r(2) = real(o_out%surface_azimuth, c_double)
          nres = 2
        end if
      end block
    case ("tracker_rotation_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_tracker_rotation_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          real(a(6), c_float), &
          nint(a(7), c_int32_t), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("tracker_surface_f32")
      block
        type(rm_solar_surface_orientation_f32) :: o_out
        status = rm_solar_tracker_surface_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%surface_tilt, c_double)
          r(2) = real(o_out%surface_azimuth, c_double)
          nres = 2
        end if
      end block
    case ("schlick_iam")
      block
        real(c_double) :: o_out
        status = rm_solar_schlick_iam( &
          a(1), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("schlick_iam_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_schlick_iam_f32( &
          real(a(1), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("hour_angle")
      block
        real(c_double) :: o_out
        status = rm_solar_hour_angle( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("hour_angle_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_hour_angle_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("sunset_hour_angle")
      block
        real(c_double) :: o_out
        status = rm_solar_sunset_hour_angle( &
          a(1), &
          a(2), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("sunset_hour_angle_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_sunset_hour_angle_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("daily_extraterrestrial_horizontal")
      block
        real(c_double) :: o_out
        status = rm_solar_daily_extraterrestrial_horizontal( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("daily_extraterrestrial_horizontal_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_daily_extraterrestrial_horizontal_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("reindl_sky_diffuse")
      block
        real(c_double) :: o_out
        status = rm_solar_reindl_sky_diffuse( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          a(6), &
          a(7), &
          a(8), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("reindl_sky_diffuse_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_reindl_sky_diffuse_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          real(a(6), c_float), &
          real(a(7), c_float), &
          real(a(8), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("klucher_sky_diffuse")
      block
        real(c_double) :: o_out
        status = rm_solar_klucher_sky_diffuse( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          a(5), &
          a(6), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("klucher_sky_diffuse_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_klucher_sky_diffuse_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          real(a(5), c_float), &
          real(a(6), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("airmass_kasten1966")
      block
        real(c_double) :: o_out
        status = rm_solar_airmass_kasten1966( &
          a(1), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("airmass_kasten1966_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_airmass_kasten1966_f32( &
          real(a(1), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("disc_kn")
      block
        real(c_double) :: o_out
        status = rm_solar_disc_kn( &
          a(1), &
          a(2), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("disc_kn_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_disc_kn_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("disc")
      block
        real(c_double) :: o_out
        status = rm_solar_disc( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("disc_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_disc_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("delta_t")
      block
        real(c_double) :: o_out
        status = rm_solar_delta_t( &
          a(1), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("delta_t_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_delta_t_f32( &
          real(a(1), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("king_sky_diffuse")
      block
        real(c_double) :: o_out
        status = rm_solar_king_sky_diffuse( &
          a(1), &
          a(2), &
          a(3), &
          a(4), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("king_sky_diffuse_f32")
      block
        real(c_float) :: o_out
        status = rm_solar_king_sky_diffuse_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          real(a(4), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("sun_rise_transit_set")
      block
        type(rm_solar_site) :: s_site
        type(rm_solar_sun_times) :: o_out
        s_site%latitude = a(3)
        s_site%longitude = a(4)
        s_site%elevation = a(5)
        s_site%pressure = a(6)
        s_site%temperature = a(7)
        s_site%atmospheric_refraction = a(8)
        status = rm_solar_sun_rise_transit_set( &
          a(1), &
          a(2), &
          s_site, &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%transit, c_double)
          r(2) = real(o_out%sunrise, c_double)
          r(3) = real(o_out%sunset, c_double)
          nres = 3
        end if
      end block
    case ("analytic_sun_position")
      block
        type(rm_solar_analytic_position) :: o_out
        status = rm_solar_analytic_sun_position( &
          a(1), &
          a(2), &
          a(3), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%zenith, c_double)
          r(2) = real(o_out%azimuth, c_double)
          nres = 2
        end if
      end block
    case ("sapm_iam")
      block
        real(c_double), allocatable :: v_b(:)
        real(c_double) :: o_out
        allocate (v_b(size(a) - 1))
        v_b = a(2:)
        status = rm_solar_sapm_iam( &
          a(1), &
          v_b, &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("table_iam")
      block
        real(c_double), allocatable :: v_angles(:)
        integer :: m
        real(c_double), allocatable :: v_values(:)
        real(c_double) :: o_out
        m = (size(a) - 1) / 2
        allocate (v_angles(m))
        v_angles = a(2:1 + m)
        allocate (v_values(m))
        v_values = a(2 + m:)
        status = rm_solar_table_iam( &
          a(1), &
          v_angles, &
          int(m, c_int32_t), &
          v_values, &
          int(m, c_int32_t), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("analytic_sun_position_f32")
      block
        type(rm_solar_analytic_position_f32) :: o_out
        status = rm_solar_analytic_sun_position_f32( &
          real(a(1), c_float), &
          real(a(2), c_float), &
          real(a(3), c_float), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out%zenith, c_double)
          r(2) = real(o_out%azimuth, c_double)
          nres = 2
        end if
      end block
    case ("sapm_iam_f32")
      block
        real(c_float), allocatable :: v_b(:)
        real(c_float) :: o_out
        allocate (v_b(size(a) - 1))
        v_b = real(a(2:), c_float)
        status = rm_solar_sapm_iam_f32( &
          real(a(1), c_float), &
          v_b, &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case ("table_iam_f32")
      block
        real(c_float), allocatable :: v_angles(:)
        integer :: m
        real(c_float), allocatable :: v_values(:)
        real(c_float) :: o_out
        m = (size(a) - 1) / 2
        allocate (v_angles(m))
        v_angles = real(a(2:1 + m), c_float)
        allocate (v_values(m))
        v_values = real(a(2 + m:), c_float)
        status = rm_solar_table_iam_f32( &
          real(a(1), c_float), &
          v_angles, &
          int(m, c_int32_t), &
          v_values, &
          int(m, c_int32_t), &
          o_out, &
          det)
        if (status == 0) then
          r(1) = real(o_out, c_double)
          nres = 1
        end if
      end block
    case default
      known = .false.
    end select
  end subroutine call_one

end module replay_calls
