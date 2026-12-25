*> Given the DISC reference files, when each row is called, then the result is inside the row
*> tolerance and each invalid row gives a status that is not 0.
*> Argument 1: the file tests/data/disc.tsv. Argument 2: the file tests/data/disc_f32.tsv.
IDENTIFICATION DIVISION.
PROGRAM-ID. DISCREPLAY.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT REF-FILE ASSIGN TO DYNAMIC W-PATH
        ORGANIZATION IS LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD REF-FILE.
01 REF-LINE PIC X(600).
WORKING-STORAGE SECTION.
COPY RMSOLAR-STRUCTS.
01 W-PATH PIC X(256).
01 W-TAB PIC X VALUE X"09".
01 W-FIELDS.
   05 W-F PIC X(80) OCCURS 17 TIMES.
01 W-I PIC 9(3).
01 W-NARGS PIC 9(3).
01 W-A COMP-2 OCCURS 4 TIMES.
01 W-A32 COMP-1 OCCURS 4 TIMES.
01 W-O COMP-2.
01 W-O32 COMP-1.
01 W-WANT COMP-2.
01 W-TOL COMP-2.
01 W-GOT COMP-2.
01 W-EPS COMP-2.
01 W-STATUS PIC S9(9) COMP-5.
01 W-FAILS PIC 9(6) VALUE 0.
01 W-ROWS PIC 9(6) VALUE 0.
01 W-INVALID PIC 9(6) VALUE 0.
01 W-SINGLE PIC 9 VALUE 0.
01 W-EOF PIC 9 VALUE 0.
PROCEDURE DIVISION.
MAIN-LOGIC.
    MOVE 0 TO W-SINGLE
    MOVE 2.220446049250313E-16 TO W-EPS
    ACCEPT W-PATH FROM ARGUMENT-VALUE
    PERFORM REPLAY-FILE
    MOVE 1 TO W-SINGLE
    MOVE 1.1920928955078125E-07 TO W-EPS
    ACCEPT W-PATH FROM ARGUMENT-VALUE
    PERFORM REPLAY-FILE
    *> One invalid input: a zenith of 90 degrees.
    MOVE 500.0 TO W-A(1)
    MOVE 90.0 TO W-A(2)
    MOVE 1361.0 TO W-A(3)
    MOVE 1.0 TO W-A(4)
    CALL "rm_solar_disc" USING BY VALUE W-A(1) BY VALUE W-A(2) BY VALUE W-A(3)
        BY VALUE W-A(4) BY REFERENCE W-O BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    IF W-STATUS = 0
        DISPLAY "FAIL disc zenith 90 gave status 0"
        ADD 1 TO W-FAILS
    END-IF
    IF W-FAILS NOT = 0
        DISPLAY "disc: " W-FAILS " failed"
        MOVE 1 TO RETURN-CODE
    ELSE
        DISPLAY "disc: ok"
    END-IF
    STOP RUN.

REPLAY-FILE.
    MOVE 0 TO W-ROWS W-INVALID W-EOF
    OPEN INPUT REF-FILE
    PERFORM UNTIL W-EOF = 1
        READ REF-FILE
            AT END MOVE 1 TO W-EOF
            NOT AT END PERFORM ONE-ROW
        END-READ
    END-PERFORM
    CLOSE REF-FILE
    IF W-ROWS < 100 OR W-INVALID = 0
        DISPLAY "FAIL too few rows in " FUNCTION TRIM(W-PATH)
        ADD 1 TO W-FAILS
    END-IF.

ONE-ROW.
    IF REF-LINE(1:1) = "#" OR REF-LINE(1:8) = "function"
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO W-FIELDS
    UNSTRING REF-LINE DELIMITED BY W-TAB INTO W-F(1) W-F(2) W-F(3) W-F(4) W-F(5) W-F(6)
        W-F(7) W-F(8) W-F(9) W-F(10) W-F(11) W-F(12) W-F(13) W-F(14) W-F(15) W-F(16) W-F(17)
    END-UNSTRING
    MOVE 0 TO W-NARGS
    *> NUMVAL-F cannot read nan or inf: those rows are left to the other languages.
    PERFORM VARYING W-I FROM 3 BY 1 UNTIL W-I > 12
        IF W-F(W-I)(1:1) = "n" OR W-F(W-I)(1:1) = "i" OR W-F(W-I)(1:2) = "-i"
            EXIT PARAGRAPH
        END-IF
    END-PERFORM
    PERFORM VARYING W-I FROM 3 BY 1 UNTIL W-I > 12
        IF W-F(W-I) NOT = "-"
            ADD 1 TO W-NARGS
            COMPUTE W-A(W-NARGS) = FUNCTION NUMVAL-F(W-F(W-I))
            MOVE W-A(W-NARGS) TO W-A32(W-NARGS)
        END-IF
    END-PERFORM
    MOVE -1 TO W-STATUS
    EVALUATE FUNCTION TRIM(W-F(1))
        WHEN "airmass_kasten1966"
            IF W-SINGLE = 1
                CALL "rmcob_airmass_kasten1966_f32" USING W-A32(1) W-O32
                    RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O32 TO W-GOT
            ELSE
                CALL "rm_solar_airmass_kasten1966" USING BY VALUE W-A(1) BY REFERENCE W-O
                    BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O TO W-GOT
            END-IF
        WHEN "disc_kn"
            IF W-SINGLE = 1
                CALL "rmcob_disc_kn_f32" USING W-A32(1) W-A32(2) W-O32
                    RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O32 TO W-GOT
            ELSE
                CALL "rm_solar_disc_kn" USING BY VALUE W-A(1) BY VALUE W-A(2)
                    BY REFERENCE W-O BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O TO W-GOT
            END-IF
        WHEN "disc"
            IF W-SINGLE = 1
                CALL "rmcob_disc_f32" USING W-A32(1) W-A32(2) W-A32(3) W-A32(4) W-O32
                    RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O32 TO W-GOT
            ELSE
                CALL "rm_solar_disc" USING BY VALUE W-A(1) BY VALUE W-A(2) BY VALUE W-A(3)
                    BY VALUE W-A(4) BY REFERENCE W-O BY REFERENCE RM-ERROR-DETAIL
                    RETURNING W-STATUS
                END-CALL
                MOVE W-O TO W-GOT
            END-IF
        WHEN OTHER
            DISPLAY "FAIL unknown function " FUNCTION TRIM(W-F(1))
            ADD 1 TO W-FAILS
            EXIT PARAGRAPH
    END-EVALUATE
    ADD 1 TO W-ROWS
    IF W-F(13)(1:1) NOT = "-"
        ADD 1 TO W-INVALID
        IF W-STATUS = 0
            DISPLAY "FAIL invalid row gave status 0: " FUNCTION TRIM(W-F(1))
            ADD 1 TO W-FAILS
        END-IF
    ELSE
        IF W-STATUS NOT = 0
            DISPLAY "FAIL valid row gave status " W-STATUS ": " FUNCTION TRIM(W-F(1))
            ADD 1 TO W-FAILS
        ELSE
            COMPUTE W-WANT = FUNCTION NUMVAL-F(W-F(14))
            COMPUTE W-TOL = FUNCTION NUMVAL-F(W-F(17)) * W-EPS * FUNCTION NUMVAL-F(W-F(16))
            IF FUNCTION ABS(W-GOT - W-WANT) > W-TOL
                DISPLAY "FAIL row outside tolerance: " FUNCTION TRIM(W-F(1)) " " W-GOT " " W-WANT
                ADD 1 TO W-FAILS
            END-IF
        END-IF
    END-IF.
