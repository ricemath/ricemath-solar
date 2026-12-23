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
    static void check(int code, MemorySegment detail) {
        if (code != 0) throw new SolarException(code, detail);
    }
}
