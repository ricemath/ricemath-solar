package com.ricemath.solar;

import java.io.IOException;
import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.concurrent.ConcurrentHashMap;
import static java.lang.foreign.ValueLayout.*;

final class Native {
    private Native() {}
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    // FFM requires native access; signatures and static string ownership follow the C header.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_solar_capi");
        String configured = System.getProperty("ricemath.solar.lib");
        if (configured == null || configured.isBlank()) configured = System.getenv("RICEMATH_SOLAR_LIB");
        try {
            if (configured != null && !configured.isBlank())
                return SymbolLookup.libraryLookup(Path.of(configured).toAbsolutePath(), Arena.global());
            String platform = Platform.current();
            try (var resource = Native.class.getResourceAsStream(Platform.resource(platform, file))) {
                if (resource != null) {
                    Path folder = Files.createTempDirectory("ricemath-solar-");
                    Path extracted = folder.resolve(file);
                    // Exit hooks run in reverse order: the file goes first, then its folder.
                    folder.toFile().deleteOnExit();
                    extracted.toFile().deleteOnExit();
                    Files.copy(resource, extracted);
                    return SymbolLookup.libraryLookup(extracted, Arena.global());
                }
            }
            System.loadLibrary("ricemath_solar_capi");
            return SymbolLookup.loaderLookup();
        } catch (IOException | UnsatisfiedLinkError | IllegalArgumentException error) {
            throw new UnsatisfiedLinkError("Cannot load " + file + " on platform " + Platform.current()
                + ". " + Platform.missing(Platform.current(), file) + " Cause: " + error);
        }
    }
    private static MemoryLayout layout(Object value) {
        if (value instanceof Double) return JAVA_DOUBLE;
        if (value instanceof Float) return JAVA_FLOAT;
        if (value instanceof Integer) return JAVA_INT;
        if (value instanceof Long) return JAVA_LONG;
        if (value instanceof MemorySegment) return ADDRESS;
        throw new IllegalArgumentException("unsupported native argument");
    }
    // FFM requires native access; signatures and static string ownership follow the C header.
    @SuppressWarnings("restricted")
    private static Object invoke(String name, boolean text, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            LIBRARY.find(key).orElseThrow(() -> new UnsatisfiedLinkError("Missing C function " + key)),
            FunctionDescriptor.of(text ? ADDRESS : JAVA_INT,
                Arrays.stream(args).map(Native::layout).toArray(MemoryLayout[]::new))));
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error error) { throw error; }
        catch (Throwable error) { throw new IllegalStateException("Native call failed: " + name, error); }
    }
    static int call(String name, Object... args) { return (Integer)invoke(name, false, args); }
    // FFM requires native access; signatures and static string ownership follow the C header.
    @SuppressWarnings("restricted")
    static String text(String name, Object... args) {
        return ((MemorySegment)invoke(name, true, args)).reinterpret(256).getString(0);
    }
    // Preserve each boxed argument's C type, including integer arguments in float calls.
    static Number scalar(String name, boolean single, Object... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(single ? JAVA_FLOAT : JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(208, 8);
            Object[] args = Arrays.copyOf(inputs, inputs.length + 2);
            args[inputs.length] = out;
            args[inputs.length + 1] = detail;
            check(call(name, args), detail);
            if (single) return out.get(JAVA_FLOAT, 0);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final java.util.concurrent.atomic.AtomicLong BULK_CALLS = new java.util.concurrent.atomic.AtomicLong();
    static long bulkCalls() { return BULK_CALLS.get(); }
    // One call of rm_solar_bulk_call for the whole column; the loop over the rows is in the C library.
    static void bulk(String name, double[][] inputs, double[] out, int[] status) {
        if (inputs.length > 8 || status.length != out.length)
            throw new IllegalArgumentException("too many inputs, or a status array of another length");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment id = arena.allocate(JAVA_INT);
            if (call("rm_solar_bulk_function_id", arena.allocateFrom(name), id, MemorySegment.NULL) != 0)
                throw new IllegalArgumentException("unknown function " + name);
            int rows = out.length;
            if (rows == 0) return;
            MemorySegment pointers = arena.allocate(ADDRESS, 8);
            MemorySegment lengths = arena.allocate(JAVA_LONG, 8);
            for (int i = 0; i < 8; i++) lengths.setAtIndex(JAVA_LONG, i, 1L);
            for (int i = 0; i < inputs.length; i++) {
                lengths.setAtIndex(JAVA_LONG, i, (long) inputs[i].length);
                pointers.setAtIndex(ADDRESS, i, inputs[i].length == 0 ? MemorySegment.NULL : arena.allocateFrom(JAVA_DOUBLE, inputs[i]));
            }
            MemorySegment result = arena.allocate(JAVA_DOUBLE, rows);
            MemorySegment outputs = arena.allocate(ADDRESS);
            outputs.set(ADDRESS, 0, result);
            MemorySegment codes = arena.allocate(JAVA_INT, rows);
            MemorySegment detail = arena.allocate(208, 8);
            BULK_CALLS.incrementAndGet();
            int code = call("rm_solar_bulk_call", id.get(JAVA_INT, 0), (long) rows, pointers, lengths, outputs, codes, detail);
            check(code, detail);
            MemorySegment.copy(result, JAVA_DOUBLE, 0, out, 0, rows);
            MemorySegment.copy(codes, JAVA_INT, 0, status, 0, rows);
        }
    }
    // Layout of rm_solar_bulk_stats in ricemath_solar_bulk.h (296 bytes); summary is 176 bytes, limit 24, histogram 48.
    private static final long STATS = 296, SUMMARY = 176, LIMIT = 24;
    private static void putSummary(MemorySegment m, long o, Bulk.Summary s) {
        m.set(JAVA_LONG, o, s.count()); m.set(JAVA_LONG, o + 8, s.failed());
        m.set(JAVA_DOUBLE, o + 16, s.mean()); m.set(JAVA_DOUBLE, o + 24, s.stdDev());
        m.set(JAVA_INT, o + 32, s.hasMin() ? 1 : 0); m.set(JAVA_INT, o + 36, s.hasMax() ? 1 : 0);
        m.set(JAVA_LONG, o + 40, s.minRow()); m.set(JAVA_DOUBLE, o + 48, s.min());
        m.set(JAVA_LONG, o + 56, s.maxRow()); m.set(JAVA_DOUBLE, o + 64, s.max());
        for (int i = 0; i < 13; i++) m.set(JAVA_LONG, o + 72 + 8L * i, s.state()[i]);
    }
    private static Bulk.Summary getSummary(MemorySegment m, long o) {
        long[] state = new long[13];
        for (int i = 0; i < 13; i++) state[i] = m.get(JAVA_LONG, o + 72 + 8L * i);
        return new Bulk.Summary(m.get(JAVA_LONG, o), m.get(JAVA_LONG, o + 8), m.get(JAVA_DOUBLE, o + 16),
            m.get(JAVA_DOUBLE, o + 24), m.get(JAVA_INT, o + 32) != 0, m.get(JAVA_DOUBLE, o + 48), m.get(JAVA_LONG, o + 40),
            m.get(JAVA_INT, o + 36) != 0, m.get(JAVA_DOUBLE, o + 64), m.get(JAVA_LONG, o + 56), state);
    }
    // Builds the C structure in the arena for the shape of the options; the counts start at zero.
    private static MemorySegment newStats(Arena arena, int parts, long firstRow, double[] limits, double low, double high,
                                          long bins, long groups, int[] ids) {
        MemorySegment m = arena.allocate(STATS, 8);
        m.set(JAVA_LONG, 0, STATS); m.set(JAVA_LONG, 8, firstRow); m.set(JAVA_INT, 16, parts);
        if ((parts & 2) != 0 && limits != null && limits.length > 0) {
            MemorySegment l = arena.allocate(LIMIT * limits.length, 8);
            for (int i = 0; i < limits.length; i++) l.set(JAVA_DOUBLE, LIMIT * i, limits[i]);
            m.set(JAVA_LONG, 200, (long) limits.length); m.set(ADDRESS, 208, l);
        }
        if ((parts & 4) != 0) {
            m.set(JAVA_DOUBLE, 216, low); m.set(JAVA_DOUBLE, 224, high); m.set(JAVA_LONG, 232, bins);
            if (bins > 0) m.set(ADDRESS, 240, arena.allocate(8 * bins, 8));
        }
        if ((parts & 8) != 0) {
            m.set(JAVA_LONG, 264, groups);
            if (groups > 0) m.set(ADDRESS, 272, arena.allocate(SUMMARY * groups, 8));
            if (ids != null && ids.length > 0) {
                m.set(JAVA_LONG, 280, (long) ids.length); m.set(ADDRESS, 288, arena.allocateFrom(JAVA_INT, ids));
            }
        }
        return m;
    }
    // FFM requires native access; the pointers come from the structure that the C library filled.
    @SuppressWarnings("restricted")
    private static Bulk.Stats readStats(MemorySegment m) {
        int parts = m.get(JAVA_INT, 16);
        Bulk.LimitCount[] limits = new Bulk.LimitCount[(int) m.get(JAVA_LONG, 200)];
        if (limits.length > 0) {
            MemorySegment l = m.get(ADDRESS, 208).reinterpret(LIMIT * limits.length);
            for (int i = 0; i < limits.length; i++)
                limits[i] = new Bulk.LimitCount(l.get(JAVA_DOUBLE, LIMIT * i), l.get(JAVA_LONG, LIMIT * i + 8), l.get(JAVA_LONG, LIMIT * i + 16));
        }
        long[] counts = new long[(int) m.get(JAVA_LONG, 232)];
        if (counts.length > 0)
            MemorySegment.copy(m.get(ADDRESS, 240).reinterpret(8L * counts.length), JAVA_LONG, 0, counts, 0, counts.length);
        Bulk.Summary[] groups = new Bulk.Summary[(int) m.get(JAVA_LONG, 264)];
        if (groups.length > 0) {
            MemorySegment g = m.get(ADDRESS, 272).reinterpret(SUMMARY * groups.length);
            for (int i = 0; i < groups.length; i++) groups[i] = getSummary(g, SUMMARY * i);
        }
        return new Bulk.Stats(getSummary(m, 24), limits, m.get(JAVA_DOUBLE, 216), m.get(JAVA_DOUBLE, 224), counts, m.get(JAVA_LONG, 248), m.get(JAVA_LONG, 256), groups, parts,
            m.get(JAVA_LONG, 8));
    }
    // One call of rm_solar_bulk_call_stats: the results and the statistics come from the C library.
    static Bulk.Stats bulkStats(String name, double[][] inputs, double[] out, int[] status, Bulk.StatsOptions o) {
        int parts = (o.summary() ? 1 : 0) | (o.limits() != null && o.limits().length > 0 ? 2 : 0)
            | (o.histogramBins() > 0 ? 4 : 0) | (o.groups() > 0 ? 8 : 0);
        if (parts == 0) {
            bulk(name, inputs, out, status);
            try (Arena arena = Arena.ofConfined()) {
                return readStats(newStats(arena, 0, o.firstRow(), null, 0, 0, 0, 0, null));
            }
        }
        if (inputs.length > 8 || status.length != out.length || out.length == 0)
            throw new IllegalArgumentException("too many inputs, an empty call, or a status array of another length");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment id = arena.allocate(JAVA_INT);
            if (call("rm_solar_bulk_function_id", arena.allocateFrom(name), id, MemorySegment.NULL) != 0)
                throw new IllegalArgumentException("unknown function " + name);
            int rows = out.length;
            MemorySegment pointers = arena.allocate(ADDRESS, 8);
            MemorySegment lengths = arena.allocate(JAVA_LONG, 8);
            for (int i = 0; i < 8; i++) lengths.setAtIndex(JAVA_LONG, i, 1L);
            for (int i = 0; i < inputs.length; i++) {
                lengths.setAtIndex(JAVA_LONG, i, (long) inputs[i].length);
                pointers.setAtIndex(ADDRESS, i, inputs[i].length == 0 ? MemorySegment.NULL : arena.allocateFrom(JAVA_DOUBLE, inputs[i]));
            }
            MemorySegment result = arena.allocate(JAVA_DOUBLE, rows);
            MemorySegment outputs = arena.allocate(ADDRESS);
            outputs.set(ADDRESS, 0, result);
            MemorySegment codes = arena.allocate(JAVA_INT, rows);
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment stats = newStats(arena, parts, o.firstRow(), o.limits(), o.histogramLow(), o.histogramHigh(),
                o.histogramBins(), o.groups(), o.groupIds());
            BULK_CALLS.incrementAndGet();
            int code = call("rm_solar_bulk_call_stats", id.get(JAVA_INT, 0), (long) rows, pointers, lengths, outputs, codes, stats, detail);
            check(code, detail);
            MemorySegment.copy(result, JAVA_DOUBLE, 0, out, 0, rows);
            MemorySegment.copy(codes, JAVA_INT, 0, status, 0, rows);
            return readStats(stats);
        }
    }
    // rm_solar_bulk_stats_merge of the C library on copies of both values.
    static Bulk.Stats bulkMerge(Bulk.Stats a, Bulk.Stats b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment x = toC(arena, a), y = toC(arena, b);
            MemorySegment detail = arena.allocate(208, 8);
            check(call("rm_solar_bulk_stats_merge", x, y, detail), detail);
            return readStats(x);
        }
    }
    // FFM requires native access; the pointers come from the structure that the C library filled.
    @SuppressWarnings("restricted")
    private static MemorySegment toC(Arena arena, Bulk.Stats s) {
        double[] limits = new double[s.limits().length];
        for (int i = 0; i < limits.length; i++) limits[i] = s.limits()[i].limit();
        MemorySegment m = newStats(arena, s.parts(), s.firstRow(), limits, s.histogramLow(), s.histogramHigh(), s.histogramCounts().length, s.groups().length, null);
        putSummary(m, 24, s.summary());
        for (int i = 0; i < limits.length; i++) {
            MemorySegment l = m.get(ADDRESS, 208).reinterpret(LIMIT * limits.length);
            l.set(JAVA_LONG, LIMIT * i + 8, s.limits()[i].below()); l.set(JAVA_LONG, LIMIT * i + 16, s.limits()[i].atOrAbove());
        }
        if (s.histogramCounts().length > 0) {
            MemorySegment c = m.get(ADDRESS, 240).reinterpret(8L * s.histogramCounts().length);
            MemorySegment.copy(s.histogramCounts(), 0, c, JAVA_LONG, 0, s.histogramCounts().length);
            m.set(JAVA_LONG, 248, s.histogramBelow()); m.set(JAVA_LONG, 256, s.histogramAbove());
        }
        if (s.groups().length > 0) {
            MemorySegment g = m.get(ADDRESS, 272).reinterpret(SUMMARY * s.groups().length);
            for (int i = 0; i < s.groups().length; i++) putSummary(g, SUMMARY * i, s.groups()[i]);
        }
        return m;
    }
    static void check(int code, MemorySegment detail) {
        if (code != 0) throw new SolarException(code, detail);
    }
}
