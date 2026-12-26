! Given fixture rows with bad rows, when the bulk call runs, then the good rows equal the plain
! call and the fixture, and a bad row has NaN and a code that is not 0. Also: a column of 1000 rows
! is one call of the C library, an input of one value is used for every row, and call errors
! give a status. The fixture is tests/fixtures/values.tsv; its path is in RICEMATH_SOLAR_FIXTURES.
program bulk
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_solar
  use ricemath_solar_bulk
  implicit none
  integer, parameter :: max_rows = 64
  integer :: failures

  failures = 0
  call fixture_rows()
  call one_call_and_constant()
  call call_errors()
  call statistics_and_merge()
  if (failures /= 0) then
    write (*, '(a,i0)') 'bulk failures: ', failures
    error stop 1
  end if
  write (*, '(a)') 'Fortran bulk: ok'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      write (*, '(2a)') 'FAILED: ', what
    end if
  end subroutine check

  ! True when two numbers are equal.
  pure logical function same(a, b)
    real(c_double), intent(in) :: a, b
    same = a <= b .and. a >= b
  end function same

  ! The text of tab-separated field number k (from 1) of a line.
  function field(line, k) result(s)
    character(len=*), intent(in) :: line
    integer, intent(in) :: k
    character(len=:), allocatable :: s
    integer :: i, start, count
    start = 1
    count = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == achar(9)) then
        if (count == k) then
          s = line(start:i - 1)
          return
        end if
        count = count + 1
        start = i + 1
      end if
    end do
    s = ''
  end function field

  subroutine fixture_rows()
    character(len=2048) :: line
    character(len=:), allocatable :: path, text
    type(rm_solar_input) :: cols(1)
    real(c_double) :: out(max_rows), want(max_rows), plain
    integer(c_int32_t) :: codes(max_rows), status
    logical :: bad(max_rows)
    integer :: unit, ios, length, rows, i, call_status
    type(rm_solar_error_detail) :: detail

    call get_environment_variable('RICEMATH_SOLAR_FIXTURES', length=length)
    call check(length > 0, 'RICEMATH_SOLAR_FIXTURES names the fixture file')
    if (length == 0) return
    allocate (character(len=length) :: path)
    call get_environment_variable('RICEMATH_SOLAR_FIXTURES', path)
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    call check(ios == 0, 'the fixture file opens')
    if (ios /= 0) return
    allocate (cols(1)%v(max_rows))
    rows = 0
    bad = .false.
    want = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (field(line, 1) /= 'haurwitz_ghi') cycle
      rows = rows + 1
      text = field(line, 3)
      read (text, *) cols(1)%v(rows)
      bad(rows) = field(line, 13) /= '-'
      if (.not. bad(rows)) then
        text = field(line, 14)
        read (text, *) want(rows)
      end if
    end do
    close (unit)
    call check(rows > 10 .and. any(bad(1:rows)), 'fixture has good and bad rows')
    cols(1)%v = cols(1)%v(1:rows)
    call rm_solar_bulk_column('haurwitz_ghi', cols, out(1:rows), codes(1:rows), status)
    call check(status == 0, 'bulk call status is 0')
    do i = 1, rows
      if (bad(i)) then
        call check(ieee_is_nan(out(i)) .and. codes(i) == 1, 'a bad row has NaN and code 1')
      else
        call_status = rm_solar_haurwitz_ghi(cols(1)%v(i), plain, detail)
        call check(codes(i) == 0 .and. same(out(i), plain), 'a good row equals the plain call')
        call check(abs(out(i) - want(i)) <= 1.0e-12_c_double * max(abs(want(i)), 1.0_c_double), &
          'a good row equals the fixture')
      end if
    end do
  end subroutine fixture_rows

  subroutine one_call_and_constant()
    integer, parameter :: n = 1000
    type(rm_solar_input) :: cols(3), full(3)
    real(c_double) :: out(n), out2(n), plain
    integer(c_int32_t) :: codes(n), status
    integer :: i, before, call_status
    type(rm_solar_error_detail) :: detail

    allocate (cols(1)%v(n), cols(2)%v(1), cols(3)%v(1))
    allocate (full(1)%v(n), full(2)%v(n), full(3)%v(n))
    do i = 1, n
      cols(1)%v(i) = 100.0_c_double + real(mod(i, 900), c_double)
    end do
    cols(2)%v = 20.0_c_double
    cols(3)%v = 45.0_c_double
    full(1)%v = cols(1)%v
    full(2)%v = 20.0_c_double
    full(3)%v = 45.0_c_double
    before = rm_solar_bulk_calls_made
    call rm_solar_bulk_column('ross_temperature', cols, out, codes, status)
    call check(rm_solar_bulk_calls_made - before == 1, 'a column of 1000 rows is one C call')
    call check(status == 0 .and. all(codes == 0), 'constant input: status 0')
    call rm_solar_bulk_column('ross_temperature', full, out2, codes, status)
    call check(all(out <= out2 .and. out >= out2), 'a constant input equals a full column')
    do i = 1, n, 97
      call_status = rm_solar_ross_temperature(cols(1)%v(i), 20.0_c_double, 45.0_c_double, plain, detail)
      call check(same(out(i), plain), 'constant input row equals the plain call')
    end do
    cols(1)%v(2) = -1.0_c_double
    call rm_solar_bulk_column('ross_temperature', cols, out, codes, status)
    call check(codes(2) == 1 .and. ieee_is_nan(out(2)) .and. codes(3) == 0, 'a failed row is marked')
  end subroutine one_call_and_constant

  ! Given a column with failed rows, when the optional argument stats is used, then the values agree
  ! with a second pass over the stored results; a merge of two parts equals the joined rows; a call
  ! with no stats is as before.
  subroutine statistics_and_merge()
    integer, parameter :: n = 60, split = 25
    type(rm_solar_input) :: cols(3), part1(3), part2(3)
    real(c_double) :: out(n), out_plain(n), o1(split), o2(n - split), lim(2), sum_v, mean, var
    integer(c_int32_t) :: codes(n), codes_plain(n), c1(split), c2(n - split), status
    type(rm_solar_statistics) :: st, st_whole, st_a, st_b
    integer :: i, good, below(2), k
    real(c_double) :: lo, hi

    allocate (cols(1)%v(n), cols(2)%v(1), cols(3)%v(1))
    do i = 1, n
      cols(1)%v(i) = 100.0_c_double + 15.0_c_double * real(i, c_double)
    end do
    cols(1)%v(7) = -1.0_c_double
    cols(1)%v(40) = -2.0_c_double
    cols(2)%v = 20.0_c_double
    cols(3)%v = 45.0_c_double
    lim = [25.0_c_double, 40.0_c_double]
    call rm_solar_bulk_column('ross_temperature', cols, out_plain, codes_plain, status)
    call check(status == 0, 'plain call before statistics')

    call rm_solar_stats_setup(st, summary=.true., limits=lim, low=20.0_c_double, high=60.0_c_double, bins=8)
    call rm_solar_bulk_column('ross_temperature', cols, out, codes, status, stats=st)
    call check(status == 0, 'a call with stats has status 0')
    call check(all(out_plain == out .or. (ieee_is_nan(out_plain) .and. ieee_is_nan(out))) .and. &
      all(codes == codes_plain), 'stats leave the values and codes as they were')
    good = count(codes == 0)
    call check(st%summary%count == good .and. st%summary%failed == n - good, 'summary counts rows')
    sum_v = sum(out, mask=codes == 0)
    mean = sum_v / real(good, c_double)
    var = sum((out - mean)**2, mask=codes == 0) / real(good - 1, c_double)
    call check(abs(st%summary%mean - mean) <= 1.0e-12_c_double * abs(mean), 'summary mean')
    call check(abs(st%summary%std_dev - sqrt(var)) <= 1.0e-10_c_double * sqrt(var), 'summary std_dev')
    call check(same(st%summary%min, minval(out, mask=codes == 0)) .and. &
      same(st%summary%max, maxval(out, mask=codes == 0)), 'summary min and max')
    call check(st%summary%min_row == minloc(out, 1, mask=codes == 0) - 1 .and. &
      st%summary%max_row == maxloc(out, 1, mask=codes == 0) - 1, 'rows of min and max')
    do k = 1, 2
      below(k) = count(out < lim(k) .and. codes == 0)
      call check(st%limits(k)%below == below(k) .and. st%limits(k)%at_or_above == good - below(k), &
        'limit counts')
    end do
    lo = 20.0_c_double
    hi = 60.0_c_double
    call check(st%hist_below == count(out < lo .and. codes == 0) .and. &
      st%hist_above == count(out >= hi .and. codes == 0) .and. &
      sum(st%hist_counts) + st%hist_below + st%hist_above == good, 'histogram counts')

    ! Two parts of the rows, merged, equal the whole.
    call rm_solar_stats_setup(st_whole, summary=.true., limits=lim, low=lo, high=hi, bins=8)
    call rm_solar_bulk_column('ross_temperature', cols, out, codes, status, stats=st_whole)
    do k = 1, 3
      allocate (part1(k)%v(split), part2(k)%v(n - split))
    end do
    part1(1)%v = cols(1)%v(1:split)
    part2(1)%v = cols(1)%v(split + 1:n)
    part1(2)%v = 20.0_c_double
    part2(2)%v = 20.0_c_double
    part1(3)%v = 45.0_c_double
    part2(3)%v = 45.0_c_double
    call rm_solar_stats_setup(st_a, summary=.true., limits=lim, low=lo, high=hi, bins=8)
    call rm_solar_stats_setup(st_b, summary=.true., limits=lim, low=lo, high=hi, bins=8, &
      first_row=int(split, c_int64_t))
    call rm_solar_bulk_column('ross_temperature', part1, o1, c1, status, stats=st_a)
    call rm_solar_bulk_column('ross_temperature', part2, o2, c2, status, stats=st_b)
    call rm_solar_stats_merge(st_a, st_b, status)
    call check(status == 0, 'merge status 0')
    call check(st_a%summary%count == st_whole%summary%count .and. &
      st_a%summary%failed == st_whole%summary%failed .and. &
      st_a%summary%min_row == st_whole%summary%min_row .and. &
      st_a%summary%max_row == st_whole%summary%max_row, 'merge: counts and rows')
    call check(same(st_a%summary%min, st_whole%summary%min) .and. same(st_a%summary%max, st_whole%summary%max), &
      'merge: min and max')
    call check(abs(st_a%summary%mean - st_whole%summary%mean) <= 1.0e-12_c_double * abs(mean) .and. &
      abs(st_a%summary%std_dev - st_whole%summary%std_dev) <= 1.0e-10_c_double * sqrt(var), &
      'merge: mean and std_dev')
    call check(all(st_a%limits%below == st_whole%limits%below) .and. &
      all(st_a%hist_counts == st_whole%hist_counts) .and. st_a%hist_below == st_whole%hist_below, &
      'merge: limits and histogram')
  end subroutine statistics_and_merge

  subroutine call_errors()
    type(rm_solar_input) :: cols(3), one(1)
    real(c_double) :: out(3), none(0)
    integer(c_int32_t) :: codes(3), nocodes(0), status
    integer :: k

    do k = 1, 3
      allocate (cols(k)%v(3))
      cols(k)%v = 1.0_c_double
    end do
    allocate (one(1)%v(3))
    one(1)%v = 1.0_c_double
    call rm_solar_bulk_column('no_such_function', cols, out, codes, status)
    call check(status == 1, 'an unknown function gives status 1')
    deallocate (cols(2)%v)
    allocate (cols(2)%v(2))
    cols(2)%v = 1.0_c_double
    call rm_solar_bulk_column('ross_temperature', cols, out, codes, status)
    call check(status == 1, 'a bad length gives status 1')
    call rm_solar_bulk_column('ross_temperature', one, out, codes, status)
    call check(status == 3, 'a missing input gives status 3')
    call rm_solar_bulk_column('ross_temperature', cols, none, nocodes, status)
    call check(status == 0, 'zero rows give status 0 and read no array')
  end subroutine call_errors

end program bulk
