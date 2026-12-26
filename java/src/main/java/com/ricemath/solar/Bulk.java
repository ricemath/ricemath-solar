package com.ricemath.solar;

/** Bulk call: one call of the C library runs a function of the table on a whole column.
 * Each row is the plain function of the same name. Status codes: 0 ok, 1 invalid input, 2 no value, 3 other. */
public final class Bulk {
    private Bulk() {}

    /** Runs the plain function name on every row with one call of rm_solar_bulk_call. An input
     * array of length 1 is used for every row; any other input array has out.length values. A bad
     * row has NaN in out and a code that is not 0 in status; it does not stop the call.
     * @param name the name of the plain function, for example "ross_temperature"
     * @param inputs one array for each input of the function
     * @param out receives one result for each row
     * @param status receives one code for each row, as long as out
     * @throws IllegalArgumentException for an unknown name or a bad length; nothing is written
     * @throws SolarException when the C library refuses the arguments */
    public static void call(String name, double[][] inputs, double[] out, int[] status) {
        Native.bulk(name, inputs, out, status);
    }

    /** Returns the number of calls of rm_solar_bulk_call since the program started (for tests).
     * @return the number of C calls */
    public static long callsMade() { return Native.bulkCalls(); }
}
