package com.ricemath.solar;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/** Runs a Propagate method for Measured arguments and handles the seams of the formula.
 * A seam is a place where the formula changes. At run time the step s of the value across the seam and the
 * standard deviation of each side are calculated; u is the largest of them. */
final class Seams {
    private Seams() {}

    /** A Propagate method of {@link Uncertain}. */
    @FunctionalInterface
    interface Propagate {
        UncertainResult apply(double[] values, double[] stdDevs, double[] corr);
    }

    /** One input that decides a branch and the places where the formula changes.
     * @param input name of the input
     * @param index position of the input in the plain order
     * @param at values of the input where the formula changes, ascending */
    record Seam(String input, int index, double... at) {}

    private static final double LIMIT = 2.0;
    private static final double CORNER = 0.01;
    private static final double[] DELTA_T_YEARS = {-500, 500, 1600, 1700, 1800, 1860, 1900, 1920, 1941, 1961, 1986, 2005, 2050, 2150};

    // Seams that docs/uncertainty-scope.md reads from an input. Seams that depend on a derived quantity
    // (a clamp of an intermediate value) are not listed here: the C function reports the limits of its inputs.
    private static final Map<String, Seam[]> TABLE = Map.ofEntries(
        Map.entry("haurwitzGhi", new Seam[] {new Seam("zenith", 0, 90.0)}),
        Map.entry("erbsDiffuseFraction", new Seam[] {new Seam("clearnessIndex", 0, 0.22, 0.8)}),
        Map.entry("orgillHollandsDiffuseFraction", new Seam[] {new Seam("clearnessIndex", 0, 0.35, 0.75)}),
        Map.entry("closureDni", new Seam[] {new Seam("zenith", 2, 90.0)}),
        Map.entry("closureGhi", new Seam[] {new Seam("zenith", 2, 90.0)}),
        Map.entry("closureDhi", new Seam[] {new Seam("zenith", 2, 90.0)}),
        Map.entry("deltaT", new Seam[] {new Seam("year", 0, DELTA_T_YEARS)}),
        Map.entry("ashraeIam", new Seam[] {new Seam("aoi", 0, 90.0)}),
        Map.entry("martinRuizIam", new Seam[] {new Seam("aoi", 0, 90.0)}),
        Map.entry("physicalIam", new Seam[] {new Seam("aoi", 0, 90.0)}),
        Map.entry("schlickIam", new Seam[] {new Seam("aoi", 0, 90.0)}));

    /** Seams of a function.
     * @param name Java method name
     * @return the seams, empty when none is read */
    static Seam[] of(String name) { return TABLE.getOrDefault(name, new Seam[0]); }

    /** Calls a Propagate method for independent measured arguments.
     * @param name Java method name, used for the seam table
     * @param method the Propagate method
     * @param args the arguments in plain order
     * @return the result */
    static UncertainResult run(String name, Propagate method, Measured... args) {
        int n = args.length;
        double[] v = new double[n];
        double[] u = new double[n];
        for (int i = 0; i < n; i++) {
            v[i] = args[i].value();
            u[i] = args[i].stdDev();
        }
        UncertainResult nominal = method.apply(v, u, null);
        // Regions of each input that has a seam within 2 standard deviations: one probe point per region.
        List<Integer> inputs = new ArrayList<>();
        List<double[]> probes = new ArrayList<>();
        List<String> names = new ArrayList<>();
        for (Seam seam : of(name)) {
            List<Double> near = new ArrayList<>();
            for (double t : seam.at())
                if (Math.abs(v[seam.index()] - t) <= LIMIT * u[seam.index()]) near.add(t);
            if (near.isEmpty()) continue;
            double[] points = new double[near.size() + 1];
            for (int k = 0; k <= near.size(); k++) {
                double t = near.get(k == 0 ? 0 : k - 1);
                double eps = Math.max(1.0, Math.abs(t)) * 1e-9;
                points[k] = k == 0 ? t - eps : t + eps;
            }
            inputs.add(seam.index());
            probes.add(points);
            names.add(seam.input());
        }
        if (inputs.isEmpty()) return nominal;
        // Every combination of sides; never a mix of the slopes of different sides.
        int combos = 1;
        for (double[] p : probes) combos *= p.length;
        double uMax = -1.0;
        double[] uGrad = null;
        double lo = Double.POSITIVE_INFINITY;
        double hi = Double.NEGATIVE_INFINITY;
        for (int c = 0; c < combos; c++) {
            double[] w = v.clone();
            int rest = c;
            for (int k = 0; k < inputs.size(); k++) {
                w[inputs.get(k)] = probes.get(k)[rest % probes.get(k).length];
                rest /= probes.get(k).length;
            }
            UncertainResult side = method.apply(w, u, null);
            double sideValue = side.value();
            lo = Math.min(lo, sideValue);
            hi = Math.max(hi, sideValue);
            if (side.stdDev() > uMax) {
                uMax = side.stdDev();
                uGrad = side.gradient();
            }
        }
        double s = hi - lo;
        if (!(s <= CORNER * uMax)) {
            String reason = "the formula changes within 2 standard deviations of " + String.join(", ", names)
                + " and the output steps by " + s + " (more than 1 % of " + uMax + "); no standard deviation is given";
            // Every function here has one output, so no output is left: this is an error.
            throw new SolarException(reason);
        }
        double scale = uMax > 0.0 ? (uMax + s) / uMax : 1.0;
        double[] grad = uGrad.clone();
        for (int i = 0; i < grad.length; i++) grad[i] *= scale;
        List<String> warnings = new ArrayList<>(nominal.warnings());
        warnings.add("near_limit: input " + String.join(", ", names) + " is within 2 standard deviations of a seam");
        return new UncertainResult(nominal.value(), uMax + s, grad, warnings, null);
    }
}
