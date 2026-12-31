#!/bin/sh
# Build and run the COBOL tests with cobc (GnuCOBOL 3 or later), from the repository root.
# Argument 1: the C library archive. 2: the fixture results file. 3: the build folder.
set -eu
lib=$1
results=$2
out=$3
mkdir -p "$out"
flags="-free -I cobol/copy -I capi/include -static"
ldf="-ldl -lpthread -lm"
# shellcheck disable=SC2086
cobc -x $flags -o "$out/replay" cobol/tests/replay.cob cobol/tests/rmcalls.cob cobol/src/rmsolar_f32.c "$lib" $ldf
RICEMATH_SOLAR_RESULTS="$results" "$out/replay"
# shellcheck disable=SC2086
cobc -x $flags -o "$out/errors" cobol/tests/errors.cob "$lib" $ldf
"$out/errors"
# shellcheck disable=SC2086
cobc -x $flags -o "$out/example" cobol/examples/example.cob "$lib" $ldf
"$out/example" > "$out/example.out"
diff -u cobol/examples/example.expected "$out/example.out"
# The DISC functions replay tests/data/disc.tsv and tests/data/disc_f32.tsv.
# shellcheck disable=SC2086
cobc -x $flags -o "$out/disc" cobol/tests/disc.cob cobol/src/rmsolar_f32.c "$lib" $ldf
"$out/disc" tests/data/disc.tsv tests/data/disc_f32.tsv
# The single-diode functions replay tests/data/single_diode.tsv and tests/data/single_diode_f32.tsv.
# shellcheck disable=SC2086
cobc -x $flags -o "$out/single_diode" cobol/tests/single_diode.cob cobol/tests/rmparse.c cobol/src/rmsolar_f32.c "$lib" $ldf
"$out/single_diode" tests/data/single_diode.tsv tests/data/single_diode_f32.tsv
# The -U calls: the example and the replay of the uncertain reference table.
# shellcheck disable=SC2086
cobc -x $flags -o "$out/uexample" cobol/examples/uncertain_example.cob cobol/src/rmsolar_u.cob "$lib" $ldf
"$out/uexample" > "$out/uexample.out"
diff -u cobol/examples/uncertain_example.expected "$out/uexample.out"
# shellcheck disable=SC2086
cobc -x $flags -o "$out/ureference" cobol/tests/uncertain_reference.cob cobol/src/rmsolar_u.cob "$lib" $ldf
"$out/ureference" tests/data/uncertain_reference.tsv

# Bulk calls and running statistics use the C layout from RMSOLAR-BULK.
# shellcheck disable=SC2086
cobc -x $flags -o "$out/bulk" cobol/tests/bulk.cob "$lib" $ldf
"$out/bulk"
