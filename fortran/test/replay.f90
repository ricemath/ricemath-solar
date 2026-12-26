! Given the native fixture results, when each row is replayed through the Fortran binding,
! then the result bits, the status and the name of the reported field agree.
! The file name is in the environment variable RICEMATH_SOLAR_RESULTS.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_solar
  use replay_calls
  implicit none
  character(len=:), allocatable :: path
  character(len=16384) :: line
  integer :: seen(n_names)
  integer :: unit, ios, length, rows, differences, end_count, i, number, shown
  logical :: has_end

  call get_environment_variable('RICEMATH_SOLAR_RESULTS', length=length)
  if (length == 0) then
    write (*, '(a)') 'RICEMATH_SOLAR_RESULTS must name the native fixture results file'
    error stop 1
  end if
  allocate (character(len=length) :: path)
  call get_environment_variable('RICEMATH_SOLAR_RESULTS', path)
  open (newunit=unit, file=path, status='old', action='read', iostat=ios)
  if (ios /= 0) then
    write (*, '(2a)') 'cannot open ', path
    error stop 1
  end if

  rows = 0
  differences = 0
  end_count = -1
  has_end = .false.
  seen = 0
  shown = 0
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (has_end) then
      write (*, '(a)') 'data after END'
      error stop 1
    end if
    if (line(1:4) == 'END ') then
      read (line(5:), *) end_count
      has_end = .true.
      cycle
    end if
    rows = rows + 1
    call replay_row(trim(line), number)
    if (number >= 0 .and. number < n_names) seen(number + 1) = seen(number + 1) + 1
  end do
  close (unit)

  if (.not. has_end) then
    write (*, '(a)') 'missing END record'
    error stop 1
  end if
  if (rows /= end_count) then
    write (*, '(a,i0,a,i0)') 'R rows ', rows, ' differ from END ', end_count
    error stop 1
  end if
  do i = 1, n_names
    if (seen(i) == 0) then
      write (*, '(2a)') 'no row for function ', trim(names(i))
      error stop 1
    end if
  end do
  write (*, '(a,i0,a,i0,a)') 'Fortran replay: ', rows, ' rows, ', differences, ' differences'
  if (differences /= 0) error stop 1

contains

  ! Split a line at tab characters into eight columns.
  subroutine split_tabs(text, cols, ncols)
    character(len=*), intent(in) :: text
    character(len=len(text)), intent(out) :: cols(8)
    integer, intent(out) :: ncols
    integer :: start, k
    cols = ''
    ncols = 0
    start = 1
    do k = 1, len(text) + 1
      if (k == len(text) + 1) then
        ncols = ncols + 1
        if (ncols <= 8) cols(ncols) = text(start:k - 1)
      else if (text(k:k) == achar(9)) then
        ncols = ncols + 1
        if (ncols <= 8) cols(ncols) = text(start:k - 1)
        start = k + 1
      end if
    end do
  end subroutine split_tabs

  ! Read one hexadecimal word of sixteen digits as the bits of a double.
  function hex_bits(text) result(bits)
    character(len=*), intent(in) :: text
    integer(c_int64_t) :: bits
    read (text, '(z16)') bits
  end function hex_bits

  subroutine replay_row(text, index)
    character(len=*), intent(in) :: text
    integer, intent(out) :: index
    character(len=len(text)) :: cols(8)
    character(len=:), allocatable :: fname, expected_field, actual_field
    real(c_double), allocatable :: args(:)
    real(c_double) :: res(16)
    integer :: ncols, nargs, k, nres, expected_count, expected_status
    integer(c_int32_t) :: status
    type(rm_solar_error_detail) :: det
    logical :: known, ok

    call split_tabs(text, cols, ncols)
    if (ncols /= 8 .or. trim(cols(1)) /= 'R') then
      write (*, '(2a)') 'bad row: ', text(1:min(80, len(text)))
      error stop 1
    end if
    read (cols(3), *) index
    ! Function numbers 55 and 56 are the Perez functions and 57 to 62 the single-diode functions;
    ! test/perez.f90 and test/single_diode.f90 replay them.
    if (index >= 55) return
    if (index < 0 .or. index >= n_names) then
      write (*, '(2a)') 'unknown function number: ', trim(cols(3))
      error stop 1
    end if
    fname = trim(names(index + 1))
    if (trim(cols(2)) == 'f32') then
      fname = fname // '_f32'
    else if (trim(cols(2)) /= 'f64') then
      write (*, '(2a)') 'unknown kind: ', trim(cols(2))
      error stop 1
    end if

    nargs = 0
    if (trim(cols(5)) /= '-') nargs = count_commas(trim(cols(5))) + 1
    allocate (args(max(nargs, 1)))
    do k = 1, nargs
      args(k) = transfer(hex_bits(cols(5)((k - 1) * 17 + 1:(k - 1) * 17 + 16)), 1.0_c_double)
    end do
    det%field = c_null_char
    call call_one(fname, args(1:nargs), res, nres, status, det, known)
    if (.not. known) then
      write (*, '(2a)') 'function not in the binding: ', fname
      error stop 1
    end if
    actual_field = '-'
    if (status /= 0) then
      actual_field = rm_solar_field_string(det)
      if (len(actual_field) == 0) actual_field = '-'
    end if

    read (cols(7), *) expected_status
    expected_field = trim(cols(8))
    ! The native stream puts the invalid values of table_iam at position 2, C puts it at 3.
    if (trim(names(index + 1)) == 'table_iam' .and. expected_status == 769 &
        .and. expected_field == 'values') expected_status = 1025

    ok = status == expected_status .and. actual_field == expected_field
    expected_count = 0
    if (trim(cols(6)) /= '-') expected_count = count_commas(trim(cols(6))) + 1
    if (ok) ok = nres == expected_count
    if (ok) then
      do k = 1, nres
        if (transfer(res(k), 1_c_int64_t) /= hex_bits(cols(6)((k - 1) * 17 + 1:(k - 1) * 17 + 16))) ok = .false.
      end do
    end if
    if (.not. ok) then
      differences = differences + 1
      if (shown < 10) then
        shown = shown + 1
        write (*, '(4a,i0,2a)') 'difference ', fname, ' ', trim(cols(4)), status, ' ', actual_field
      end if
    end if
  end subroutine replay_row

  function count_commas(text) result(n)
    character(len=*), intent(in) :: text
    integer :: n, k
    n = 0
    do k = 1, len(text)
      if (text(k:k) == ',') n = n + 1
    end do
  end function count_commas

end program replay
