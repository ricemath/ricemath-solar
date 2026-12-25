package com.ricemath.solar;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Acceptance tests of the Measured overloads of Solar and of their seam handling. */
public final class OverloadTest {
    private OverloadTest() {}

    /** Plain calls with double and float arguments and no cast: a compile error here means an overload became ambiguous. */
    static void plainCalls() {
        double d = Solar.faimanTemperature(800.0, 25.0, 2.0, 25.0, 6.84);
        float f = Solar.faimanTemperature(800.0f, 25.0f, 2.0f, 25.0f, 6.84f);
        double e = Solar.erbsDiffuseFraction(0.5);
        float g = Solar.erbsDiffuseFraction(0.5f);
        double h = Solar.deltaT(2020.0);
        float k = Solar.deltaT(2020.0f);
        BindingTest.check(Double.doubleToLongBits(d) == Double.doubleToLongBits(
            Uncertain.faimanTemperaturePropagate(new double[] {800.0, 25.0, 2.0, 25.0, 6.84}, new double[5], null).value()),
            "double bits");
        BindingTest.check(Float.isFinite(f) && Double.isFinite(e) && Float.isFinite(g) && Double.isFinite(h) && Float.isFinite(k),
            "float and double calls run");
        BindingTest.check(Math.abs(f - d) < 1e-3, "float result near double result");
    }

