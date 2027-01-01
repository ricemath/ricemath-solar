! Given native panel records, when Fortran replays each call, then every result field has
! the same bits. These are transport records, separate from the independent oracle fixtures.
program panel_energy_day
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_solar
  implicit none
  integer :: unit, ios, rows, k, command_status
  integer(c_int32_t) :: status
  integer(c_int64_t) :: bits(29)
  real(c_double) :: values(29), actual(10)
  type(rm_solar_error_detail) :: detail
  type(rm_solar_site) :: site
  type(rm_solar_panel) :: panel
  type(rm_solar_clear_sky) :: sky
  type(rm_solar_panel_energy_day_record) :: day

  call execute_command_line('nice -n 10 cargo run --offline --locked -j 2 --quiet ' // &
                            '--manifest-path ../Cargo.toml --example panel_energy_day_records ' // &
                            '> ../target/fortran-panel-records.tsv', exitstat=command_status)
  if (command_status /= 0) error stop 'native panel record generator failed'
  open (newunit=unit, file='../target/fortran-panel-records.tsv', status='old', action='read')
  rows = 0
  do
    read (unit, '(*(z16,1x))', iostat=ios) bits
    if (ios < 0) exit
    if (ios /= 0) error stop 'invalid panel record'
    values = transfer(bits, values)
    site = rm_solar_site(values(5), values(6), values(7), values(8), values(9), values(10))
    panel = rm_solar_panel(values(11), values(12), values(13), values(14))
    sky = rm_solar_clear_sky(values(15), values(16), values(17), values(18))
    status = rm_solar_panel_energy_day(int(values(1), c_int32_t), int(values(2), c_int32_t), &
                                       int(values(3), c_int32_t), values(4), site, panel, sky, &
                                       int(values(19), c_int32_t), day, detail)
    if (status /= RM_SOLAR_OK) error stop 'panel replay failed'
    actual = [day%beam, day%sky_diffuse, day%ground_reflected, day%plane_energy, day%horizontal_energy, &
              day%peak_irradiance, day%peak_hour, day%sun_hours, day%output_kwh, real(day%has_peak_hour, c_double)]
    do k = 1, 10
      if (k == 7 .and. day%has_peak_hour == 0) then
        if (.not. ieee_is_nan(actual(k))) error stop 'polar night needs NaN peak hour'
      else
        if (transfer(actual(k), bits(1)) /= bits(k + 19)) error stop 'panel result bits differ'
      end if
    end do
    rows = rows + 1
  end do
  close (unit)
  if (rows /= 4) error stop 'expected summer, winter, coarse steps and polar night'

  status = rm_solar_panel_energy_day(2026_c_int32_t, 6_c_int32_t, 21_c_int32_t, 1.0_c_double, &
                                     site, panel, sky, 1_c_int32_t, day, detail)
  if (status == RM_SOLAR_OK) error stop 'one step must fail'
  if (detail%code /= status) error stop 'detail must carry status'
  write (*, '(a)') 'Fortran panel_energy_day: four native records and error detail passed'
end program panel_energy_day
