*> Given the single-diode reference files, when each row is called, then the result is inside the
*> absolute tolerance of the row and each invalid row gives a status that is not 0.
*> Argument 1: the file tests/data/single_diode.tsv. Argument 2: the file tests/data/single_diode_f32.tsv.
IDENTIFICATION DIVISION.
PROGRAM-ID. DIODEREPLAY.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT REF-FILE ASSIGN TO DYNAMIC W-PATH
        ORGANIZATION IS LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD REF-FILE.
01 REF-LINE PIC X(900).
WORKING-STORAGE SECTION.
COPY RMSOLAR-STRUCTS.
01 W-PATH PIC X(256).
01 W-TAB PIC X VALUE X"09".
01 W-FIELDS.
   05 W-F PIC X(80) OCCURS 16 TIMES.
01 W-I PIC 9(3).
01 W-A COMP-2 OCCURS 10 TIMES.
01 W-A32 COMP-1 OCCURS 10 TIMES.
01 W-O COMP-2.
01 W-O32 COMP-1.
01 W-WANT COMP-2.
01 W-TOL COMP-2.
01 W-GOT COMP-2.
01 W-STATUS PIC S9(9) COMP-5.
01 W-FAILS PIC 9(6) VALUE 0.
01 W-ROWS PIC 9(6) VALUE 0.
01 W-INVALID PIC 9(6) VALUE 0.
01 W-SINGLE PIC 9 VALUE 0.
01 W-EOF PIC 9 VALUE 0.
PROCEDURE DIVISION.
MAIN-LOGIC.
    MOVE 0 TO W-SINGLE
    ACCEPT W-PATH FROM ARGUMENT-VALUE
    PERFORM REPLAY-FILE
    MOVE 1 TO W-SINGLE
    ACCEPT W-PATH FROM ARGUMENT-VALUE
    PERFORM REPLAY-FILE
    *> One invalid input: a negative voltage.
    MOVE -1.0 TO W-A(1)
    MOVE 6.0 TO W-A(2)
    MOVE 1.0E-10 TO W-A(3)
    MOVE 1.8 TO W-A(4)
    MOVE 0.3 TO W-A(5)
    MOVE 300.0 TO W-A(6)
    CALL "rm_solar_current_at_voltage" USING BY VALUE W-A(1) BY VALUE W-A(2) BY VALUE W-A(3)
        BY VALUE W-A(4) BY VALUE W-A(5) BY VALUE W-A(6) BY REFERENCE W-O
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    END-CALL
    IF W-STATUS = 0
        DISPLAY "FAIL current_at_voltage with a negative voltage gave status 0"
        ADD 1 TO W-FAILS
    END-IF
    IF W-FAILS NOT = 0
        DISPLAY "single diode: " W-FAILS " failed"
        MOVE 1 TO RETURN-CODE
    ELSE
        DISPLAY "single diode: ok"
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
        W-F(7) W-F(8) W-F(9) W-F(10) W-F(11) W-F(12) W-F(13) W-F(14) W-F(15) W-F(16)
    END-UNSTRING
    *> NUMVAL-F cannot read nan or inf: those rows are left to the other languages.
    PERFORM VARYING W-I FROM 2 BY 1 UNTIL W-I > 11
        IF W-F(W-I)(1:1) = "n" OR W-F(W-I)(1:1) = "i" OR W-F(W-I)(1:2) = "-i"
            EXIT PARAGRAPH
        END-IF
    END-PERFORM
    MOVE 0 TO W-GOT
    PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > 10
        IF W-F(W-I + 1) NOT = "-"
            COMPUTE W-A(W-I) = FUNCTION NUMVAL-F(W-F(W-I + 1))
            MOVE W-A(W-I) TO W-A32(W-I)
        ELSE
            MOVE 0 TO W-A(W-I) W-A32(W-I)
        END-IF
    END-PERFORM
    MOVE -1 TO W-STATUS
    EVALUATE FUNCTION TRIM(W-F(1))
        WHEN "desoto_parameters"
            IF W-SINGLE = 1
                CALL "rmcob_desoto_parameters_f32" USING W-A32(1) W-A32(2) W-A32(3) W-A32(4) W-A32(5) W-A32(6) W-A32(7) W-A32(8) W-A32(9) W-A32(10) RM-DESOTO-F32
                    RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                EVALUATE FUNCTION TRIM(W-F(16))
                    WHEN "il" MOVE RM-DESOTO-F32-IL TO W-GOT
                    WHEN "i0" MOVE RM-DESOTO-F32-I0 TO W-GOT
                    WHEN "a" MOVE RM-DESOTO-F32-A TO W-GOT
                    WHEN "rs" MOVE RM-DESOTO-F32-RS TO W-GOT
                    WHEN "rsh" MOVE RM-DESOTO-F32-RSH TO W-GOT
                END-EVALUATE
            ELSE
                CALL "rm_solar_desoto_parameters" USING BY VALUE W-A(1) BY VALUE W-A(2) BY VALUE W-A(3) BY VALUE W-A(4) BY VALUE W-A(5) BY VALUE W-A(6) BY VALUE W-A(7) BY VALUE W-A(8) BY VALUE W-A(9) BY VALUE W-A(10) BY REFERENCE RM-DESOTO
                    BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                EVALUATE FUNCTION TRIM(W-F(16))
                    WHEN "il" MOVE RM-DESOTO-IL TO W-GOT
                    WHEN "i0" MOVE RM-DESOTO-I0 TO W-GOT
                    WHEN "a" MOVE RM-DESOTO-A TO W-GOT
                    WHEN "rs" MOVE RM-DESOTO-RS TO W-GOT
                    WHEN "rsh" MOVE RM-DESOTO-RSH TO W-GOT
                END-EVALUATE
            END-IF
        WHEN "current_at_voltage"
            IF W-SINGLE = 1
                CALL "rmcob_current_at_voltage_f32" USING W-A32(1) W-A32(2) W-A32(3) W-A32(4) W-A32(5) W-A32(6) W-O32
                    RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O32 TO W-GOT
            ELSE
                CALL "rm_solar_current_at_voltage" USING BY VALUE W-A(1) BY VALUE W-A(2) BY VALUE W-A(3) BY VALUE W-A(4) BY VALUE W-A(5) BY VALUE W-A(6) BY REFERENCE W-O
                    BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O TO W-GOT
            END-IF
        WHEN "voltage_at_current"
            IF W-SINGLE = 1
                CALL "rmcob_voltage_at_current_f32" USING W-A32(1) W-A32(2) W-A32(3) W-A32(4) W-A32(5) W-A32(6) W-O32
                    RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O32 TO W-GOT
            ELSE
                CALL "rm_solar_voltage_at_current" USING BY VALUE W-A(1) BY VALUE W-A(2) BY VALUE W-A(3) BY VALUE W-A(4) BY VALUE W-A(5) BY VALUE W-A(6) BY REFERENCE W-O
                    BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O TO W-GOT
            END-IF
        WHEN "open_circuit_voltage"
            IF W-SINGLE = 1
                CALL "rmcob_open_circuit_voltage_f32" USING W-A32(1) W-A32(2) W-A32(3) W-A32(4) W-A32(5) W-O32
                    RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O32 TO W-GOT
            ELSE
                CALL "rm_solar_open_circuit_voltage" USING BY VALUE W-A(1) BY VALUE W-A(2) BY VALUE W-A(3) BY VALUE W-A(4) BY VALUE W-A(5) BY REFERENCE W-O
                    BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O TO W-GOT
            END-IF
        WHEN "short_circuit_current"
            IF W-SINGLE = 1
                CALL "rmcob_short_circuit_current_f32" USING W-A32(1) W-A32(2) W-A32(3) W-A32(4) W-A32(5) W-O32
                    RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O32 TO W-GOT
            ELSE
                CALL "rm_solar_short_circuit_current" USING BY VALUE W-A(1) BY VALUE W-A(2) BY VALUE W-A(3) BY VALUE W-A(4) BY VALUE W-A(5) BY REFERENCE W-O
                    BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                MOVE W-O TO W-GOT
            END-IF
        WHEN "max_power_point"
            IF W-SINGLE = 1
                CALL "rmcob_max_power_point_f32" USING W-A32(1) W-A32(2) W-A32(3) W-A32(4) W-A32(5) RM-MAX-POWER-F32
                    RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                EVALUATE FUNCTION TRIM(W-F(16))
                    WHEN "v_mp" MOVE RM-MAX-POWER-F32-V-MP TO W-GOT
                    WHEN "i_mp" MOVE RM-MAX-POWER-F32-I-MP TO W-GOT
                    WHEN "p_mp" MOVE RM-MAX-POWER-F32-P-MP TO W-GOT
                    WHEN "i_sc" MOVE RM-MAX-POWER-F32-I-SC TO W-GOT
                    WHEN "v_oc" MOVE RM-MAX-POWER-F32-V-OC TO W-GOT
                    WHEN "fill_factor" MOVE RM-MAX-POWER-F32-FILL-FACTOR TO W-GOT
                END-EVALUATE
            ELSE
                CALL "rm_solar_max_power_point" USING BY VALUE W-A(1) BY VALUE W-A(2) BY VALUE W-A(3) BY VALUE W-A(4) BY VALUE W-A(5) BY REFERENCE RM-MAX-POWER
                    BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
                END-CALL
                EVALUATE FUNCTION TRIM(W-F(16))
                    WHEN "v_mp" MOVE RM-MAX-POWER-V-MP TO W-GOT
                    WHEN "i_mp" MOVE RM-MAX-POWER-I-MP TO W-GOT
                    WHEN "p_mp" MOVE RM-MAX-POWER-P-MP TO W-GOT
                    WHEN "i_sc" MOVE RM-MAX-POWER-I-SC TO W-GOT
                    WHEN "v_oc" MOVE RM-MAX-POWER-V-OC TO W-GOT
                    WHEN "fill_factor" MOVE RM-MAX-POWER-FILL-FACTOR TO W-GOT
                END-EVALUATE
            END-IF
        WHEN OTHER
            DISPLAY "FAIL unknown function " FUNCTION TRIM(W-F(1))
            ADD 1 TO W-FAILS
            EXIT PARAGRAPH
    END-EVALUATE
    ADD 1 TO W-ROWS
    IF W-F(12)(1:1) NOT = "-"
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
            COMPUTE W-WANT = FUNCTION NUMVAL-F(W-F(13))
            COMPUTE W-TOL = FUNCTION NUMVAL-F(W-F(14))
            IF FUNCTION ABS(W-GOT - W-WANT) > W-TOL
                DISPLAY "FAIL row outside tolerance: " FUNCTION TRIM(W-F(1)) " " W-GOT " " W-WANT
                ADD 1 TO W-FAILS
            END-IF
        END-IF
    END-IF.