    static String camel(String snake) {
        StringBuilder out = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') { up = true; continue; }
            out.append(up ? Character.toUpperCase(c) : c);
            up = false;
        }
        return out.toString();
    }

    static boolean hasPropagate(String name) {
        for (Method m : Uncertain.class.getMethods()) if (m.getName().equals(name + "Propagate")) return true;
        return false;
    }

    /** Every in-scope function of docs/uncertainty-scope.md that has a Propagate method has an all-Measured overload. */
    static void coverage() throws Exception {
        Pattern row = Pattern.compile("^\\| `[a-z_0-9]+::([a-z_0-9]+)` \\| in scope \\|");
        TreeSet<String> names = new TreeSet<>();
        for (String line : Files.readAllLines(Path.of("docs/uncertainty-scope.md"))) {
            Matcher m = row.matcher(line);
            if (m.find()) names.add(camel(m.group(1)));
        }
        BindingTest.check(names.size() > 40, "scope list read: " + names.size());
        List<String> without = new ArrayList<>();
        int found = 0;
        for (String name : names) {
            if (!hasPropagate(name)) { without.add(name); continue; }
            Method plain = null;
            Method measured = null;
            for (Method m : Solar.class.getMethods()) {
                if (!m.getName().equals(name)) continue;
                if (m.getParameterCount() > 0 && m.getParameterTypes()[0] == double.class) plain = m;
                if (m.getParameterCount() > 0 && m.getParameterTypes()[0] == Measured.class) measured = m;
            }
            BindingTest.check(plain != null && measured != null, name + " has a Measured overload");
            BindingTest.check(plain.getParameterCount() == measured.getParameterCount(), name + " same arity");
            BindingTest.check(measured.getReturnType() == UncertainResult.class, name + " returns UncertainResult");
            for (Class<?> t : measured.getParameterTypes()) BindingTest.check(t == Measured.class, name + " all Measured");
            found++;
        }
        BindingTest.check(found == 42, "42 overloads checked, found " + found);
        // In scope, but the first task has no Propagate method for these outputs (records of numbers).
        BindingTest.check(without.size() == new TreeSet<>(without).size(), "listed once: " + without);
    }

    static void valueBits() {
        double[] v = {800.0, 25.0, 2.0, 25.0, 6.84};
        UncertainResult r = Solar.faimanTemperature(Measured.exact(v[0]), Measured.exact(v[1]), Measured.exact(v[2]),
            Measured.exact(v[3]), Measured.exact(v[4]));
        BindingTest.check(Double.doubleToLongBits(r.value()) == Double.doubleToLongBits(
            Solar.faimanTemperature(v[0], v[1], v[2], v[3], v[4])), "value bits");
        BindingTest.check(r.stdDev() == 0.0, "stdDev 0");
        UncertainResult s = Solar.deltaT(Measured.exact(2020.0));
        BindingTest.check(Double.doubleToLongBits(s.value()) == Double.doubleToLongBits(Solar.deltaT(2020.0)), "deltaT bits");
    }

    static void corner() {
        // orgill_hollands_diffuse_fraction at kt = 0.75: the step is 0 and the slopes are -1.84 and 0.
        UncertainResult r = Solar.orgillHollandsDiffuseFraction(new Measured(0.75, 0.05));
        BindingTest.check(Double.doubleToLongBits(r.value()) == Double.doubleToLongBits(Solar.orgillHollandsDiffuseFraction(0.75)),
            "corner value bits");
        boolean seam = false;
        for (String w : r.warnings()) if (w.startsWith("near_limit") && w.contains("seam")) seam = true;
        BindingTest.check(seam, "near_limit warning for the seam");
        double u = 1.84 * 0.05;
        double s = r.stdDev() - u;
        BindingTest.check(s >= 0.0 && s <= 0.01 * u, "stdDev = u + s with s <= 0.01 u: " + r.stdDev());
        BindingTest.check(Math.abs(r.gradient()[0] / -1.84 - r.stdDev() / u) < 1e-6, "gradient scaled by (u+s)/u, left side only: "
            + r.gradient()[0]);
        // Far from the seam nothing changes.
        UncertainResult far = Solar.orgillHollandsDiffuseFraction(new Measured(0.55, 0.01));
        BindingTest.check(far.warnings().isEmpty() && Math.abs(far.stdDev() - 1.84 * 0.01) < 1e-6, "no seam far away");
    }

    static void jump() {
        try {
            Solar.erbsDiffuseFraction(new Measured(0.22, 0.05));
            throw new AssertionError("jump accepted");
        } catch (SolarException error) {
            BindingTest.check(error.getMessage() != null && !error.getMessage().isEmpty(), "reason given");
        }
        try {
            Solar.deltaT(new Measured(1900.0, 1.0));
            throw new AssertionError("deltaT jump accepted");
        } catch (SolarException error) {
            BindingTest.check(error.getMessage().contains("1900"), "reason names the seam: " + error.getMessage());
        }
    }

    static void twoSeams() {
        // Seams at 0.35 and 0.75 are both within 2 standard deviations: all combinations of sides are compared.
        // The value differs by 0.7 between the outer sides, so the output cannot be given.
        try {
            Solar.orgillHollandsDiffuseFraction(new Measured(0.55, 0.3));
            throw new AssertionError("two seams accepted");
        } catch (SolarException error) {
            BindingTest.check(error.getMessage().contains("clearnessIndex"), "names the input: " + error.getMessage());
        }
        // One of them near: the larger deviation of the sides is the one used (left slope -0.249, right -1.84).
        UncertainResult r = Solar.orgillHollandsDiffuseFraction(new Measured(0.35, 0.05));
        BindingTest.check(r.stdDev() >= 1.84 * 0.05 && r.stdDev() <= 1.84 * 0.05 * 1.01 + 1e-9, "largest side: " + r.stdDev());
    }

    static void cError() {
        String plainMessage = null;
        try { Solar.faimanTemperature(-1.0, 20.0, 2.0, 25.0, 6.84); } catch (SolarException error) { plainMessage = error.getMessage(); }
        BindingTest.check(plainMessage != null, "plain call throws");
        try {
            Solar.faimanTemperature(new Measured(-1.0, 1.0), Measured.exact(20.0), Measured.exact(2.0), Measured.exact(25.0),
                Measured.exact(6.84));
            throw new AssertionError("no error");
        } catch (SolarException error) {
            BindingTest.check(error.getMessage().equals(plainMessage), "same message: " + error.getMessage());
        }
    }

    /** Runs every scenario.
     * @param args unused
     * @throws Exception when a file cannot be read */
    public static void main(String[] args) throws Exception {
        plainCalls();
        coverage();
        valueBits();
        corner();
        jump();
        twoSeams();
        cError();
        System.out.println("OverloadTest ok");
    }
}
