*> Example: delta_t and haurwitz_ghi through the C library. The status is the return value.
*> Build: cobc -x -free -static -I cobol/copy -o ex cobol/examples/example.cob libricemath_solar_capi.a -ldl -lpthread -lm
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSOLAR-STRUCTS.
01 W-YEAR COMP-2.
01 W-ZENITH COMP-2.
01 W-OUT COMP-2.
01 W-STATUS PIC S9(9) COMP-5.
01 W-SHOW PIC -9(6).9(4).
PROCEDURE DIVISION.
MAIN-LOGIC.
    MOVE 2000.0 TO W-YEAR
    CALL "rm_solar_delta_t" USING BY VALUE W-YEAR BY REFERENCE W-OUT
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    MOVE W-OUT TO W-SHOW
    DISPLAY "delta_t status " W-STATUS " seconds " W-SHOW
    MOVE 30.0 TO W-ZENITH
    CALL "rm_solar_haurwitz_ghi" USING BY VALUE W-ZENITH BY REFERENCE W-OUT
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    MOVE W-OUT TO W-SHOW
    DISPLAY "haurwitz_ghi status " W-STATUS " ghi " W-SHOW
    *> A year outside its range is an error that names the input.
    MOVE 9000.0 TO W-YEAR
    CALL "rm_solar_delta_t" USING BY VALUE W-YEAR BY REFERENCE W-OUT
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    INSPECT RM-ERROR-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
    DISPLAY "delta_t status " W-STATUS " field " FUNCTION TRIM(RM-ERROR-DETAIL-FIELD)
    STOP RUN.
