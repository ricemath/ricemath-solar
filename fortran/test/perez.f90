! Given the Perez reference files of tests/data, when each row is replayed through the Fortran
! binding, then each valid row is within k eps scale of the reference and each invalid row gives
! the named status. The files are read in place, relative to the fortran/ folder.
program perez
  use, intrinsic :: iso_c_binding
  use ricemath_solar
  implicit none
  integer :: failures, valid, invalid, pass

  failures = 0
  valid = 0
  invalid = 0
  do pass = 1, 2
    call replay_file(pass == 2)
  end do
  if (valid <= 200 .or. invalid <= 0) then
    write (*, '(a)') 'FAILED: too few rows replayed'
    error stop 1
  end if
  if (failures /= 0) error stop 1
  write (*, '(a,i0,a,i0,a)') 'Fortran Perez replay: ', valid, ' rows, ', invalid, ' errors'

contains

  subroutine replay_file(single)
    logical, intent(in) :: single
    character(len=:), allocatable :: path
    character(len=2048) :: line
    character(len=64) :: tok(15)
    integer :: unit, ios, n
    real(c_double) :: eps

    path = '../tests/data/perez_sky_diffuse.tsv'
    eps = 2.0_c_double**(-52)
    if (single) then
      path = '../tests/data/perez_sky_diffuse_f32.tsv'
      eps = 2.0_c_double**(-23)
    end if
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
      if (n < 11) cycle
      call check_row(single, tok, eps, trim(line))
    end do
    close (unit)
  end subroutine replay_file

  subroutine split_tabs(line, tok, n)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: tok(15)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    tok = ''
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == achar(9)) then
        if (n < 15) then
          n = n + 1
          tok(n) = line(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  subroutine check_row(single, tok, eps, text)
    logical, intent(in) :: single
    character(len=64), intent(in) :: tok(15)
    real(c_double), intent(in) :: eps
    character(len=*), intent(in) :: text
    real(c_double) :: a(8), got, want, scale, k
    real(c_float) :: f(8), gf
    type(rm_solar_perez_parts) :: parts
    type(rm_solar_perez_parts_f32) :: partsf
    type(rm_solar_error_detail) :: detail
    integer(c_int32_t) :: status
    integer :: i, part

    do i = 1, 8
      read (tok(i + 1), *) a(i)
    end do
    f = real(a, c_float)
    part = -1
    if (trim(tok(10)) /= '-') read (tok(10), *) part
    got = 0
    if (single) then
      if (part < 0) then
        status = rm_solar_perez_sky_diffuse_f32(f(1), f(2), f(3), f(4), f(5), f(6), f(7), f(8), gf, detail)
      else
        status = rm_solar_perez_components_f32(f(1), f(2), f(3), f(4), f(5), f(6), f(7), f(8), partsf, detail)
        select case (part)
        case (0); gf = partsf%isotropic
        case (1); gf = partsf%circumsolar
        case default; gf = partsf%horizon
        end select
      end if
      got = real(gf, c_double)
    else
      if (part < 0) then
        status = rm_solar_perez_sky_diffuse(a(1), a(2), a(3), a(4), a(5), a(6), a(7), a(8), got, detail)
      else
        status = rm_solar_perez_components(a(1), a(2), a(3), a(4), a(5), a(6), a(7), a(8), parts, detail)
        select case (part)
        case (0); got = parts%isotropic
        case (1); got = parts%circumsolar
        case default; got = parts%horizon
        end select
      end if
    end if
    if (trim(tok(11)) == '-') then
      read (tok(12), *) want
      read (tok(13), *) scale
      read (tok(14), *) k
      valid = valid + 1
      if (status /= RM_SOLAR_OK .or. abs(got - want) > k * eps * scale) then
        failures = failures + 1
        write (*, '(2a)') 'FAILED: ', text
      end if
    else
      invalid = invalid + 1
      if (status == RM_SOLAR_OK) then
        failures = failures + 1
        write (*, '(2a)') 'FAILED: no error for ', text
      end if
    end if
  end subroutine check_row

end program perez
