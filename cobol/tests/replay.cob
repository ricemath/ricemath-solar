*> Given the native fixture results, when each row is replayed through the COBOL calls,
*> then the result bits, the status and the name of the reported field agree.
*> The file name is in the environment variable RICEMATH_SOLAR_RESULTS.
IDENTIFICATION DIVISION.
PROGRAM-ID. REPLAY.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT RESULTS ASSIGN TO DYNAMIC W-PATH
        ORGANIZATION IS LINE SEQUENTIAL
        FILE STATUS IS W-FS.
DATA DIVISION.
FILE SECTION.
FD RESULTS.
01 RESULT-LINE PIC X(8192).
WORKING-STORAGE SECTION.
COPY RMSOLAR-NAMES.
01 W-PATH PIC X(1024).
01 W-FS PIC XX.
01 C1 PIC X(8).
01 C2 PIC X(8).
01 C3 PIC X(8).
01 C4 PIC X(256).
01 C5 PIC X(2048).
01 C6 PIC X(2048).
01 C7 PIC X(16).
01 C8 PIC X(64).
01 W-NAME PIC X(40).
01 W-NARGS PIC S9(9) COMP-5.
01 W-ARGS.
    05 W-ARG-B PIC X(8) OCCURS 64.
01 W-ARGSF.
    05 W-ARGF-B PIC X(4) OCCURS 64.
01 W-NRES PIC S9(9) COMP-5.
01 W-RESULTS.
    05 W-RES-B PIC X(8) OCCURS 16.
01 W-STATUS PIC S9(9) COMP-5.
01 W-FIELD PIC X(32).
01 W-KNOWN PIC 9.
01 W-EXPECTED-STATUS PIC S9(9) COMP-5.
01 W-INDEX PIC S9(9) COMP-5.
01 W-ROWS PIC 9(9) VALUE 0.
01 W-DIFFS PIC 9(9) VALUE 0.
01 W-END-COUNT PIC 9(9) VALUE 0.
01 W-HAS-END PIC 9 VALUE 0.
01 W-SEEN PIC 9(9) OCCURS 64 VALUE 0.
01 W-K PIC S9(9) COMP-5.
01 W-POS PIC S9(9) COMP-5.
01 W-LEN PIC S9(9) COMP-5.
01 W-OK PIC 9.
01 W-WORD PIC X(16).
01 W-BYTES PIC X(8).
01 W-HI PIC S9(9) COMP-5.
01 W-LO PIC S9(9) COMP-5.
01 W-CODE PIC S9(9) COMP-5.
01 W-DIGIT PIC X.
01 W-FBYTES PIC X(4).
01 W-SIGN PIC S9(9) COMP-5.
01 W-EXP PIC S9(9) COMP-5.
01 W-MANT PIC S9(18) COMP-5.
01 W-BITS PIC S9(18) COMP-5.
01 W-SHIFT PIC S9(9) COMP-5.
01 W-HEAD PIC S9(18) COMP-5.
01 W-IS-F32 PIC 9 VALUE 0.
01 W-ACTUAL PIC X(64).
01 W-EXPECTED-FIELD PIC X(64).
01 W-SHOWN PIC 9(3) VALUE 0.
01 W-RBIT PIC S9(9) COMP-5.
01 W-STICKY PIC S9(9) COMP-5.
01 W-Q PIC S9(18) COMP-5.
01 W-REM PIC S9(18) COMP-5.
01 W-DIV PIC S9(18) COMP-5.
PROCEDURE DIVISION.
MAIN-LOGIC.
    ACCEPT W-PATH FROM ENVIRONMENT "RICEMATH_SOLAR_RESULTS"
    IF W-PATH = SPACES
        DISPLAY "RICEMATH_SOLAR_RESULTS must name the native fixture results file"
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    OPEN INPUT RESULTS
    IF W-FS NOT = "00"
        DISPLAY "cannot open " FUNCTION TRIM(W-PATH)
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM UNTIL W-FS NOT = "00"
        READ RESULTS
        IF W-FS = "00"
            PERFORM ONE-LINE
        END-IF
    END-PERFORM
    CLOSE RESULTS
    IF W-HAS-END = 0
        DISPLAY "missing END record"
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    IF W-ROWS NOT = W-END-COUNT
        DISPLAY "R rows " W-ROWS " differ from END " W-END-COUNT
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    *>  The first 55 names have rows in the shared fixtures; the single-diode names have their own replay.
    PERFORM VARYING W-K FROM 1 BY 1 UNTIL W-K > 55
        IF W-SEEN(W-K) = 0
            DISPLAY "no row for function " FUNCTION TRIM(RM-NAME(W-K))
            MOVE 1 TO RETURN-CODE
            STOP RUN
        END-IF
    END-PERFORM
    DISPLAY "COBOL replay: " W-ROWS " rows, " W-DIFFS " differences"
    IF W-DIFFS NOT = 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

