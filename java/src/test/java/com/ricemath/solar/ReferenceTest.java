package com.ricemath.solar;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays tests/data/uncertain_reference.tsv against the Measured overloads of Solar. */
public final class ReferenceTest {
    private ReferenceTest() {}

    private static boolean close(double got, double want, double floor) {
        return got == want || Math.abs(got - want) <= 1e-9 * Math.abs(want) || Math.abs(got - want) <= floor;
    }

    private static Method overload(String name, int arity) {
        String method = OverloadTest.camel(name);
        for (Method m : Solar.class.getMethods()) {
            if (m.getName().equals(method) && m.getParameterCount() == arity && m.getParameterTypes()[0] == Measured.class) return m;
        }
        return null;
    }

    /** Replays every row that has a Measured overload with the same number of inputs.
     * @param args unused
     * @throws Exception when the table cannot be read */
    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"));
        int replayed = 0;
        int skipped = 0;
        for (String line : lines.subList(1, lines.size())) {
            String[] f = line.split("\t", -1);
            int arity = 0;
            while (arity < 7 && !f[2 + arity].equals("-")) arity++;
            Method m = overload(f[0], arity);
            if (m == null) { skipped++; continue; }
            Object[] in = new Object[arity];
            double[] g = new double[arity];
            double big = 0.0;
            for (int i = 0; i < arity; i++) {
                in[i] = new Measured(Double.parseDouble(f[2 + i]), Double.parseDouble(f[9 + i]));
                g[i] = Double.parseDouble(f[16 + i]);
                big = Math.max(big, Math.abs(g[i]));
            }
            UncertainResult r;
            try {
                r = (UncertainResult) m.invoke(null, in);
            } catch (InvocationTargetException error) {
                throw new AssertionError(f[0] + " point " + f[1] + ": " + error.getCause().getMessage(), error.getCause());
            }
            String where = f[0] + " point " + f[1];
            double sd = Double.parseDouble(f[23]);
            boolean seam = false;
            for (String w : r.warnings()) if (w.startsWith("near_limit") && w.contains("seam")) seam = true;
            if (!seam) {
                BindingTest.check(close(r.stdDev(), sd, 0.0), where + " stdDev " + r.stdDev() + " vs " + sd);
                for (int i = 0; i < arity; i++) {
                    BindingTest.check(close(r.gradient()[i], g[i], 1e-12 * big), where + " gradient " + i + ": " + r.gradient()[i] + " vs " + g[i]);
                }
            }
            BindingTest.check(r.gradient().length == arity, where + " gradient length");
            replayed++;
        }
        BindingTest.check(replayed >= 80, "rows replayed: " + replayed);
        System.out.println("ReferenceTest ok: " + replayed + " rows replayed, " + skipped + " without a same-arity overload");
    }
}
