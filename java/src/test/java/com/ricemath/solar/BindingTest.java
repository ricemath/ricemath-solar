package com.ricemath.solar;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Plain Java acceptance tests; no test framework is required. */
public final class BindingTest {
    private BindingTest() {}
    static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }
    static String camel(String name) {
        var result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { result.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return result.toString();
    }
    static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_solar.h"));
        var names = Pattern.compile("(rm_solar_\\w+)\\(").matcher(header);
        int count = 0;
        Set<String> seen = new HashSet<>();
        while (names.find()) {
            String symbol = names.group(1);
            if (!seen.add(symbol)) continue;
            // The forms of this language come with its own task.
            if (symbol.endsWith("_ratio") || symbol.endsWith("_i64") ||
                symbol.equals("rm_solar_julian_day_f32") ||
                symbol.equals("rm_solar_unix_to_julian_day_f32")) continue;
            String name = camel(symbol.substring(9).replaceFirst("_f32$", ""));
            boolean found = Arrays.stream(Solar.class.getMethods()).anyMatch(m ->
                m.getName().equals(name) && (!symbol.endsWith("_f32") ||
                    Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == float.class || t == float[].class)));
            check(found, "missing Java method for " + symbol);
            count++;
        }
        check(count > 100, "header coverage is empty");
        System.out.println("coverage: " + count + " C functions");
    }
    static void panelEnergyDay() {
        var site = new Solar.Site(48, 11, 500, 954.6, 12, 0.5667);
        var day = Solar.panelEnergyDay(2026, 6, 21, 1.0, site, new Solar.Panel(30, 180, 10, 0.2), new Solar.ClearSky(3, 0.2, 1361, 69.2), 1440);
        check(Math.abs(day.planeEnergy() - 8262.164) <= 6e-4 + 8262.164e-6, "plane energy " + day.planeEnergy());
        check(Math.abs(day.outputKwh() - 16.52433) <= 6e-4 + 16.52433e-6, "output " + day.outputKwh());
        check(day.peakHour() != null && Math.abs(day.peakHour() - 12.2917) < 1e-3, "peak hour");
        try {
            Solar.panelEnergyDay(2026, 6, 21, 1.0, site, new Solar.Panel(30, 180, 10, 0.2), new Solar.ClearSky(3, 0.2, 1361, 69.2), 10);
            check(false, "steps 10 must fail");
        } catch (SolarException e) {
            check(e.getMessage().contains("steps"), "error names steps: " + e.getMessage());
        }
    }
    static double[] numbers(String bits) {
        if (bits.equals("-")) return new double[0];
        return Arrays.stream(bits.split(",")).mapToDouble(s ->
            Double.longBitsToDouble(Long.parseUnsignedLong(s, 16))).toArray();
    }
    static Object record(Class<?> type, double[] args, int start) throws Exception {
        var fields = type.getRecordComponents();
        Class<?>[] types = new Class<?>[fields.length];
        Object[] values = new Object[fields.length];
        Arrays.fill(types, double.class);
        for (int i = 0; i < values.length; i++) values[i] = args[start + i];
        return type.getConstructor(types).newInstance(values);
    }
    static Object[] arguments(Method method, double[] flat) throws Exception {
        Class<?>[] types = method.getParameterTypes();
        Object[] args = new Object[types.length];
        int offset = 0;
        for (int i = 0; i < types.length; i++) {
            Class<?> type = types[i];
            if (type.isRecord()) {
                args[i] = record(type, flat, offset);
                offset += type.getRecordComponents().length;
            } else if (type.isArray()) {
                int length = method.getName().equals("sapmIam") ? flat.length - 1 : (flat.length - 1) / 2;
                if (type == double[].class) args[i] = Arrays.copyOfRange(flat, offset, offset + length);
                else {
                    float[] array = new float[length];
                    for (int j = 0; j < length; j++) array[j] = (float)flat[offset + j];
                    args[i] = array;
                }
                offset += length;
            } else {
                if (type == int.class) args[i] = (int)flat[offset];
                else if (type == float.class) args[i] = (float)flat[offset];
                else args[i] = flat[offset];
                offset++;
            }
        }
        check(offset == flat.length, "argument length " + method);
        return args;
    }
    static Method method(String name, boolean single) {
        return Arrays.stream(Solar.class.getMethods()).filter(m -> Arrays.stream(m.getParameterTypes()).noneMatch(t -> t == Measured.class || t == Measured[].class)).filter(m -> m.getName().equals(camel(name)))
            .filter(m -> (Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == float.class)) == single)
            .findFirst().orElseThrow();
    }
    static void replay() throws Exception {
        String wasm = Files.readString(Path.of("wasm/src/lib.rs")).split("\\];", 2)[0];
        var matcher = Pattern.compile("c\"(\\w+)\"").matcher(wasm);
        List<String> names = new ArrayList<>();
        while (matcher.find()) names.add(matcher.group(1));
        int rows = 0;
        int end = -1;
        Set<String> covered = new HashSet<>();
        for (String line : Files.readAllLines(Path.of(System.getenv("RICEMATH_SOLAR_RESULTS")))) {
            if (line.startsWith("END ")) { end = Integer.parseInt(line.substring(4)); continue; }
            check(end == -1, "trailing stream data");
            String[] c = line.split("\\t");
            check(c.length == 8 && c[0].equals("R"), "bad stream row");
            String name = names.get(Integer.parseInt(c[2]));
            boolean single = c[1].equals("f32");
            Method m = method(name, single);
            Object[] args = arguments(m, numbers(c[4]));
            int status = Integer.parseInt(c[6]);
            if (name.equals("table_iam") && status == 0x301 && c[7].equals("values")) status = 0x401;
            try {
                Object result = m.invoke(null, args);
                check(status == 0, "expected failure " + line);
                double[] expected = numbers(c[5]);
                Object[] actual;
                if (result.getClass().isRecord()) {
                    var fields = result.getClass().getRecordComponents();
                    actual = new Object[fields.length];
                    for (int i = 0; i < fields.length; i++) actual[i] = fields[i].getAccessor().invoke(result);
                } else actual = new Object[]{result};
                check(actual.length == expected.length, "output length");
                for (int i = 0; i < actual.length; i++) check(
                    Double.doubleToLongBits(((Number)actual[i]).doubleValue()) == Double.doubleToLongBits(expected[i]),
                    "bits differ " + line + " actual=" + actual[i]);
            } catch (InvocationTargetException wrapped) {
                if (!(wrapped.getCause() instanceof SolarException error)) throw wrapped;
                check(status != 0 && error.kind().ordinal() == (status & 255), "kind " + line);
                check(error.position() == (status >= 256 ? (status >>> 8) - 1 : -1), "position " + line);
                check(error.field().equals(c[7].equals("-") ? "" : c[7]), "field " + line);
                check(error.getMessage().contains(error.kind().name()), "error message");
            }
            covered.add(name + c[1]);
            rows++;
        }
        check(rows > 1000 && rows == end, "incomplete stream");
        check(covered.size() == 119, "missing replay functions: " + covered.size());
        System.out.println("replay: " + rows + " rows agree bit for bit, including native errors");
    }
    static double number(String t) {
        return switch (t.toLowerCase()) {
            case "nan" -> Double.NaN;
            case "inf", "+inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(t);
        };
    }
    static void disc() throws Exception {
        for (String file : new String[]{"tests/data/disc.tsv", "tests/data/disc_f32.tsv"}) {
            boolean single = file.endsWith("_f32.tsv");
            double eps = single ? Math.ulp(1.0f) : Math.ulp(1.0);
            int rows = 0, invalid = 0;
            for (String line : Files.readAllLines(Path.of(file))) {
                if (line.startsWith("#") || line.startsWith("function\t")) continue;
                String[] c = line.split("\t", -1);
                double[] a = new double[10];
                int n = 0;
                while (n < 10 && !c[2 + n].equals("-")) { a[n] = number(c[2 + n]); n++; }
                java.util.function.DoubleSupplier call = switch (c[0]) {
                    case "airmass_kasten1966" -> single ? () -> Solar.airmassKasten1966((float) a[0]) : () -> Solar.airmassKasten1966(a[0]);
                    case "disc_kn" -> single ? () -> Solar.discKn((float) a[0], (float) a[1]) : () -> Solar.discKn(a[0], a[1]);
                    case "disc" -> single ? () -> Solar.disc((float) a[0], (float) a[1], (float) a[2], (float) a[3]) : () -> Solar.disc(a[0], a[1], a[2], a[3]);
                    default -> throw new AssertionError("unknown function " + c[0]);
                };
                if (!c[12].equals("-")) {
                    try { call.getAsDouble(); throw new AssertionError("expected failure " + line); }
                    catch (SolarException expected) { invalid++; }
                } else {
                    check(Math.abs(call.getAsDouble() - Double.parseDouble(c[13]))
                        <= Double.parseDouble(c[16]) * eps * Double.parseDouble(c[15]), "disc differs " + line);
                }
                rows++;
            }
            check(rows > 100 && invalid > 0, "disc rows " + file);
            System.out.println("disc " + file + ": " + rows + " reference rows agree");
        }
        try { Solar.disc(500.0, 90.0, 1361.0, 1.0); throw new AssertionError("zenith 90"); }
        catch (SolarException expected) { }
    }
    static void deltaT() throws Exception {
        int rows = 0;
        double eps = Math.ulp(1.0);
        for (String line : Files.readAllLines(Path.of("tests/data/delta_t.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function\t")) continue;
            String[] c = line.split("\t");
            double year = number(c[2]);
            if (!c[12].equals("-")) {
                try { Solar.deltaT(year); throw new AssertionError("expected failure " + line); }
                catch (SolarException e) { check(e.field().equals("year"), "field year"); }
            } else {
                double got = Solar.deltaT(year);
                check(Math.abs(got - Double.parseDouble(c[13])) <= Double.parseDouble(c[16])
                    * eps * Double.parseDouble(c[15]), "delta_t differs " + line);
            }
            rows++;
        }
        check(rows > 100, "delta_t rows");
        try { Solar.deltaT(6000.5); throw new AssertionError("above range"); }
        catch (SolarException e) { check(e.field().equals("year"), "range field"); }
        try { Solar.deltaT(Double.NaN); throw new AssertionError("nan"); }
        catch (SolarException e) { check(e.kind() == SolarException.Kind.INVALID_INPUT, "nan kind"); }
        check(Math.abs(Solar.deltaT(2000.0f) - Solar.deltaT(2000.0)) < 1e-3, "float agrees");
        System.out.println("delta_t: " + rows + " reference rows agree");
    }
    static void arraysAndErrors() {
        try { Solar.sapmIam(20, new double[]{1}); throw new AssertionError("short SAPM"); }
        catch (IllegalArgumentException expected) { check(expected.getMessage().contains("six"), "SAPM message"); }
        try { Solar.tableIam(20, new double[]{0,90}, new double[]{1}); throw new AssertionError("length mismatch"); }
        catch (SolarException expected) {
            check(expected.kind() == SolarException.Kind.INVALID_INPUT, "error kind");
            check(expected.field().equals("values"), "error field");
            check(!expected.reason().isEmpty() && expected.set() == 0, "native error has no optional numbers");
            check(expected.expected() == 0 && expected.found() == 0 && expected.index() == 0
                && expected.expectedValue() == 0 && expected.foundValue() == 0, "absent numeric fields");
        }
        check(Solar.tableIam(90, new double[]{0,90}, new double[]{1,0}) == 0, "endpoint");
        check(Solar.tableIam(0f, new float[]{0,90}, new float[]{1,0}) == 1f, "float endpoint");
        check(Solar.julianDay(2000,1,1.5) == 2451545, "process continues");
        System.out.println("arrays and errors: ok");
    }
    static void threads() throws Exception {
        try (var pool = Executors.newFixedThreadPool(4)) {
            var jobs = new ArrayList<java.util.concurrent.Callable<Void>>();
            var barrier = new java.util.concurrent.CyclicBarrier(4);
            for (int i = 0; i < 4; i++) {
                final int worker = i;
                jobs.add(() -> {
                    barrier.await();
                    for (int j = 0; j < 100; j++) {
                        arraysAndErrorsQuiet();
                        try {
                            if (worker % 2 == 0) Solar.absoluteAirMass(1.0, -1.0);
                            else Solar.julianDay(2000, 0, 1.0);
                            throw new AssertionError("expected thread-specific error");
                        } catch (SolarException error) {
                            check(error.field().equals(worker % 2 == 0 ? "pressure" : "month"),
                                "thread-specific details leaked");
                        }
                    }
                    return null;
                });
            }
            for (var future : pool.invokeAll(jobs)) future.get();
        }
        System.out.println("threads: 4 workers passed");
    }
    static void arraysAndErrorsQuiet() {
        check(Solar.julianDay(2000, 1, 1.5) == 2451545, "parallel result");
        try { Solar.relativeAirMass(-1.0); throw new AssertionError("expected invalid zenith"); }
        catch (SolarException error) { check(error.field().equals("zenith"), "parallel error isolation"); }
    }
    /** Run all acceptance checks. @param args unused @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        coverage(); panelEnergyDay(); replay(); deltaT(); disc(); arraysAndErrors(); threads();
        check(!Solar.version().isBlank(), "native version");
        check(Solar.errorKind(257) == SolarException.Kind.INVALID_INPUT, "status kind");
        check(Solar.errorKindName(257).equals("invalid_input"), "native error name");
    }
}