ONE-LINE.
    IF W-HAS-END = 1
        DISPLAY "data after END"
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    IF RESULT-LINE(1:3) = "END"
        MOVE FUNCTION NUMVAL(RESULT-LINE(4:20)) TO W-END-COUNT
        MOVE 1 TO W-HAS-END
    ELSE
        PERFORM REPLAY-ROW
    END-IF.

REPLAY-ROW.
    ADD 1 TO W-ROWS
    MOVE SPACES TO C1 C2 C3 C4 C5 C6 C7 C8
    UNSTRING RESULT-LINE DELIMITED BY X"09"
        INTO C1 C2 C3 C4 C5 C6 C7 C8
    IF C1 NOT = "R"
        DISPLAY "bad row: " RESULT-LINE(1:80)
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    COMPUTE W-INDEX = FUNCTION NUMVAL(C3)
*>  Function numbers 55 and 56 are the Perez functions and 57 to 62 the single-diode functions;
*>  their own tests replay them.
    IF W-INDEX < 55
        PERFORM REPLAY-KNOWN-ROW
    END-IF.

REPLAY-KNOWN-ROW.
    IF W-INDEX < 0 OR W-INDEX >= RM-NAME-COUNT
        DISPLAY "unknown function number: " C3
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    ADD 1 TO W-SEEN(W-INDEX + 1)
    MOVE 0 TO W-IS-F32
    IF C2 = "f32"
        MOVE 1 TO W-IS-F32
    END-IF
    MOVE SPACES TO W-NAME
    IF C2 = "f32"
        STRING FUNCTION TRIM(RM-NAME(W-INDEX + 1)) "_f32" DELIMITED BY SIZE INTO W-NAME
    ELSE
        IF C2 = "f64"
            MOVE RM-NAME(W-INDEX + 1) TO W-NAME
        ELSE
            DISPLAY "unknown kind: " C2
            MOVE 1 TO RETURN-CODE
            STOP RUN
        END-IF
    END-IF

    MOVE 0 TO W-NARGS
    IF C5 NOT = "-"
        COMPUTE W-LEN = FUNCTION LENGTH(FUNCTION TRIM(C5))
        COMPUTE W-NARGS = (W-LEN + 1) / 17
        PERFORM VARYING W-K FROM 1 BY 1 UNTIL W-K > W-NARGS
            COMPUTE W-POS = (W-K - 1) * 17 + 1
            MOVE C5(W-POS:16) TO W-WORD
            PERFORM HEX-TO-BYTES
            MOVE W-BYTES TO W-ARG-B(W-K)
            PERFORM WORD-TO-FLOAT
            MOVE W-FBYTES TO W-ARGF-B(W-K)
        END-PERFORM
    END-IF

    CALL "RMCALLS" USING W-NAME W-NARGS W-ARGS W-ARGSF W-NRES W-RESULTS
        W-STATUS W-FIELD W-KNOWN
    IF W-KNOWN = 0
        DISPLAY "function not in the binding: " FUNCTION TRIM(W-NAME)
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    MOVE "-" TO W-ACTUAL
    IF W-STATUS NOT = 0
        MOVE SPACES TO W-ACTUAL
        UNSTRING W-FIELD DELIMITED BY X"00" INTO W-ACTUAL
        IF W-ACTUAL = SPACES
            MOVE "-" TO W-ACTUAL
        END-IF
    END-IF

    COMPUTE W-EXPECTED-STATUS = FUNCTION NUMVAL(C7)
    MOVE C8 TO W-EXPECTED-FIELD
*>  The native stream puts the invalid values of table_iam at position 2, C puts it at 3.
    IF RM-NAME(W-INDEX + 1) = "table_iam" AND W-EXPECTED-STATUS = 769
        AND W-EXPECTED-FIELD = "values"
        MOVE 1025 TO W-EXPECTED-STATUS
    END-IF

    MOVE 1 TO W-OK
    IF W-STATUS NOT = W-EXPECTED-STATUS OR W-ACTUAL NOT = W-EXPECTED-FIELD
        MOVE 0 TO W-OK
    END-IF
    MOVE 0 TO W-LEN
    IF C6 NOT = "-"
        COMPUTE W-LEN = (FUNCTION LENGTH(FUNCTION TRIM(C6)) + 1) / 17
    END-IF
    IF W-OK = 1 AND W-NRES NOT = W-LEN
        MOVE 0 TO W-OK
    END-IF
    IF W-OK = 1
        PERFORM VARYING W-K FROM 1 BY 1 UNTIL W-K > W-NRES
            COMPUTE W-POS = (W-K - 1) * 17 + 1
            MOVE C6(W-POS:16) TO W-WORD
            IF W-IS-F32 = 1
                PERFORM WORD-TO-FLOAT
                IF W-FBYTES NOT = W-RES-B(W-K)(1:4)
                    MOVE 0 TO W-OK
                END-IF
            ELSE
                PERFORM HEX-TO-BYTES
                IF W-BYTES NOT = W-RES-B(W-K)
                    MOVE 0 TO W-OK
                END-IF
            END-IF
        END-PERFORM
    END-IF
    IF W-OK = 0
        ADD 1 TO W-DIFFS
        IF W-SHOWN < 10
            ADD 1 TO W-SHOWN
            DISPLAY "difference " FUNCTION TRIM(W-NAME) " " FUNCTION TRIM(C4)
                " " W-STATUS " " FUNCTION TRIM(W-ACTUAL)
        END-IF
    END-IF.

