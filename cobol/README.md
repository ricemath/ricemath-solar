# ricemath-solar, for COBOL

Call the C library from GnuCOBOL (3 or later). The copybooks are in `cobol/copy`. Build with `-static`,
because the C names are longer than 31 characters.

## Quick start

The program `cobol/tests/rmcalls.cob` calls every plain function with arguments `BY VALUE` and a result
`BY REFERENCE`. The status is the return value: 0 is success. A status other than 0 comes with the field name
in `RM-ERROR-DETAIL-FIELD` (copybook `RMSOLAR-STRUCTS`).

```sh
cobc -x -free -static -I cobol/copy -o replay cobol/tests/replay.cob cobol/tests/rmcalls.cob \
  libricemath_solar_capi.a -ldl -lpthread -lm
```

## Numbers with an uncertainty

The plain calls above do not change. This section is for a caller who knows how exact each input is.
Copy `RMSOLAR-UNCERTAIN` and compile `cobol/src/rmsolar_u.cob` with your program. Each C `_propagate`
function has an entry with the plain name in capitals and the ending `-U`, for example
`RM-HAURWITZ-GHI-U`. Three names are shortened to fit 31 characters: `EXTRATERR` for `EXTRATERRESTRIAL` and
`DIFF-FRAC` for `DIFFUSE-FRACTION`.

Here the plain call and the `-U` call, side by side. Both give the same nominal value. The arguments are
`value`, `std-dev`, `corr` (`BY VALUE 0` is the identity), `out-value`, `out-std-dev`, `out-note`, `grad`
(`BY VALUE 0` skips it), the status and the name of the failing field. A `0` standard deviation means an exact input.

```cobol
    CALL "rm_solar_haurwitz_ghi" USING BY VALUE W-ZENITH BY REFERENCE W-GHI
        BY REFERENCE RM-ERROR-DETAIL RETURNING W-STATUS
    MOVE 45 TO RM-U-VALUE-ITEM(1)
    MOVE 0.5 TO RM-U-STD-DEV-ITEM(1)
    CALL "RM-HAURWITZ-GHI-U" USING RM-U-VALUE RM-U-STD-DEV BY VALUE 0
        BY REFERENCE RM-U-OUT-VALUE RM-U-OUT-STD-DEV RM-U-OUT-NOTE BY VALUE 0
        BY REFERENCE RM-U-STATUS RM-U-FIELD
```

`RM-U-OUT-VALUE-ITEM(1)` has the same bits as the plain result. The standard deviation is the full sum of the
gradient terms `g(i) g(j) u(i) u(j) r(i,j)`. A negative, infinite or NaN `std_dev` gives an error and
`RM-U-FIELD` is `std_dev`.

### The note

After a call with status 0, read `RM-U-OUT-NOTE-ITEM(k)` for each output `k`. Note 0 is nothing to report.
Note 1 is `near_limit` (the result is complete, with a warning). Note 2 is unavailable (a jump; value and
standard deviation are NaN). Get the text with `CALL "RM-NOTE-TEXT-U" USING RM-U-NOTE RM-U-TEXT`.
The program `cobol/examples/uncertain_example.cob` shows the note text and the status;
its output is in `cobol/examples/uncertain_example.expected`.

## Release notes

See [CHANGELOG.md](../CHANGELOG.md).
