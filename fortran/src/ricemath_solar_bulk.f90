! Bulk call of the ricemath-solar C library for Fortran arrays (capi/include/ricemath_solar_bulk.h).
! One call of rm_solar_bulk_column makes one call of the C function rm_solar_bulk_call for the
! whole column: the loop over the rows is in the C library. Each row is the plain function of
! the same name. A bad row has NaN in the output and a code that is not 0 in row_status:
! 0 ok, 1 invalid input, 2 no value, 3 other. An input array with one value is used for every
! row. The wrapper allocates nothing. A function has at most 8 inputs and one result.
module ricemath_solar_bulk
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: rm_solar_input, rm_solar_bulk_column, rm_solar_bulk_calls_made

  integer, parameter :: max_inputs = 8

  ! One input column. An array of one value is used for every row.
  type :: rm_solar_input
    real(c_double), allocatable :: v(:)
  end type rm_solar_input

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
  end interface

contains

  ! Run the function "name" on size(output) rows with one call of the C library.
  ! status is 0, or 1 for an unknown name or a bad length (nothing is written), or 3 for a
  ! missing input or too many inputs. Each input has size(output) values or one value.
  subroutine rm_solar_bulk_column(name, inputs, output, row_status, status)
    character(len=*), intent(in) :: name
    type(rm_solar_input), intent(in), target :: inputs(:)
    real(c_double), intent(out), target :: output(:)
    integer(c_int32_t), intent(out), target :: row_status(:)
    integer(c_int32_t), intent(out) :: status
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
    if (size(output) == 0) then
      status = c_bulk_call(id, 0_c_int64_t, in_ptr, lengths, out_ptr, c_null_ptr, c_null_ptr)
    else
      status = c_bulk_call(id, int(size(output), c_int64_t), in_ptr, lengths, out_ptr, &
        c_loc(row_status), c_null_ptr)
    end if
  end subroutine rm_solar_bulk_column

end module ricemath_solar_bulk
