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
    static void check(int code, MemorySegment detail) {
        if (code != 0) throw new SolarException(code, detail);
    }
}
