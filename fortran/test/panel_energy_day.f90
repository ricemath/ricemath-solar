! Given a clear June day at a site, when rm_solar_panel_energy_day is called, then the plane
! energy is the sum of its three parts and a bad step count gives an error status.
program panel_energy_day
  use, intrinsic :: iso_c_binding
  use ricemath_solar
  implicit none
  integer :: failures
  integer(c_int32_t) :: status
  type(rm_solar_error_detail) :: detail
  type(rm_solar_site) :: site
  type(rm_solar_panel) :: panel
  type(rm_solar_clear_sky) :: sky
  type(rm_solar_panel_energy_day_record) :: day

  failures = 0
  site = rm_solar_site(48.0_c_double, 11.0_c_double, 500.0_c_double, 954.6_c_double, 12.0_c_double, 0.5667_c_double)
  panel = rm_solar_panel(30.0_c_double, 180.0_c_double, 10.0_c_double, 0.2_c_double)
  sky = rm_solar_clear_sky(3.0_c_double, 0.2_c_double, 1361.0_c_double, 69.2_c_double)

  status = rm_solar_panel_energy_day(2026_c_int32_t, 6_c_int32_t, 21_c_int32_t, 1.0_c_double, site, panel, sky, &
                                     1440_c_int32_t, day, detail)
  call expect(status == RM_SOLAR_OK, 'a clear day gives status zero')
  call expect(abs(day%plane_energy - (day%beam + day%sky_diffuse + day%ground_reflected)) < 1.0e-6_c_double * day%plane_energy, &
              'the plane energy is the sum of its parts')
  call expect(abs(day%plane_energy - 8262.2_c_double) < 0.05_c_double, 'the plane energy of the day')
  call expect(abs(day%output_kwh - 16.52_c_double) < 0.005_c_double, 'the output of the day')
  call expect(day%has_peak_hour /= 0_c_int32_t, 'the day has a peak hour')

  status = rm_solar_panel_energy_day(2026_c_int32_t, 6_c_int32_t, 21_c_int32_t, 1.0_c_double, site, panel, sky, &
                                     1_c_int32_t, day, detail)
  call expect(status /= RM_SOLAR_OK, 'one step gives an error status')

  if (failures /= 0) error stop 1
  write (*, '(a)') 'Fortran panel_energy_day: all passed'

contains

  subroutine expect(condition, text)
    logical, intent(in) :: condition
    character(len=*), intent(in) :: text
    if (.not. condition) then
      failures = failures + 1
      write (*, '(2a)') 'FAILED: ', text
    end if
  end subroutine expect

end program panel_energy_day
