! Bulk call of the ricemath-solar C library for Fortran arrays (capi/include/ricemath_solar_bulk.h).
! One call of rm_solar_bulk_column makes one call of the C function rm_solar_bulk_call for the
! whole column: the loop over the rows is in the C library. Each row is the plain function of
! the same name. A bad row has NaN in the output and a code that is not 0 in row_status:
! 0 ok, 1 invalid input, 2 no value, 3 other. An input array with one value is used for every
! row. The wrapper allocates nothing. A function has at most 8 inputs and one result.
! The optional argument "stats" of rm_solar_bulk_column asks for statistics of the results: the C
! library calculates them in the same pass (rm_solar_bulk_call_stats), this module only moves
! the numbers. Call rm_solar_stats_setup first. Without "stats" the call is the plain call.
module ricemath_solar_bulk
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: rm_solar_input, rm_solar_bulk_column, rm_solar_bulk_calls_made
  public :: rm_solar_summary, rm_solar_limit, rm_solar_statistics
  public :: rm_solar_stats_setup, rm_solar_stats_merge

  integer, parameter :: max_inputs = 8

  ! One input column. An array of one value is used for every row.
  type :: rm_solar_input
    real(c_double), allocatable :: v(:)
  end type rm_solar_input

  ! The C structures of the statistics (the layout of rm_solar_summary and rm_solar_limit in the header).
  type, bind(C) :: rm_solar_summary
    integer(c_int64_t) :: count = 0, failed = 0     ! rows with a value; failed rows (left out)
    real(c_double) :: mean = 0, std_dev = 0         ! NaN when there are too few rows
    integer(c_int32_t) :: has_min = 0, has_max = 0  ! 1 when min or max is set
    integer(c_int64_t) :: min_row = 0
    real(c_double) :: min = 0
    integer(c_int64_t) :: max_row = 0
    real(c_double) :: max = 0
    integer(c_int64_t) :: state_valid = 0
    integer(c_int64_t) :: state(12) = 0             ! state of the library: do not edit
  end type rm_solar_summary

  type, bind(C) :: rm_solar_limit
    real(c_double) :: limit = 0
    integer(c_int64_t) :: below = 0, at_or_above = 0
  end type rm_solar_limit

  type, bind(C) :: c_histogram
    real(c_double) :: low = 0, high = 0
    integer(c_int64_t) :: bins = 0
    type(c_ptr) :: counts = c_null_ptr
    integer(c_int64_t) :: below = 0, above = 0
  end type c_histogram

  type, bind(C) :: c_bulk_stats
    integer(c_int64_t) :: size = 0, first_row = 0
    integer(c_int32_t) :: parts = 0, reserved = 0
    type(rm_solar_summary) :: summary
    integer(c_int64_t) :: limit_count = 0
    type(c_ptr) :: limits = c_null_ptr
    type(c_histogram) :: histogram
    integer(c_int64_t) :: group_count = 0
    type(c_ptr) :: groups = c_null_ptr
    integer(c_int64_t) :: id_count = 0
    type(c_ptr) :: group_ids = c_null_ptr
  end type c_bulk_stats

  ! The statistics of a bulk call. Fields: summary (count, failed, mean, std_dev, min, min_row, max,
  ! max_row), limits(:) (limit, below, at_or_above), and histogram: hist_low, hist_high,
  ! hist_counts(:), hist_below, hist_above. first_row is the number of the first row of the call
  ! in the whole table (rows count from 0).
  type :: rm_solar_statistics
    type(c_bulk_stats) :: c
    type(rm_solar_summary) :: summary
    type(rm_solar_limit), allocatable :: limits(:)
    real(c_double) :: hist_low = 0, hist_high = 0
    integer(c_int64_t) :: hist_below = 0, hist_above = 0
    integer(c_int64_t), allocatable :: hist_counts(:)
    integer(c_int32_t) :: parts = 0
    integer(c_int64_t) :: first_row = 0
  end type rm_solar_statistics

  ! The number of calls of the C function since the program started (for tests).
  integer, save :: rm_solar_bulk_calls_made = 0

  interface
    function c_bulk_function_id(name, out, detail) bind(C, name="rm_solar_bulk_function_id") result(status)
      import
      integer(c_int32_t) :: status
      character(kind=c_char), intent(in) :: name(*)
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
    end function c_bulk_function_id
    function c_bulk_call(function, rows, inputs, lengths, outputs, row_status, detail) &
      bind(C, name="rm_solar_bulk_call") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_int32_t), value :: function
      integer(c_int64_t), value :: rows
      type(c_ptr), intent(in) :: inputs(*)
      integer(c_int64_t), intent(in) :: lengths(*)
      type(c_ptr), intent(in) :: outputs(*)
      type(c_ptr), value :: row_status
      type(c_ptr), value :: detail
    end function c_bulk_call
    function c_bulk_call_stats(function, rows, inputs, lengths, outputs, row_status, stats, detail) &
      bind(C, name="rm_solar_bulk_call_stats") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_int32_t), value :: function
      integer(c_int64_t), value :: rows
      type(c_ptr), intent(in) :: inputs(*)
      integer(c_int64_t), intent(in) :: lengths(*)
      type(c_ptr), intent(in) :: outputs(*)
      type(c_ptr), value :: row_status
      type(c_bulk_stats), intent(inout) :: stats
      type(c_ptr), value :: detail
    end function c_bulk_call_stats
    function c_bulk_stats_merge(dst, src, detail) bind(C, name="rm_solar_bulk_stats_merge") result(status)
      import
      integer(c_int32_t) :: status
      type(c_bulk_stats), intent(inout) :: dst
      type(c_bulk_stats), intent(in) :: src
      type(c_ptr), value :: detail
    end function c_bulk_stats_merge
  end interface

