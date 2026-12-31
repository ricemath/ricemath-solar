*> Given a reference input, when bulk statistics and merge run, then values
*> match the scalar call and counts survive chunk merging and bad inputs.
identification division.
program-id. bulk-checks.
environment division.
input-output section.
file-control.
    select ref-file assign to "tests/data/delta_t.tsv"
        organization is line sequential.
data division.
file section.
fd ref-file.
01 ref-line pic x(800).

working-storage section.
01 w-count binary-long-long unsigned value 1.
01 w-eof binary-char value 0.
01 w-rows binary-long value 0.
01 w-fields.
    05 w-f pic x(80) occurs 19.
01 w-tab pic x value x"09".

copy RMSOLAR-STRUCTS.
copy RMSOLAR-BULK.
01 saved-bulk pic x(296).
01 function-name pic x(32) value z"delta_t".
01 w-function-id binary-long unsigned.
01 w-status binary-long.
01 zenith comp-2 value 30.
01 scalar-result comp-2.
01 bulk-result comp-2.
01 input-pointers.
    05 input-pointer usage pointer.
01 output-pointers.
    05 output-pointer usage pointer.
01 row-w-status binary-long.
procedure division.
main-logic.
    open input ref-file
    perform until w-eof = 1
        read ref-file
            at end move 1 to w-eof
            not at end
                if ref-line(1:7) = "delta_t"
                    unstring ref-line delimited by w-tab into
                        w-f(1) w-f(2) w-f(3) w-f(4) w-f(5) w-f(6)
                        w-f(7) w-f(8) w-f(9) w-f(10) w-f(11) w-f(12)
                        w-f(13) w-f(14) w-f(15) w-f(16) w-f(17)
                        w-f(18) w-f(19)
                    end-unstring
                    if function trim(w-f(13)) = "-"
                        compute zenith = function numval(w-f(3))
                        move z"delta_t" to function-name
                        perform check-row
                        add 1 to w-rows
                    end-if
                end-if
        end-read
    end-perform
    close ref-file
    if w-rows < 10 perform fail-check end-if
    display "COBOL bulk statistics replay: " w-rows " rows good"
    move 0 to return-code
    goback.
check-row.
    initialize RM-BULK
    move length of RM-BULK to RM-BULK-SIZE
    move 1 to RM-BULK-PARTS
    if length of RM-BULK not = 296
        display "FAIL: bulk ABI size" move 1 to return-code goback
    end-if
    set input-pointer to address of zenith
    set output-pointer to address of bulk-result
    call "rm_solar_bulk_function_id" using
        by reference function-name w-function-id RM-ERROR-DETAIL
        returning w-status
    end-call
    if w-status not = 0 perform fail-check end-if
    call "rm_solar_delta_t" using by value zenith
        by reference scalar-result RM-ERROR-DETAIL returning w-status
    end-call
    if w-status not = 0 perform fail-check end-if
    call "rm_solar_bulk_call_stats" using
        by value w-function-id by value w-count
        by reference input-pointers by value 0
        by reference output-pointers row-w-status RM-BULK RM-ERROR-DETAIL
        returning w-status
    end-call
    if w-status not = 0 or row-w-status not = 0 or bulk-result not = scalar-result
        or RM-BULK-COUNT not = 1 or RM-BULK-MEAN not = scalar-result
        perform fail-check
    end-if
    move RM-BULK to saved-bulk
    call "rm_solar_bulk_stats_merge" using
        by reference RM-BULK saved-bulk RM-ERROR-DETAIL returning w-status
    end-call
    if w-status not = 0 or RM-BULK-COUNT not = 2
        or RM-BULK-MEAN not = scalar-result perform fail-check
    end-if
    move 16 to RM-BULK-PARTS
    call "rm_solar_bulk_stats_merge" using
        by reference RM-BULK saved-bulk RM-ERROR-DETAIL returning w-status
    end-call
    if w-status = 0 or RM-BULK-COUNT not = 2 perform fail-check end-if
    *> A failed row is counted and leaves the valid summary unchanged.
    move 1 to RM-BULK-PARTS
    move 9000 to zenith
    call "rm_solar_bulk_call_stats" using
        by value w-function-id w-count
        by reference input-pointers by value 0
        by reference output-pointers row-w-status RM-BULK RM-ERROR-DETAIL
        returning w-status
    end-call
    if w-status not = 0 or row-w-status not = 1
        or RM-BULK-COUNT not = 2 or RM-BULK-FAILED not = 1
        or RM-BULK-MEAN not = scalar-result perform fail-check
    end-if
    move z"unknown" to function-name
    call "rm_solar_bulk_function_id" using
        by reference function-name w-function-id RM-ERROR-DETAIL
        returning w-status
    end-call
    if w-status = 0 perform fail-check end-if
    continue.
fail-check.
    display "FAIL: bulk status " w-status
    move 1 to return-code
    stop run.
