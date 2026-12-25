! Given the DISC reference files of tests/data, when each row is called through the binding, then
! the result is inside the tolerance of the row and each invalid row gives an error status.
program disc_replay
  use, intrinsic :: iso_c_binding
  use ricemath_solar
  implicit none
  integer :: failures, rows, invalid
  failures = 0
  call replay('disc.tsv', .false.)
  call replay('disc_f32.tsv', .true.)
  call check_one_invalid()
  if (failures > 0) then
    write (*, '(a,i0,a)') 'disc: ', failures, ' failures'
    stop 1
  end if
  write (*, '(a)') 'disc: all reference rows agree'

contains

  subroutine check_one_invalid()
    integer(c_int32_t) :: status
    real(c_double) :: o
    type(rm_solar_error_detail) :: detail
    status = rm_solar_disc(500.0_c_double, 90.0_c_double, 1361.0_c_double, 1.0_c_double, o, detail)
    call expect(status /= RM_SOLAR_OK, 'zenith 90 gives an error status')
  end subroutine check_one_invalid

  subroutine expect(ok, text)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: text
    if (.not. ok) then
      failures = failures + 1
      write (*, '(2a)') 'FAIL: ', text
    end if
  end subroutine expect

  ! Cut a tab-separated line into fields.
  subroutine split(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: fields(20)
    integer, intent(out) :: n
    integer :: start, i
    n = 0
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == char(9)) then
        n = n + 1
        if (n <= 20) fields(n) = line(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine split

  subroutine replay(name, single)
    character(len=*), intent(in) :: name
    logical, intent(in) :: single
    character(len=512) :: dir, path, line
    character(len=64) :: f(20)
    integer :: unit, ios, n, k, nargs, length
    real(c_double) :: a(10), want, tol, eps, got
    integer(c_int32_t) :: status
    type(rm_solar_error_detail) :: detail
    real(c_double) :: o64
    real(c_float) :: o32

    call get_environment_variable('RICEMATH_SOLAR_DATA', dir, length)
    if (length == 0) dir = '../tests/data'
    path = trim(dir)//'/'//name
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    call expect(ios == 0, 'open '//trim(path))
    if (ios /= 0) return
    eps = 2.0_c_double**(-52)
    if (single) eps = 2.0_c_double**(-23)
    rows = 0
    invalid = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:9) == 'function'//char(9)) cycle
      call split(line, f, n)
      nargs = 0
      do k = 3, 12
        if (trim(f(k)) /= '-') then
          nargs = nargs + 1
          read (f(k), *) a(nargs)
        end if
      end do
      status = -1
      select case (trim(f(1)))
      case ('airmass_kasten1966')
        if (single) then
          status = rm_solar_airmass_kasten1966_f32(real(a(1), c_float), o32, detail)
        else
          status = rm_solar_airmass_kasten1966(a(1), o64, detail)
        end if
      case ('disc_kn')
        if (single) then
          status = rm_solar_disc_kn_f32(real(a(1), c_float), real(a(2), c_float), o32, detail)
        else
          status = rm_solar_disc_kn(a(1), a(2), o64, detail)
        end if
      case ('disc')
        if (single) then
          status = rm_solar_disc_f32(real(a(1), c_float), real(a(2), c_float), &
            real(a(3), c_float), real(a(4), c_float), o32, detail)
        else
          status = rm_solar_disc(a(1), a(2), a(3), a(4), o64, detail)
        end if
      case default
        call expect(.false., 'unknown function '//trim(f(1)))
        cycle
      end select
      rows = rows + 1
      if (trim(f(13)) /= '-') then
        invalid = invalid + 1
        call expect(status /= RM_SOLAR_OK, 'invalid row gives an error: '//trim(f(1)))
      else
        call expect(status == RM_SOLAR_OK, 'valid row gives success: '//trim(f(1)))
        if (single) then
          got = real(o32, c_double)
        else
          got = o64
        end if
        read (f(14), *) want
        read (f(16), *) tol
        read (f(17), *) k
        tol = real(k, c_double) * eps * tol
        call expect(abs(got - want) <= tol, 'row inside tolerance: '//trim(f(1)))
      end if
    end do
    close (unit)
    call expect(rows > 100 .and. invalid > 0, 'rows and invalid rows in '//name)
  end subroutine replay

end program disc_replay
