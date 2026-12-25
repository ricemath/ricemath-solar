! Given the single-diode reference files of tests/data, when each row is replayed through the Fortran
! binding, then each valid row is within the absolute tolerance of the file and each invalid row
! gives an error status and no crash. The files are read in place, relative to the fortran/ folder.
program single_diode
  use, intrinsic :: iso_c_binding
  use ricemath_solar
  implicit none
  integer :: failures, valid, invalid, pass
  logical :: seen(6)

  failures = 0
  valid = 0
  invalid = 0
  seen = .false.
  do pass = 1, 2
    call replay_file(pass == 2)
  end do
  if (valid <= 150 .or. invalid <= 0 .or. .not. all(seen)) then
    write (*, '(a)') 'FAILED: too few rows replayed'
    error stop 1
  end if
  call check_invalid()
  if (failures /= 0) error stop 1
  write (*, '(a,i0,a,i0,a)') 'Fortran single-diode replay: ', valid, ' rows, ', invalid, ' errors'

contains

  subroutine replay_file(single)
    logical, intent(in) :: single
    character(len=:), allocatable :: path
    character(len=2048) :: line
    character(len=64) :: tok(16)
    integer :: unit, ios, n

    path = '../tests/data/single_diode.tsv'
    if (single) path = '../tests/data/single_diode_f32.tsv'
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      write (*, '(2a)') 'cannot open ', path
      error stop 1
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split_tabs(line, tok, n)
      if (n < 16) cycle
      call check_row(single, tok, trim(line))
    end do
    close (unit)
  end subroutine replay_file

  subroutine split_tabs(line, tok, n)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: tok(16)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    tok = ''
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == achar(9)) then
        if (n < 16) then
          n = n + 1
          tok(n) = line(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  subroutine check_row(single, tok, text)
    logical, intent(in) :: single
    character(len=64), intent(in) :: tok(16)
    character(len=*), intent(in) :: text
    real(c_double) :: a(10), got, want, tol, ref
    real(c_float) :: f(10), gf
    type(rm_solar_desoto) :: ds
    type(rm_solar_desoto_f32) :: dsf
    type(rm_solar_max_power) :: mp
    type(rm_solar_max_power_f32) :: mpf
    type(rm_solar_error_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i, which

    a = 0
    do i = 1, 10
      if (trim(tok(i + 1)) /= '-') read (tok(i + 1), *) a(i)
    end do
    f = real(a, c_float)
    got = 0
    gf = 0
    which = 0
    select case (trim(tok(1)))
    case ('desoto_parameters'); which = 1
    case ('current_at_voltage'); which = 2
    case ('voltage_at_current'); which = 3
    case ('open_circuit_voltage'); which = 4
    case ('short_circuit_current'); which = 5
    case ('max_power_point'); which = 6
    end select
    if (which == 0) then
      failures = failures + 1
      write (*, '(2a)') 'FAILED: unknown function ', text
      return
    end if
    if (single) then
      select case (which)
      case (1)
        status = rm_solar_desoto_parameters_f32(f(1), f(2), f(3), f(4), f(5), f(6), f(7), f(8), f(9), f(10), dsf, detail)
        select case (trim(tok(16)))
        case ('il'); gf = dsf%il
        case ('i0'); gf = dsf%i0
        case ('a'); gf = dsf%a
        case ('rs'); gf = dsf%rs
        case default; gf = dsf%rsh
        end select
      case (2); status = rm_solar_current_at_voltage_f32(f(1), f(2), f(3), f(4), f(5), f(6), gf, detail)
      case (3); status = rm_solar_voltage_at_current_f32(f(1), f(2), f(3), f(4), f(5), f(6), gf, detail)
      case (4); status = rm_solar_open_circuit_voltage_f32(f(1), f(2), f(3), f(4), f(5), gf, detail)
      case (5); status = rm_solar_short_circuit_current_f32(f(1), f(2), f(3), f(4), f(5), gf, detail)
      case default
        status = rm_solar_max_power_point_f32(f(1), f(2), f(3), f(4), f(5), mpf, detail)
        select case (trim(tok(16)))
        case ('v_mp'); gf = mpf%v_mp
        case ('i_mp'); gf = mpf%i_mp
        case ('p_mp'); gf = mpf%p_mp
        case ('i_sc'); gf = mpf%i_sc
        case ('v_oc'); gf = mpf%v_oc
        case default; gf = mpf%fill_factor
        end select
      end select
      got = real(gf, c_double)
    else
      select case (which)
      case (1)
        status = rm_solar_desoto_parameters(a(1), a(2), a(3), a(4), a(5), a(6), a(7), a(8), a(9), a(10), ds, detail)
        select case (trim(tok(16)))
        case ('il'); got = ds%il
        case ('i0'); got = ds%i0
        case ('a'); got = ds%a
        case ('rs'); got = ds%rs
        case default; got = ds%rsh
        end select
      case (2); status = rm_solar_current_at_voltage(a(1), a(2), a(3), a(4), a(5), a(6), got, detail)
      case (3); status = rm_solar_voltage_at_current(a(1), a(2), a(3), a(4), a(5), a(6), got, detail)
      case (4); status = rm_solar_open_circuit_voltage(a(1), a(2), a(3), a(4), a(5), got, detail)
      case (5); status = rm_solar_short_circuit_current(a(1), a(2), a(3), a(4), a(5), got, detail)
      case default
        status = rm_solar_max_power_point(a(1), a(2), a(3), a(4), a(5), mp, detail)
        select case (trim(tok(16)))
        case ('v_mp'); got = mp%v_mp
        case ('i_mp'); got = mp%i_mp
        case ('p_mp'); got = mp%p_mp
        case ('i_sc'); got = mp%i_sc
        case ('v_oc'); got = mp%v_oc
        case default; got = mp%fill_factor
        end select
      end select
    end if
    if (trim(tok(12)) == '-') then
      read (tok(13), *) want
      read (tok(14), *) tol
      valid = valid + 1
      seen(which) = .true.
      if (status /= RM_SOLAR_OK .or. abs(got - want) > tol) then
        failures = failures + 1
        write (*, '(2a)') 'FAILED: ', text
      else if (trim(tok(15)) /= '-') then
        read (tok(15), *) ref
        if (abs(got - ref) > tol + abs(ref - want)) then
          failures = failures + 1
          write (*, '(2a)') 'FAILED: route X ', text
        end if
      end if
    else
      invalid = invalid + 1
      if (status == RM_SOLAR_OK) then
        failures = failures + 1
        write (*, '(2a)') 'FAILED: no error for ', text
      end if
    end if
  end subroutine check_row

  subroutine check_invalid()
    real(c_double) :: v
    type(rm_solar_error_detail) :: detail
    integer(c_int32_t) :: status
    ! Given a negative voltage, when current_at_voltage runs, then the error kind is invalid input.
    status = rm_solar_current_at_voltage(-1.0_c_double, 6.0_c_double, 1.0e-10_c_double, 1.8_c_double, &
                                         0.3_c_double, 300.0_c_double, v, detail)
    if (status == RM_SOLAR_OK .or. c_error_kind(status) /= RM_SOLAR_INVALID_INPUT) then
      failures = failures + 1
      write (*, '(a)') 'FAILED: negative voltage gave no invalid-input status'
    end if
  end subroutine check_invalid

end program single_diode
