package com.ricemath.solar;

import java.util.List;

/** One output of a Propagate call.
 * Reading value or stdDev of an output that is not available throws {@link SolarException}.
 * @param value nominal output
 * @param stdDev output standard deviation
 * @param gradient derivative of the output with respect to each input, also for an exact input
 * @param warnings near_limit warnings; each names an input
 * @param unavailableReason the reason when the output is not available, otherwise null */
public record UncertainResult(double value, double stdDev, double[] gradient, List<String> warnings,
        String unavailableReason) {
    /** Copies the arrays and lists. */
    public UncertainResult {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }
    /** Tests this output.
     * @return true when value and stdDev can be read */
    public boolean isAvailable() { return unavailableReason == null; }
    private void need() { if (unavailableReason != null) throw new SolarException(unavailableReason); }
    /** Nominal output.
     * @return value */
    @Override public double value() { need(); return value; }
    /** Output standard deviation.
     * @return stdDev */
    @Override public double stdDev() { need(); return stdDev; }
    /** Gradient copy.
     * @return derivatives */
    @Override public double[] gradient() { return gradient.clone(); }
    /** The near_limit warnings.
     * @return warnings */
    @Override public List<String> warnings() { return warnings; }
    @Override public String toString() {
        return isAvailable() ? "UncertainResult[value=" + value + ", stdDev=" + stdDev + ", warnings=" + warnings + "]"
            : "UncertainResult[unavailable: " + unavailableReason + ", warnings=" + warnings + "]";
    }
}
