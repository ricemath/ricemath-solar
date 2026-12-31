*> Given a reference input, when bulk statistics and merge run, then values
*> match the scalar call and counts survive chunk merging and bad inputs.
identification division.
program-id. bulk-checks.
data division.
working-storage section.
copy RMSOLAR-STRUCTS.
copy RMSOLAR-BULK.
01 saved-bulk pic x(296).
01 function-name pic x(32) value z"haurwitz_ghi".
01 function-id binary-long unsigned.
01 code binary-long.
01 zenith comp-2 value 30.
01 scalar-result comp-2.
01 bulk-result comp-2.
01 input-pointers.
    05 input-pointer usage pointer.
01 output-pointers.
    05 output-pointer usage pointer.
01 row-code binary-long.
procedure division.
main-logic.
    initialize RM-BULK
    move length of RM-BULK to RM-BULK-SIZE
    move 1 to RM-BULK-PARTS
    if length of RM-BULK not = 296
        display "FAIL: bulk ABI size" move 1 to return-code goback
    end-if
    set input-pointer to address of zenith
    set output-pointer to address of bulk-result
    call "rm_solar_bulk_function_id" using
        by reference function-name function-id RM-ERROR-DETAIL
        returning code
    end-call
    if code not = 0 perform fail-check end-if
    call "rm_solar_haurwitz_ghi" using by value zenith
        by reference scalar-result RM-ERROR-DETAIL returning code
    end-call
    if code not = 0 perform fail-check end-if
    call "rm_solar_bulk_call_stats" using
        by value function-id by value as binary-long-long unsigned 1
        by reference input-pointers by value 0
        by reference output-pointers row-code RM-BULK RM-ERROR-DETAIL
        returning code
    end-call
    if code not = 0 or row-code not = 0 or bulk-result not = scalar-result
        or RM-BULK-COUNT not = 1 or RM-BULK-MEAN not = scalar-result
        perform fail-check
    end-if
    move RM-BULK to saved-bulk
    call "rm_solar_bulk_stats_merge" using
        by reference RM-BULK saved-bulk RM-ERROR-DETAIL returning code
    end-call
    if code not = 0 or RM-BULK-COUNT not = 2
        or RM-BULK-MEAN not = scalar-result perform fail-check
    end-if
    move 16 to RM-BULK-PARTS
    call "rm_solar_bulk_stats_merge" using
        by reference RM-BULK saved-bulk RM-ERROR-DETAIL returning code
    end-call
    if code = 0 or RM-BULK-COUNT not = 2 perform fail-check end-if
    move z"unknown" to function-name
    call "rm_solar_bulk_function_id" using
        by reference function-name function-id RM-ERROR-DETAIL
        returning code
    end-call
    if code = 0 perform fail-check end-if
    display "COBOL bulk statistics: good"
    move 0 to return-code
    goback.
fail-check.
    display "FAIL: bulk status " code
    move 1 to return-code
    stop run.
