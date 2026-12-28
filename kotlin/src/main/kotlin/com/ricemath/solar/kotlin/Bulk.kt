// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Change the Java package or the generator, then run the generator again.

package com.ricemath.solar.kotlin

import com.ricemath.solar.Bulk as JavaBulk

/**
 * Runs the plain function name on every row with one call of rm_solar_bulk_call. An input
 * array of length 1 is used for every row; any other input array has out.length values. A bad
 * row has NaN in out and a code that is not 0 in status; it does not stop the call.
 *
 * C function: `rm_solar_bulk_call`, `rm_solar_bulk_function_id`.
 * @param name the name of the plain function, for example "ross_temperature"
 * @param inputs one array for each input of the function
 * @param out receives one result for each row
 * @param status receives one code for each row, as long as out
 * @throws IllegalArgumentException for an unknown name or a bad length; nothing is written
 * @throws SolarException when the C library refuses the arguments
 */
fun bulkCall(name: String, inputs: Array<DoubleArray>, out: DoubleArray, status: IntArray) =
    JavaBulk.call(name, inputs, out, status)

/**
 * Like `call` and also calculates statistics of the results in the C library, in the same pass.
 * With options that ask for nothing, the result is the result of `call`.
 *
 * C function: `rm_solar_bulk_call_stats`.
 * @param name the name of the plain function
 * @param inputs one array for each input of the function
 * @param out receives one result for each row
 * @param status receives one code for each row
 * @param options the statistics to calculate
 * @return the statistics (empty for options with no part)
 * @throws IllegalArgumentException for an unknown name or a bad length
 * @throws SolarException when the C library refuses the arguments
 */
fun bulkCallStats(name: String, inputs: Array<DoubleArray>, out: DoubleArray, status: IntArray, options: StatsOptions = statsOptions()): Stats =
    JavaBulk.callStats(name, inputs, out, status, options)

/**
 * Adds src to dst in the C library: the result is the statistics of the joined rows.
 * Both need the same parts, limits, bins and group count.
 *
 * C function: `rm_solar_bulk_stats_merge`.
 * @param dst the first statistics
 * @param src the second statistics
 * @return a new value with the joined statistics
 * @throws SolarException when the shapes differ
 */
fun bulkMerge(dst: Stats, src: Stats): Stats =
    JavaBulk.merge(dst, src)

/**
 * Makes the statistics options with named arguments; with no argument it asks for none.
 *
 * @param summary true for count, failed rows, mean, standard deviation, smallest and largest value
 * @param limits limits for the rows below and at or above, or null
 * @param histogramLow low edge of the histogram
 * @param histogramHigh high edge of the histogram
 * @param histogramBins number of bins; 0 for no histogram
 * @param groups number of groups; 0 for none
 * @param groupIds one group number for each row, or null
 * @param firstRow the number of the first row of the call in the whole table
 */
fun statsOptions(
    summary: Boolean = false,
    limits: DoubleArray? = null,
    histogramLow: Double = 0.0,
    histogramHigh: Double = 0.0,
    histogramBins: Long = 0,
    groups: Long = 0,
    groupIds: IntArray? = null,
    firstRow: Long = 0,
): StatsOptions =
    StatsOptions(summary, limits, histogramLow, histogramHigh, histogramBins, groups, groupIds,
        firstRow)

/** Returns the number of calls of the bulk C function since the program started (for tests). */
fun bulkCallsMade(): Long = JavaBulk.callsMade()
