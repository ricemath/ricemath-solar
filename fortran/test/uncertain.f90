! Given measured inputs, when the same-name generic interfaces run, then they agree with
! tests/data/uncertain_reference.tsv, the nominal result has the bits of the plain result,
! correlation and exact inputs follow the full covariance sum, and seams give notes.
! The reference file is named by RICEMATH_SOLAR_UNCERTAIN_REFERENCE, default ../tests/data/uncertain_reference.tsv.
program uncertain
  use, intrinsic :: iso_c_binding
  use ricemath_solar_uncertain
  use uncertain_calls
  implicit none
  integer :: failures, rows

  failures = 0
  rows = 0
  call check_reference()
  call check_correlation_and_exact()
  call check_errors()
  call check_seams()
  if (failures /= 0) error stop 1
  write (*, '(a,i0,a)') 'Fortran uncertainty checks: all passed (', rows, ' reference rows)'

contains

  subroutine expect(condition, text)
    logical, intent(in) :: condition
    character(len=*), intent(in) :: text
    if (.not. condition) then
      failures = failures + 1
      write (*, '(2a)') 'FAIL: ', text
    end if
  end subroutine expect

  logical function close_to(a, b, tol)
    real(c_double), intent(in) :: a, b, tol
    close_to = abs(a - b) <= tol * abs(b) + 1.0e-12_c_double
  end function close_to

  ! Splits a line at tabs; a dash means the column is not used.
  subroutine split(line, tok, n)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: tok(30)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    tok = ''
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == achar(9)) then
        n = n + 1
        tok(n) = line(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine split

  subroutine check_reference()
    character(len=1024) :: line, path
    character(len=64) :: tok(30)
    character(len=64) :: base
    character(len=40) :: field
    character(len=24) :: outs(11)
    integer :: unit, ios, n, dot, i, o, nout
    real(c_double) :: v(8), u(8), corr(8, 8), ov(11), os(11), pv(11), gr(11, 8), want
    integer(c_int32_t) :: on(11), st, pst
    logical :: found
    call get_environment_variable('RICEMATH_SOLAR_UNCERTAIN_REFERENCE', path, status=ios)
    if (ios /= 0) path = '../tests/data/uncertain_reference.tsv'
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) path = 'tests/data/uncertain_reference.tsv'
    if (ios == 0) close (unit)
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    call expect(ios == 0, 'the reference file opens')
    if (ios /= 0) return
    read (unit, '(a)', iostat=ios) line
    corr = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      call split(line, tok, n)
      if (n < 24) cycle
      dot = index(tok(1), '.')
      base = tok(1)
      field = ''
      if (dot > 0) then
        base = tok(1)(1:dot - 1)
        field = tok(1)(dot + 1:)
      end if
      v = 0
      u = 0
      do i = 1, 7
        if (tok(2 + i)(1:1) /= '-') read (tok(2 + i), *) v(i)
        if (tok(9 + i)(1:1) /= '-') read (tok(9 + i), *) u(i)
      end do
      call run_case(trim(base), v, u, .false., corr, found, st, pst, nout, ov, os, on, gr, pv, outs)
      call expect(found, 'the generic exists for ' // trim(tok(1)))
      if (.not. found) cycle
      call expect(st == 0 .and. pst == 0, 'both calls succeed for ' // trim(tok(1)))
      if (st /= 0) cycle
      o = 1
      if (len_trim(field) > 0) then
        o = 0
        do i = 1, nout
          if (index(outs(i), trim(field)) > 0) o = i
        end do
      end if
      call expect(o > 0, 'the output is found for ' // trim(tok(1)))
      if (o == 0) cycle
      rows = rows + 1
      call expect(transfer(ov(o), 0_c_int64_t) == transfer(pv(o), 0_c_int64_t), 'nominal bits for ' // trim(tok(1)))
      read (tok(24), *) want
      call expect(close_to(os(o), want, 1.0e-9_c_double), 'std_dev for ' // trim(tok(1)))
      if (.not. close_to(os(o), want, 1.0e-9_c_double)) print *, 'DBG ', trim(tok(1)), trim(tok(2)), os(o), want, &
        gr(o,1:3), ov(o)
      do i = 1, 7
        if (tok(16 + i)(1:1) == '-') cycle
        read (tok(16 + i), *) want
        call expect(close_to(gr(o, i), want, 1.0e-9_c_double), 'gradient for ' // trim(tok(1)))
      end do
    end do
    close (unit)
    call expect(rows > 90, 'the reference rows were replayed')
  end subroutine check_reference

  subroutine check_correlation_and_exact()
    real(c_double) :: v(8), u(8), corr(8, 8), ov(11), os(11), pv(11), gr(11, 8), s_id, expected, s_full
    integer(c_int32_t) :: on(11), st, pst
    integer :: nout
    logical :: found
    character(len=24) :: outs(11)
    v = 0
    u = 0
    v(1:2) = [1.5_c_double, 101325.0_c_double]
    u(1:2) = [0.01_c_double, 500.0_c_double]
    corr = 0
    corr(1, 1) = 1; corr(2, 2) = 1
    call run_case('absolute_air_mass', v, u, .false., corr, found, st, pst, nout, ov, os, on, gr, pv, outs)
    s_id = os(1)
    expected = sqrt((gr(1, 1) * u(1))**2 + (gr(1, 2) * u(2))**2)
    call expect(close_to(s_id, expected, 1.0e-12_c_double), 'omitted correlation is the identity')
    call run_case('absolute_air_mass', v, u, .true., corr, found, st, pst, nout, ov, os, on, gr, pv, outs)
    call expect(abs(os(1) - s_id) <= 0.0_c_double, 'the identity matrix equals an omitted matrix')
    corr(1, 2) = 0.6_c_double; corr(2, 1) = 0.6_c_double
    call run_case('absolute_air_mass', v, u, .true., corr, found, st, pst, nout, ov, os, on, gr, pv, outs)
    s_full = os(1)
    expected = sqrt(expected**2 + 2 * 0.6_c_double * gr(1, 1) * gr(1, 2) * u(1) * u(2))
    call expect(close_to(s_full, expected, 1.0e-12_c_double), 'variance is the full covariance sum')
    u(2) = 0
    call run_case('absolute_air_mass', v, u, .false., corr, found, st, pst, nout, ov, os, on, gr, pv, outs)
    call expect(close_to(os(1), abs(gr(1, 1) * u(1)), 1.0e-12_c_double), 'an exact input adds zero')
    u = 0
    call run_case('absolute_air_mass', v, u, .true., corr, found, st, pst, nout, ov, os, on, gr, pv, outs)
    call expect(st == 0 .and. abs(os(1)) <= 0.0_c_double .and. on(1) == 0, 'entirely exact inputs give zero')
  end subroutine check_correlation_and_exact

  subroutine check_errors()
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_positive_inf, ieee_quiet_nan
    type(rm_measured_out) :: out, pout
    type(rm_solar_error_detail) :: detail, pdetail
    real(c_double) :: plain
    integer(c_int32_t) :: st, pst
    real(c_double) :: bad(3)
    integer :: k
    bad = [-1.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf), ieee_value(1.0_c_double, ieee_quiet_nan)]
    do k = 1, 3
      detail%field = c_null_char
      st = rm_solar_haurwitz_ghi(rm_measured(45.0_c_double, bad(k)), out, detail)
      call expect(st /= RM_SOLAR_OK, 'a bad std_dev is an error')
      call expect(rm_solar_field_string(detail) == 'std_dev', 'the detail names std_dev')
    end do
    ! A nominal value out of range keeps the plain status and reason.
    detail%field = c_null_char
    pdetail%field = c_null_char
    st = rm_solar_haurwitz_ghi(rm_measured(200.0_c_double, 0.1_c_double), out, detail)
    pst = rm_solar_haurwitz_ghi(200.0_c_double, plain, pdetail)
    call expect(st == pst .and. st /= RM_SOLAR_OK, 'the nominal error status is the plain status')
    call expect(rm_solar_field_string(detail) == rm_solar_field_string(pdetail), 'the nominal error names the plain field')
    ! A wrong corr shape is an error, and the plain call is untouched.
    st = rm_solar_ground_diffuse(rm_measured(30.0_c_double, 1.0_c_double), rm_measured(800.0_c_double, 5.0_c_double), &
                                 rm_measured(0.25_c_double, 0.01_c_double), out, corr=reshape([1.0_c_double], [1, 1]))
    call expect(st /= RM_SOLAR_OK, 'a corr of the wrong shape is an error')
    pout = rm_measured_out(0.0_c_double, 0.0_c_double, 0)
  end subroutine check_errors

  subroutine check_seams()
    use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
    type(rm_measured_out) :: out
    type(rm_solar_components_measured_out) :: comp
    type(rm_solar_error_detail) :: detail
    real(c_double) :: grad(1, 1)
    integer(c_int32_t) :: st
    ! A corner: the status is success, the result is full and the note names the input.
    st = rm_solar_orgill_hollands_diffuse_fraction(rm_measured(0.75_c_double, 0.001_c_double), out, detail, grad=grad)
    call expect(st == RM_SOLAR_OK .and. rm_solar_note_kind(out%note) == RM_SOLAR_NOTE_NEAR_LIMIT, 'a corner is near_limit')
    call expect(rm_solar_note_input(out%note) == 1, 'the note names the first input')
    call expect(len(rm_solar_note_text(out%note)) > 0, 'the note has text')
    call expect(out%std_dev > 0.0_c_double, 'a corner keeps the std_dev')
    ! A far point has no note.
    st = rm_solar_erbs_diffuse_fraction(rm_measured(0.5_c_double, 0.01_c_double), out, detail)
    call expect(st == RM_SOLAR_OK .and. out%note == 0 .and. len(rm_solar_note_text(out%note)) == 0, 'no note far from a seam')
    ! A jump on the only output is an error.
    st = rm_solar_orgill_hollands_diffuse_fraction(rm_measured(0.35_c_double, 0.001_c_double), out, detail)
    call expect(st /= RM_SOLAR_OK, 'a jump with no available output is an error')
    ! A jump on some outputs: those outputs are unavailable and the others stay.
    st = rm_solar_erbs(rm_measured(500.0_c_double, 1.0_c_double), rm_measured(87.0_c_double, 0.5_c_double), &
                       rm_measured(1361.0_c_double, 0.0_c_double), comp, detail)
    call expect(st == RM_SOLAR_OK, 'erbs near zenith 87 succeeds')
    call expect(comp%ghi%note == 0 .and. comp%ghi%std_dev > 0.0_c_double, 'the unaffected output is normal')
    call expect(rm_solar_note_kind(comp%dni%note) == RM_SOLAR_NOTE_UNAVAILABLE, 'dni is unavailable')
    call expect(rm_solar_note_kind(comp%dhi%note) == RM_SOLAR_NOTE_UNAVAILABLE, 'dhi is unavailable')
    call expect(ieee_is_nan(comp%dni%std_dev), 'an unavailable output is NaN')
    call expect(len(rm_solar_note_text(comp%dni%note)) > 0, 'an unavailable output has a reason')
  end subroutine check_seams

end program uncertain
