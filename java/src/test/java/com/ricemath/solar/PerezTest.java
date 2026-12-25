package com.ricemath.solar;

import java.nio.file.Files;
import java.nio.file.Path;

/** Replays tests/data/perez_sky_diffuse.tsv and the f32 table in place, with the tolerance of tests/perez_sky_diffuse.rs. */
public final class PerezTest {
    private PerezTest() {}

    private static double number(String text) {
        return switch (text.toLowerCase(java.util.Locale.ROOT)) {
            case "nan" -> Double.NaN;
            case "inf", "+inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(text);
        };
    }

    private static double call(boolean single, String part, double[] a) {
        if (single) {
            float[] f = new float[8];
            for (int i = 0; i < 8; i++) f[i] = (float) a[i];
            if (part.equals("-")) return Solar.perezSkyDiffuse(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7]);
            var q = Solar.perezComponents(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7]);
            return new double[] {q.isotropic(), q.circumsolar(), q.horizon()}[Integer.parseInt(part)];
        }
        if (part.equals("-")) return Solar.perezSkyDiffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
        var p = Solar.perezComponents(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
        return new double[] {p.isotropic(), p.circumsolar(), p.horizon()}[Integer.parseInt(part)];
    }

    /** Replays the reference rows and checks that an invalid input throws.
     * @param args unused
     * @throws Exception when a table cannot be read */
    public static void main(String[] args) throws Exception {
        int valid = 0;
        int invalid = 0;
        for (boolean single : new boolean[] {false, true}) {
            double eps = Math.pow(2, single ? -23 : -52);
            for (String line : Files.readAllLines(Path.of("tests/data/perez_sky_diffuse" + (single ? "_f32" : "") + ".tsv"))) {
                if (line.startsWith("#") || line.startsWith("function")) continue;
                String[] c = line.split("\t", -1);
                double[] a = new double[8];
                for (int i = 0; i < 8; i++) a[i] = number(c[1 + i]);
                if (c[10].equals("-")) {
                    double y = call(single, c[9], a);
                    double o = Double.parseDouble(c[11]);
                    double bound = Double.parseDouble(c[13]) * eps * Double.parseDouble(c[12]);
                    BindingTest.check(Math.abs(y - o) <= bound, "perez " + line + " got " + y);
                    valid++;
                } else {
                    try {
                        call(single, c[9], a);
                        throw new AssertionError("no error for " + line);
                    } catch (SolarException error) {
                        SolarException.Kind want = c[10].equals("NoValue") ? SolarException.Kind.NO_VALUE : SolarException.Kind.INVALID_INPUT;
                        BindingTest.check(error.kind() == want, "perez error kind " + line);
                    }
                    invalid++;
                }
            }
        }
        BindingTest.check(valid > 200 && invalid > 0, "perez rows " + valid + " " + invalid);
        System.out.println("perez: " + valid + " rows, " + invalid + " errors");
    }
}
