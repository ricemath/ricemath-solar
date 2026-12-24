package com.ricemath.solar;

/** A value with a standard deviation.
 * @param value nominal value
 * @param stdDev standard deviation: finite and not negative; 0 is an exact value */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (!Double.isFinite(stdDev) || stdDev < 0)
            throw new IllegalArgumentException("stdDev must be finite and not negative, found " + stdDev);
    }
    /** An exact value.
     * @param x the value
     * @return x with stdDev 0 */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