*>  Convert the sixteen hexadecimal digits of W-WORD into the eight bytes of a double.
HEX-TO-BYTES.
    PERFORM VARYING W-POS FROM 0 BY 1 UNTIL W-POS > 7
        MOVE W-WORD(W-POS * 2 + 1:1) TO W-DIGIT
        PERFORM DIGIT-VALUE
        MOVE W-CODE TO W-HI
        MOVE W-WORD(W-POS * 2 + 2:1) TO W-DIGIT
        PERFORM DIGIT-VALUE
        MOVE W-CODE TO W-LO
        COMPUTE W-CODE = W-HI * 16 + W-LO + 1
        MOVE FUNCTION CHAR(W-CODE) TO W-BYTES(8 - W-POS:1)
    END-PERFORM.

*>  Convert the double in W-WORD, which holds a single precision value, to the four
*>  bytes of a float. The double is rounded to the nearest float, ties to even, as `as f32` does.
WORD-TO-FLOAT.
    MOVE 0 TO W-HEAD
    PERFORM VARYING W-POS FROM 0 BY 1 UNTIL W-POS > 8
        MOVE W-WORD(W-POS + 1:1) TO W-DIGIT
        PERFORM DIGIT-VALUE
        COMPUTE W-HEAD = W-HEAD * 16 + W-CODE
    END-PERFORM
*>  W-HEAD holds the sign, the 11 exponent bits and the top 24 bits of the mantissa.
    COMPUTE W-MANT = FUNCTION MOD(W-HEAD, 16777216)
    COMPUTE W-EXP = FUNCTION MOD(FUNCTION INTEGER-PART(W-HEAD / 16777216), 2048)
    COMPUTE W-SIGN = FUNCTION INTEGER-PART(W-HEAD / 34359738368)
*>  The lowest of the 24 bits is the rounding bit; the seven last digits are the sticky bits.
    COMPUTE W-RBIT = FUNCTION MOD(W-MANT, 2)
    COMPUTE W-MANT = FUNCTION INTEGER-PART(W-MANT / 2)
    MOVE 0 TO W-STICKY
    IF W-WORD(10:7) NOT = "0000000"
        MOVE 1 TO W-STICKY
    END-IF
    IF W-EXP = 0
        COMPUTE W-BITS = W-SIGN * 2147483648
    ELSE
        IF W-EXP = 2047
            COMPUTE W-BITS = W-SIGN * 2147483648 + 255 * 8388608 + W-MANT
        ELSE
            COMPUTE W-EXP = W-EXP - 896
            IF W-EXP >= 1
                COMPUTE W-BITS = W-EXP * 8388608 + W-MANT
                IF W-RBIT = 1 AND (W-STICKY = 1 OR FUNCTION MOD(W-MANT, 2) = 1)
                    ADD 1 TO W-BITS
                END-IF
                IF W-BITS >= 2139095040
                    MOVE 2139095040 TO W-BITS
                END-IF
                COMPUTE W-BITS = W-BITS + W-SIGN * 2147483648
            ELSE
                COMPUTE W-SHIFT = 1 - W-EXP
                IF W-SHIFT > 25
                    COMPUTE W-BITS = W-SIGN * 2147483648
                ELSE
                    COMPUTE W-DIV = 2 ** (W-SHIFT + 1)
                    COMPUTE W-MANT = (8388608 + W-MANT) * 2 + W-RBIT
                    COMPUTE W-Q = FUNCTION INTEGER-PART(W-MANT / W-DIV)
                    COMPUTE W-REM = FUNCTION MOD(W-MANT, W-DIV)
                    IF W-REM * 2 > W-DIV
                        OR (W-REM * 2 = W-DIV AND (W-STICKY = 1 OR FUNCTION MOD(W-Q, 2) = 1))
                        ADD 1 TO W-Q
                    END-IF
                    COMPUTE W-BITS = W-SIGN * 2147483648 + W-Q
                END-IF
            END-IF
        END-IF
    END-IF
    PERFORM VARYING W-POS FROM 1 BY 1 UNTIL W-POS > 4
        COMPUTE W-CODE = FUNCTION MOD(W-BITS, 256) + 1
        MOVE FUNCTION CHAR(W-CODE) TO W-FBYTES(W-POS:1)
        COMPUTE W-BITS = FUNCTION INTEGER-PART(W-BITS / 256)
    END-PERFORM.

DIGIT-VALUE.
    COMPUTE W-CODE = FUNCTION ORD(W-DIGIT) - 1
    IF W-CODE <= 57
        SUBTRACT 48 FROM W-CODE
    ELSE
        SUBTRACT 87 FROM W-CODE
    END-IF.

END PROGRAM REPLAY.
