package com.ricemath.solar;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Acceptance tests of Measured, UncertainResult and the Propagate methods. */
public final class UncertainTest {
    private UncertainTest() {}
    private static final double[] V = {800.0, 25.0, 2.0, 25.0, 6.84};

    static void badStdDev() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("accepted " + bad);
            } catch (IllegalArgumentException error) {
                BindingTest.check(error.getMessage().contains("stdDev"), "message names stdDev");
            }
        }
    }

    static void exactInput() {
        Measured m = Measured.exact(3.5);
        BindingTest.check(m.value() == 3.5 && m.stdDev() == 0.0, "exact");
        UncertainResult r = Uncertain.faimanTemperaturePropagate(V, new double[5], null);
        BindingTest.check(r.stdDev() == 0.0, "all exact gives 0");
        BindingTest.check(r.value() == Solar.faimanTemperature(V[0], V[1], V[2], V[3], V[4]), "plain bits");
    }

    static double variance(double[] g, double[] u, double[] r) {
        double var = 0;
        for (int i = 0; i < g.length; i++)
            for (int j = 0; j < g.length; j++) var += g[i] * g[j] * u[i] * u[j] * (r == null ? (i == j ? 1 : 0) : r[i * g.length + j]);
        return var;
    }

    static void varianceFormula() {
        double[] u = {5.0, 1.0, 0.5, 0.0, 0.2};
        double[] r = new double[25];
        for (int k = 0; k < 5; k++) r[k * 6] = 1.0;
        r[1] = r[5] = 0.6;
        r[2] = r[10] = -0.3;
        UncertainResult linked = Uncertain.faimanTemperaturePropagate(V, u, r);
        double want = variance(linked.gradient(), u, r);
        BindingTest.check(Math.abs(linked.stdDev() * linked.stdDev() - want) <= 1e-12 * want, "linked variance");
        UncertainResult plain = Uncertain.faimanTemperaturePropagate(V, u, null);
        double id = variance(plain.gradient(), u, null);
        BindingTest.check(Math.abs(plain.stdDev() * plain.stdDev() - id) <= 1e-12 * id, "identity variance");
        BindingTest.check(linked.gradient()[3] != 0.0, "exact input keeps its slope");
    }

    static void nearLimit() {
        List<String> logged = new ArrayList<>();
        Logger logger = Logger.getLogger("com.ricemath.solar");
        Handler handler = new Handler() {
            @Override public void publish(LogRecord record) { if (record.getLevel() == Level.WARNING) logged.add(record.getMessage()); }
            @Override public void flush() {}
            @Override public void close() {}
        };
        logger.addHandler(handler);
        try {
            UncertainResult r = Uncertain.rossTemperaturePropagate(new double[] {5.0, 20.0, 45.0}, new double[] {5.0, 0.0, 0.0}, null);
            BindingTest.check(r.isAvailable() && !Double.isNaN(r.value()), "complete result");
            BindingTest.check(r.warnings().size() == 1 && r.warnings().get(0).contains("poaGlobal"), "names input");
            BindingTest.check(r.toString().contains("poaGlobal"), "toString shows warning");
            BindingTest.check(logged.size() == 1 && logged.get(0).contains("poaGlobal"), "one WARNING logged");
        } finally {
            logger.removeHandler(handler);
        }
    }

    static void nominalOutside() {
        String plainMessage = null;
        try { Solar.rossTemperature(-1.0, 20.0, 45.0); } catch (SolarException error) { plainMessage = error.getMessage(); }
        BindingTest.check(plainMessage != null, "plain call throws");
        try {
            Uncertain.rossTemperaturePropagate(new double[] {-1.0, 20.0, 45.0}, new double[] {1.0, 0.0, 0.0}, null);
            throw new AssertionError("no error");
        } catch (SolarException error) {
            BindingTest.check(error.getMessage().equals(plainMessage), "same message: " + error.getMessage());
        }
    }

    static void unavailable() {
        UncertainResult r = new UncertainResult(Double.NaN, Double.NaN, new double[0], List.of(), "no value here");
        BindingTest.check(!r.isAvailable(), "not available");
        try {
            r.value();
            throw new AssertionError("read allowed");
        } catch (SolarException error) {
            BindingTest.check(error.kind() == SolarException.Kind.UNAVAILABLE_OUTPUT && error.reason().equals("no value here"), "reason");
        }
    }

    /** Runs every scenario.
     * @param args unused */
    public static void main(String[] args) {
        badStdDev();
        exactInput();
        varianceFormula();
        nearLimit();
        nominalOutside();
        unavailable();
        System.out.println("UncertainTest ok");
    }
}
