package com.ricemath.solar;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** Replays the reference rows of tests/fixtures/values.tsv through the bulk call and the plain call. */
public final class BulkTest {
    private BulkTest() {}

    static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    static double number(String text) {
        return switch (text.toLowerCase(java.util.Locale.ROOT)) {
            case "nan" -> Double.NaN;
            case "inf", "+inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(text);
        };
    }

    static Method plain(String name, int arity) {
        String method = BindingTest.camel(name);
        for (Method m : Solar.class.getMethods()) {
            if (!m.getName().equals(method) || m.getParameterCount() != arity || m.getReturnType() != double.class) continue;
            boolean doubles = true;
            for (Class<?> p : m.getParameterTypes()) doubles &= p == double.class;
            if (doubles) return m;
        }
        return null;
    }

    /** Given the reference rows, when the bulk call runs, then good rows equal the plain call and bad rows have NaN and a code.
     * @throws Exception when the fixture cannot be read */
    static void fixtureRows() throws Exception {
        Map<String, List<double[]>> rows = new LinkedHashMap<>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures/values.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function\t")) continue;
            String[] f = line.split("\t", -1);
            if (!f[1].equals("-")) continue;
            int arity = 0;
            while (arity < 10 && !f[2 + arity].equals("-")) arity++;
            double[] a = new double[arity];
            for (int i = 0; i < arity; i++) a[i] = number(f[2 + i]);
            rows.computeIfAbsent(f[0] + "/" + arity, k -> new ArrayList<>()).add(a);
        }
        int replayed = 0;
        int bad = 0;
        for (var entry : rows.entrySet()) {
            String[] key = entry.getKey().split("/");
            int arity = Integer.parseInt(key[1]);
            Method m = plain(key[0], arity);
            if (m == null) continue;
            List<double[]> list = entry.getValue();
            double[][] cols = new double[arity][list.size()];
            for (int r = 0; r < list.size(); r++) for (int i = 0; i < arity; i++) cols[i][r] = list.get(r)[i];
            double[] out = new double[list.size()];
            int[] status = new int[list.size()];
            long before = Bulk.callsMade();
            try { Bulk.call(key[0], cols, out, status); } catch (IllegalArgumentException e) { continue; } // not in the bulk table
            check(Bulk.callsMade() - before == 1, key[0] + ": not one C call");
            for (int r = 0; r < list.size(); r++) {
                Object[] args = new Object[arity];
                for (int i = 0; i < arity; i++) args[i] = list.get(r)[i];
                try {
                    double want = (Double) m.invoke(null, args);
                    check(status[r] == 0, key[0] + " row " + r + ": status " + status[r]);
                    check(Double.doubleToLongBits(out[r]) == Double.doubleToLongBits(want), key[0] + " row " + r + ": " + out[r] + " is not " + want);
                } catch (InvocationTargetException e) {
                    check(e.getCause() instanceof SolarException, key[0] + ": " + e.getCause());
                    check(status[r] == 1 || status[r] == 2, key[0] + " row " + r + ": status " + status[r]);
                    check(Double.isNaN(out[r]), key[0] + " row " + r + ": bad row is not NaN");
                    bad++;
                }
            }
            replayed++;
        }
        check(replayed >= 15, "only " + replayed + " functions replayed");
        check(bad > 0, "the reference rows have no bad row");
        System.out.println("bulk replay: " + replayed + " functions, " + bad + " bad rows");
    }

    /** Given one bad row, when the call runs, then the good rows are kept; a column of 1000 rows is one C call; a constant input is used for every row.
     * @throws Exception on a failed check */
    static void shape() throws Exception {
        double[] out = new double[3];
        int[] status = {9, 9, 9};
        Bulk.call("ross_temperature", new double[][] {{800, -1, 400}, {20}, {45}}, out, status);
        check(status[0] == 0 && status[1] == 1 && status[2] == 0, "status " + java.util.Arrays.toString(status));
        check(Double.isNaN(out[1]) && out[2] == Solar.rossTemperature(400, 20, 45), "values " + java.util.Arrays.toString(out));
        double[] ghi = new double[1000];
        for (int r = 0; r < ghi.length; r++) ghi[r] = 100 + r % 900;
        double[] big = new double[1000];
        long before = Bulk.callsMade();
        Bulk.call("ross_temperature", new double[][] {ghi, {20}, {45}}, big, new int[1000]);
        check(Bulk.callsMade() - before == 1, "1000 rows are not one C call");
        double[] wide = new double[1000];
        double[] twenty = new double[1000];
        double[] noct = new double[1000];
        java.util.Arrays.fill(twenty, 20);
        java.util.Arrays.fill(noct, 45);
        Bulk.call("ross_temperature", new double[][] {ghi, twenty, noct}, wide, new int[1000]);
        check(java.util.Arrays.equals(big, wide), "a constant input differs from a full column");
        boolean threw = false;
        try { Bulk.call("nope", new double[][] {}, out, status); } catch (IllegalArgumentException e) { threw = true; }
        check(threw, "an unknown name did not throw");
    }

    static double[] statsGhi() {
        double[] ghi = new double[200];
        for (int r = 0; r < ghi.length; r++) ghi[r] = 100 + r % 900;
        ghi[7] = -1; // a failed row
        return ghi;
    }

    static Bulk.StatsOptions statsOptions(long first) {
        return new Bulk.StatsOptions(true, new double[] {40}, 20, 60, 4, 0, null, first);
    }

    /** Given an options value, when the statistics function runs, then the named fields agree with the result column; no part gives the plain result.
     * @throws Exception on a failed check */
    static void statistics() throws Exception {
        double[] ghi = statsGhi();
        double[] out = new double[ghi.length];
        int[] status = new int[ghi.length];
        Bulk.Stats st = Bulk.callStats("ross_temperature", new double[][] {ghi, {20}, {45}}, out, status, statsOptions(0));
        long good = 0;
        long below = 0;
        double sum = 0;
        double lo = Double.POSITIVE_INFINITY;
        double hi = Double.NEGATIVE_INFINITY;
        for (int r = 0; r < out.length; r++) {
            if (status[r] != 0) continue;
            good++;
            sum += out[r];
            lo = Math.min(lo, out[r]);
            hi = Math.max(hi, out[r]);
            if (out[r] < 40) below++;
        }
        check(st.summary().count() == good && st.summary().failed() == 1, "count " + st.summary());
        check(st.summary().min() == lo && st.summary().max() == hi && st.summary().hasMin(), "min or max");
        check(Math.abs(st.summary().mean() - sum / good) < 1e-9, "mean");
        check(st.limits().length == 1 && st.limits()[0].below() == below && st.limits()[0].below() + st.limits()[0].atOrAbove() == good, "limits");
        long n = st.histogramBelow() + st.histogramAbove();
        for (long c : st.histogramCounts()) n += c;
        check(st.histogramCounts().length == 4 && n == good, "histogram");
        double[] plain = new double[ghi.length];
        int[] plainStatus = new int[ghi.length];
        Bulk.call("ross_temperature", new double[][] {ghi, {20}, {45}}, plain, plainStatus);
        double[] none = new double[ghi.length];
        int[] noneStatus = new int[ghi.length];
        Bulk.callStats("ross_temperature", new double[][] {ghi, {20}, {45}}, none, noneStatus, Bulk.StatsOptions.none());
        check(java.util.Arrays.equals(plain, none) && java.util.Arrays.equals(plainStatus, noneStatus), "no statistics differs from the plain call");
    }

    /** Given two halves of a column, when the statistics are merged, then they equal the statistics of the whole column.
     * @throws Exception on a failed check */
    static void merge() throws Exception {
        double[] ghi = statsGhi();
        Bulk.Stats whole = Bulk.callStats("ross_temperature", new double[][] {ghi, {20}, {45}}, new double[200], new int[200], statsOptions(0));
        Bulk.Stats[] half = new Bulk.Stats[2];
        for (int h = 0; h < 2; h++) {
            double[] part = java.util.Arrays.copyOfRange(ghi, h * 100, h * 100 + 100);
            half[h] = Bulk.callStats("ross_temperature", new double[][] {part, {20}, {45}}, new double[100], new int[100], statsOptions(h * 100L));
        }
        Bulk.Stats m = Bulk.merge(half[0], half[1]);
        Bulk.Summary w = whole.summary();
        Bulk.Summary s = m.summary();
        check(w.count() == s.count() && w.failed() == s.failed() && w.min() == s.min() && w.max() == s.max() && w.minRow() == s.minRow(), "merged summary");
        check(Math.abs(w.mean() - s.mean()) < 1e-9 && Math.abs(w.stdDev() - s.stdDev()) < 1e-9, "merged mean or deviation");
        check(w.count() == s.count() && whole.limits()[0].equals(m.limits()[0]), "merged limits");
        check(java.util.Arrays.equals(whole.histogramCounts(), m.histogramCounts()) && whole.histogramBelow() == m.histogramBelow(), "merged histogram");
    }

    /** Runs the checks.
     * @param args unused
     * @throws Exception on a failed check */
    public static void main(String[] args) throws Exception {
        fixtureRows();
        shape();
        statistics();
        merge();
        System.out.println("Java bulk: ok");
    }
}