contains

  ! Prepare statistics. summary: ask for the summary. limits: limits to count rows below and at or
  ! above. bins > 0: a histogram of bins equal bins from low to high. first_row: row number of the
  ! first row of the call in the whole table. Call it again to start a new set of statistics.
  subroutine rm_solar_stats_setup(stats, summary, limits, low, high, bins, first_row)
    type(rm_solar_statistics), intent(out) :: stats
    logical, intent(in), optional :: summary
    real(c_double), intent(in), optional :: limits(:)
    real(c_double), intent(in), optional :: low, high
    integer, intent(in), optional :: bins
    integer(c_int64_t), intent(in), optional :: first_row
    integer :: i

    stats%parts = 0
    if (present(summary)) then
      if (summary) stats%parts = ior(stats%parts, 1_c_int32_t)
    end if
    if (present(limits)) then
      if (size(limits) > 0) then
        stats%parts = ior(stats%parts, 2_c_int32_t)
        allocate (stats%limits(size(limits)))
        do i = 1, size(limits)
          stats%limits(i)%limit = limits(i)
        end do
      end if
    end if
    if (present(bins)) then
      if (bins > 0 .and. present(low) .and. present(high)) then
        stats%parts = ior(stats%parts, 4_c_int32_t)
        stats%hist_low = low
        stats%hist_high = high
        allocate (stats%hist_counts(bins))
        stats%hist_counts = 0_c_int64_t
      end if
    end if
    if (present(first_row)) stats%first_row = first_row
  end subroutine rm_solar_stats_setup

  ! Move the Fortran fields into the C structure (pointers to the arrays of stats).
  subroutine to_c(stats)
    type(rm_solar_statistics), intent(inout), target :: stats

    stats%c = c_bulk_stats()
    stats%c%size = int(storage_size(stats%c) / 8, c_int64_t)
    stats%c%first_row = stats%first_row
    stats%c%parts = stats%parts
    stats%c%summary = stats%summary
    if (iand(stats%parts, 2_c_int32_t) /= 0) then
      stats%c%limit_count = int(size(stats%limits), c_int64_t)
      stats%c%limits = c_loc(stats%limits)
    end if
    if (iand(stats%parts, 4_c_int32_t) /= 0) then
      stats%c%histogram%low = stats%hist_low
      stats%c%histogram%high = stats%hist_high
      stats%c%histogram%bins = int(size(stats%hist_counts), c_int64_t)
      stats%c%histogram%counts = c_loc(stats%hist_counts)
      stats%c%histogram%below = stats%hist_below
      stats%c%histogram%above = stats%hist_above
    end if
  end subroutine to_c

  ! Move the numbers of the C structure back (the arrays were written in place).
  subroutine from_c(stats)
    type(rm_solar_statistics), intent(inout) :: stats

    stats%summary = stats%c%summary
    stats%hist_below = stats%c%histogram%below
    stats%hist_above = stats%c%histogram%above
  end subroutine from_c

  ! Add the statistics src to dst (the C library does it). They need the same setup. status 0, or
  ! 1 when the parts, limits, bins, edges differ (dst is not changed).
  subroutine rm_solar_stats_merge(dst, src, status)
    type(rm_solar_statistics), intent(inout), target :: dst
    type(rm_solar_statistics), intent(inout), target :: src
    integer(c_int32_t), intent(out) :: status

    call to_c(dst)
    call to_c(src)
    status = c_bulk_stats_merge(dst%c, src%c, c_null_ptr)
    if (status == 0) call from_c(dst)
  end subroutine rm_solar_stats_merge

  ! Run the function "name" on size(output) rows with one call of the C library.
  ! status is 0, or 1 for an unknown name or a bad length (nothing is written), or 3 for a
  ! missing input or too many inputs. Each input has size(output) values or one value.
  subroutine rm_solar_bulk_column(name, inputs, output, row_status, status, stats)
    character(len=*), intent(in) :: name
    type(rm_solar_input), intent(in), target :: inputs(:)
    real(c_double), intent(out), target :: output(:)
    integer(c_int32_t), intent(out), target :: row_status(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_solar_statistics), intent(inout), target, optional :: stats
    type(c_ptr) :: in_ptr(max_inputs), out_ptr(1)
    integer(c_int64_t) :: lengths(max_inputs)
    integer(c_int32_t) :: id
    integer :: i, n

    n = size(inputs)
    status = 1
    if (n > max_inputs .or. size(row_status) /= size(output)) return
    in_ptr = c_null_ptr
    lengths = 1_c_int64_t
    do i = 1, n
      lengths(i) = int(size(inputs(i)%v), c_int64_t)
      if (lengths(i) > 0) in_ptr(i) = c_loc(inputs(i)%v)
    end do
    status = c_bulk_function_id(trim(name)//c_null_char, id, c_null_ptr)
    if (status /= 0) return
    out_ptr(1) = c_null_ptr
    if (size(output) > 0) out_ptr(1) = c_loc(output)
    rm_solar_bulk_calls_made = rm_solar_bulk_calls_made + 1
    if (present(stats)) then
      call to_c(stats)
      if (size(output) == 0) then
        status = c_bulk_call_stats(id, 0_c_int64_t, in_ptr, lengths, out_ptr, c_null_ptr, stats%c, c_null_ptr)
      else
        status = c_bulk_call_stats(id, int(size(output), c_int64_t), in_ptr, lengths, out_ptr, &
          c_loc(row_status), stats%c, c_null_ptr)
      end if
      if (status == 0) call from_c(stats)
    else if (size(output) == 0) then
      status = c_bulk_call(id, 0_c_int64_t, in_ptr, lengths, out_ptr, c_null_ptr, c_null_ptr)
    else
      status = c_bulk_call(id, int(size(output), c_int64_t), in_ptr, lengths, out_ptr, &
        c_loc(row_status), c_null_ptr)
    end if
  end subroutine rm_solar_bulk_column

end module ricemath_solar_bulk
