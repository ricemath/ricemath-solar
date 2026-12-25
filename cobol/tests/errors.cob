*> Given invalid inputs, when each function is called, then the status is not 0, the field is named
*> and the output is not written.
IDENTIFICATION DIVISION.
PROGRAM-ID. ERRORS.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSOLAR-STRUCTS.
01 W-IN COMP-2.
01 W-OUT COMP-2.
01 W-STATUS PIC S9(9) COMP-5.
01 W-FAILS PIC 9(4) VALUE 0.
PROCEDURE DIVISION.
MAIN-LOGIC.
    *> delta_t: a year outside [-2000, 6000].
    MOVE 9000.0 TO W-IN
    MOVE 12.5 TO W-OUT
    CALL "rm_solar_delta_t" USING BY VALUE W-IN BY REFERENCE W-OUT
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    *> The C library pads the field name with NUL bytes: turn them into spaces before a compare.
    INSPECT RM-ERROR-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
    IF W-STATUS = 0 OR FUNCTION TRIM(RM-ERROR-DETAIL-FIELD) NOT = "year" OR W-OUT NOT = 12.5
        DISPLAY "FAIL delta_t status " W-STATUS " field " FUNCTION TRIM(RM-ERROR-DETAIL-FIELD)
        ADD 1 TO W-FAILS
    END-IF
    *> delta_t: a valid year gives status 0.
    MOVE 2000.0 TO W-IN
    CALL "rm_solar_delta_t" USING BY VALUE W-IN BY REFERENCE W-OUT
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    IF W-STATUS NOT = 0
        DISPLAY "FAIL delta_t valid status " W-STATUS
        ADD 1 TO W-FAILS
    END-IF
    *> haurwitz_ghi: a zenith above 180 degrees.
    MOVE 400.0 TO W-IN
    CALL "rm_solar_haurwitz_ghi" USING BY VALUE W-IN BY REFERENCE W-OUT
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    *> The C library pads the field name with NUL bytes: turn them into spaces before a compare.
    INSPECT RM-ERROR-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
    IF W-STATUS = 0 OR FUNCTION TRIM(RM-ERROR-DETAIL-FIELD) NOT = "zenith"
        DISPLAY "FAIL haurwitz_ghi status " W-STATUS " field " FUNCTION TRIM(RM-ERROR-DETAIL-FIELD)
        ADD 1 TO W-FAILS
    END-IF
    IF W-FAILS NOT = 0
        DISPLAY "errors: " W-FAILS " failed"
        MOVE 1 TO RETURN-CODE
    ELSE
        DISPLAY "errors: ok"
    END-IF
    STOP RUN.
