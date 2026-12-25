package com.ricemath.solar;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Replays tests/data/single_diode.tsv and single_diode_f32.tsv with the tolerance of the Rust test. */
public final class SingleDiodeTest {
    private SingleDiodeTest() {}

    private static double number(String text) {
        return switch (text) {
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            case "nan" -> Double.NaN;
            default -> Double.parseDouble(text);
        };
    }

    private static Method find(String name, boolean single) {
        for (Method m : Solar.class.getMethods()) {
            boolean f = m.getParameterTypes().length > 0 && m.getParameterTypes()[0] == float.class;
            boolean d = m.getParameterTypes().length > 0 && m.getParameterTypes()[0] == double.class;
            if (m.getName().equals(BindingTest.camel(name)) && (single ? f : d)) return m;
        }
        throw new AssertionError("no method " + name);
    }

    /** Given the reference rows, when each is called, then the value agrees and an invalid input throws.
     * @param args unused
     * @throws Exception when a file cannot be read */
    public static void main(String[] args) throws Exception {
        for (boolean single : new boolean[] {false, true}) {
            int rows = 0;
            int errors = 0;
            for (String line : Files.readAllLines(Path.of("tests/data/" + (single ? "single_diode_f32.tsv" : "single_diode.tsv")))) {
                if (line.startsWith("#") || line.startsWith("function")) continue;
                String[] c = line.split("\t", -1);
                int count = c[0].equals("desoto_parameters") ? 10 : c[0].endsWith("_at_voltage") || c[0].equals("voltage_at_current") ? 6 : 5;
                Object[] in = new Object[count];
                for (int i = 0; i < count; i++) in[i] = single ? (Object) (float) number(c[1 + i]) : (Object) number(c[1 + i]);
                Method m = find(c[0], single);
                if (!c[11].equals("-")) {
                    try {
                        m.invoke(null, in);
                        throw new AssertionError("no error: " + line);
                    } catch (InvocationTargetException error) {
                        BindingTest.check(error.getCause() instanceof SolarException e && e.kind() == SolarException.Kind.INVALID_INPUT,
                            "kind: " + line);
                        errors++;
                    }
                    continue;
                }
                Object r = m.invoke(null, in);
                double got;
                if (r instanceof Number n) {
                    got = n.doubleValue();
                } else {
                    String field = c[15];
                    String accessor = BindingTest.camel(field);
                    got = ((Number) r.getClass().getMethod(accessor).invoke(r)).doubleValue();
                }
                double want = number(c[12]);
                double tol = number(c[13]);
                BindingTest.check(got == want || Math.abs(got - want) <= tol, line + " got " + got + Arrays.toString(in));
                rows++;
            }
            BindingTest.check(rows > 100 && errors > 0, "single-diode rows");
        }
        System.out.println("SingleDiodeTest passed");
    }
}
