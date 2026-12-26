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

    /** One set of statistics of results. A failed row is counted and left out.
     * @param count rows with a value
     * @param failed rows with a code that is not 0, or a result that is not finite
     * @param mean mean of the values
     * @param stdDev standard deviation of the values
     * @param hasMin true when a smallest value exists
     * @param min the smallest value
     * @param minRow the row of the smallest value in the whole table
     * @param hasMax true when a largest value exists
     * @param max the largest value
     * @param maxRow the row of the largest value in the whole table
     * @param state words of the C library that the merge needs; do not use */
    public record Summary(long count, long failed, double mean, double stdDev, boolean hasMin, double min, long minRow,
                          boolean hasMax, double max, long maxRow, long[] state) {}

    /** The rows below a limit and at or above it.
     * @param limit the limit
     * @param below results below the limit
     * @param atOrAbove results at or above the limit */
    public record LimitCount(double limit, long below, long atOrAbove) {}

    /** What statistics to calculate. All fields null or 0 asks for none.
     * @param summary true for count, failed rows, mean, standard deviation, smallest and largest value
     * @param limits limits for the rows below and at or above, or null
     * @param histogramLow low edge of the histogram
     * @param histogramHigh high edge of the histogram
     * @param histogramBins number of bins; 0 for no histogram
     * @param groups number of groups; 0 for none
     * @param groupIds one group number for each row, or null
     * @param firstRow the number of the first row of the call in the whole table */
    public record StatsOptions(boolean summary, double[] limits, double histogramLow, double histogramHigh,
                               long histogramBins, long groups, int[] groupIds, long firstRow) {
        /** Options that ask for no statistics.
         * @return options with no part */
        public static StatsOptions none() { return new StatsOptions(false, null, 0, 0, 0, 0, null, 0); }
    }

    /** The statistics of a call; they describe the results of the formula, not the uncertainty of the
     * inputs. A percentile from the histogram is a range between two bin edges.
     * @param summary the summary
     * @param limits one entry for each limit
     * @param histogramLow low edge of the histogram
     * @param histogramHigh high edge of the histogram
     * @param histogramCounts the counts of the bins
     * @param histogramBelow results below the low edge
     * @param histogramAbove results above the high edge
     * @param groups one summary for each group
     * @param parts bits of the parts: 1 summary, 2 limits, 4 histogram, 8 groups
     * @param firstRow number of the first row */
    public record Stats(Summary summary, LimitCount[] limits, double histogramLow, double histogramHigh, long[] histogramCounts,
                        long histogramBelow, long histogramAbove, Summary[] groups, int parts, long firstRow) {}

    /** Like {@link #call} and also calculates statistics of the results in the C library, in the same pass.
     * With options that ask for nothing, the result is the result of {@link #call}.
     * @param name the name of the plain function
     * @param inputs one array for each input of the function
     * @param out receives one result for each row
     * @param status receives one code for each row
     * @param options the statistics to calculate
     * @return the statistics (empty for options with no part)
     * @throws IllegalArgumentException for an unknown name or a bad length
     * @throws SolarException when the C library refuses the arguments */
    public static Stats callStats(String name, double[][] inputs, double[] out, int[] status, StatsOptions options) {
        return Native.bulkStats(name, inputs, out, status, options);
    }

    /** Adds src to dst in the C library: the result is the statistics of the joined rows.
     * Both need the same parts, limits, bins and group count.
     * @param dst the first statistics
     * @param src the second statistics
     * @return a new value with the joined statistics
     * @throws SolarException when the shapes differ */
    public static Stats merge(Stats dst, Stats src) { return Native.bulkMerge(dst, src); }
}
