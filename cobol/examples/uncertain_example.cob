*> Example of the -U calls: the plain call, the -U call, the note text and the status.
*> Build: cobc -x -free -I cobol/copy -o u cobol/examples/uncertain_example.cob cobol/src/rmsolar_u.cob libricemath_solar_capi.a -ldl -lpthread -lm
IDENTIFICATION DIVISION.
PROGRAM-ID. UEXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSOLAR-STRUCTS.
COPY RMSOLAR-UNCERTAIN.
01 W-SHOW PIC -9(6).9(6).
PROCEDURE DIVISION.
MAIN-LOGIC.
    *> ross_temperature(poa_global, temp_air, noct): inputs in plain order, each with a std_dev.
    MOVE 800 TO RM-U-VALUE-ITEM(1)
    MOVE 20 TO RM-U-VALUE-ITEM(2)
    MOVE 45 TO RM-U-VALUE-ITEM(3)
    MOVE 0 TO RM-U-STD-DEV-ITEM(3)
    MOVE 10 TO RM-U-STD-DEV-ITEM(1)
    MOVE 1 TO RM-U-STD-DEV-ITEM(2)
    CALL "RM-ROSS-TEMPERATURE-U" USING RM-U-VALUE RM-U-STD-DEV BY VALUE 0
        BY REFERENCE RM-U-OUT-VALUE RM-U-OUT-STD-DEV RM-U-OUT-NOTE BY VALUE 0
        BY REFERENCE RM-U-STATUS RM-U-FIELD
    END-CALL
    DISPLAY "status " RM-U-STATUS
    MOVE RM-U-OUT-VALUE-ITEM(1) TO W-SHOW
    DISPLAY "value " W-SHOW
    MOVE RM-U-OUT-STD-DEV-ITEM(1) TO W-SHOW
    DISPLAY "std_dev " W-SHOW
    MOVE RM-U-OUT-NOTE-ITEM(1) TO RM-U-NOTE
    CALL "RM-NOTE-TEXT-U" USING RM-U-NOTE RM-U-TEXT
    DISPLAY "note " RM-U-NOTE " " FUNCTION TRIM(RM-U-TEXT)
    *> A negative standard deviation is an error that names std_dev.
    MOVE -1 TO RM-U-STD-DEV-ITEM(1)
    CALL "RM-ROSS-TEMPERATURE-U" USING RM-U-VALUE RM-U-STD-DEV BY VALUE 0
        BY REFERENCE RM-U-OUT-VALUE RM-U-OUT-STD-DEV RM-U-OUT-NOTE BY VALUE 0
        BY REFERENCE RM-U-STATUS RM-U-FIELD
    END-CALL
    DISPLAY "status " RM-U-STATUS " field " FUNCTION TRIM(RM-U-FIELD)
    *> A value near the limit of its range gives the result and a warning that names the input.
    MOVE 1 TO RM-U-VALUE-ITEM(1)
    MOVE 1 TO RM-U-STD-DEV-ITEM(1)
    CALL "RM-RELATIVE-AIR-MASS-U" USING RM-U-VALUE RM-U-STD-DEV BY VALUE 0
        BY REFERENCE RM-U-OUT-VALUE RM-U-OUT-STD-DEV RM-U-OUT-NOTE BY VALUE 0
        BY REFERENCE RM-U-STATUS RM-U-FIELD
    END-CALL
    DISPLAY "status " RM-U-STATUS
    MOVE RM-U-OUT-NOTE-ITEM(1) TO RM-U-NOTE
    CALL "RM-NOTE-TEXT-U" USING RM-U-NOTE RM-U-TEXT
    DISPLAY "note " RM-U-NOTE " " FUNCTION TRIM(RM-U-TEXT)
    STOP RUN.
