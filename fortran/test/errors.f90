! Given input that the C library rejects, when a function is called, then the caller gets a
! status and the process does not stop. Also checks the helper functions of the binding.
program errors
  use, intrinsic :: iso_c_binding
  use ricemath_solar
  implicit none
  integer :: failures
  integer(c_int32_t) :: status
  real(c_double) :: jd
  real(c_float) :: jf
  type(rm_solar_error_detail) :: detail
  type(rm_solar_topocentric) :: topo
  type(rm_solar_site) :: site

  failures = 0

  ! A month of 13 is rejected, with the detail naming the argument.
  detail%field = c_null_char
  status = rm_solar_julian_day(2000_c_int32_t, 13_c_int32_t, 1.0_c_double, jd, detail)
  call expect(status /= RM_SOLAR_OK, 'month 13 gives an error status')
  call expect(len(rm_solar_field_string(detail)) > 0, 'the detail names the argument')
  call expect(len(rm_solar_error_name(status)) > 0, 'the error has a name')

  ! The same call without the optional detail argument also returns a status.
  status = rm_solar_julian_day(2000_c_int32_t, 13_c_int32_t, 1.0_c_double, jd)
  call expect(status /= RM_SOLAR_OK, 'an error status without detail')

  ! A not-a-number input is rejected and the process goes on.
  status = rm_solar_relative_air_mass(ieee_nan(), jd, detail)
  call expect(status /= RM_SOLAR_OK, 'a NaN zenith gives an error status')
  status = rm_solar_relative_air_mass_f32(real(ieee_nan(), c_float), jf, detail)
  call expect(status /= RM_SOLAR_OK, 'a NaN single precision zenith gives an error status')

  ! A site with a latitude beyond 90 degrees is rejected by a function that takes a record.
  site = rm_solar_site(200.0_c_double, 0.0_c_double, 0.0_c_double, 101325.0_c_double, 15.0_c_double, 0.5667_c_double)
  status = rm_solar_solar_position(2451545.0_c_double, 0.0_c_double, site, topo, detail)
  call expect(status /= RM_SOLAR_OK, 'latitude 200 gives an error status')

  ! A valid call returns the status zero.
  status = rm_solar_julian_day(2000_c_int32_t, 1_c_int32_t, 1.5_c_double, jd, detail)
  call expect(status == RM_SOLAR_OK, 'a valid date gives status zero')
  call expect(jd > 2400000.0_c_double, 'a valid date gives a Julian day')

  call expect(len(rm_solar_version_string()) > 0, 'the version text is not empty')

  if (failures /= 0) error stop 1
  write (*, '(a)') 'Fortran error checks: all passed'

contains

  function ieee_nan() result(x)
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    real(c_double) :: x
    x = ieee_value(x, ieee_quiet_nan)
  end function ieee_nan

  subroutine expect(condition, text)
    logical, intent(in) :: condition
    character(len=*), intent(in) :: text
    if (.not. condition) then
      failures = failures + 1
      write (*, '(2a)') 'FAILED: ', text
    end if
  end subroutine expect

end program errors
