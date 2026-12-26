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

    /** Runs the checks.
     * @param args unused
     * @throws Exception on a failed check */
    public static void main(String[] args) throws Exception {
        fixtureRows();
        shape();
        System.out.println("Java bulk: ok");
    }
}
