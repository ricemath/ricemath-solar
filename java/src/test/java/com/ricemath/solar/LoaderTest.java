package com.ricemath.solar;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Loader integration checks in fresh virtual machines. */
public final class LoaderTest {
    private LoaderTest() {}
    private static String run(String classPath, String property, String environment, String systemPath,
                              boolean success) throws Exception {
        var command = new ArrayList<>(List.of(
            Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED"));
        if (property != null) command.add("-Dricemath.solar.lib=" + property);
        command.add("-Djava.library.path=" + systemPath);
        command.addAll(List.of("-cp", classPath, LoaderTest.class.getName(), "probe"));
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_SOLAR_LIB");
        if (environment != null) builder.environment().put("RICEMATH_SOLAR_LIB", environment);
        Process process = builder.start();
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        int exit = process.waitFor();
        BindingTest.check((exit == 0) == success, command + " exit=" + exit + " " + output);
        if (success) BindingTest.check(output.contains("loaded"), output);
        else BindingTest.check(output.contains("ricemath.solar.lib") &&
            output.contains(System.mapLibraryName("ricemath_solar_capi")) &&
            output.contains(Platform.current()), output);
        return output;
    }
    private static void entry(JarOutputStream jar, String name, Path file) throws IOException {
        jar.putNextEntry(new JarEntry(name));
        Files.copy(file, jar);
        jar.closeEntry();
    }
    /** Run isolated loader checks.
     * @param args probe for an isolated child, or no arguments for the suite
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        if (args.length != 0) {
            BindingTest.check(!Solar.version().isBlank(), "version");
            System.out.println("loaded");
            return;
        }
        String other = Platform.missing("plan9-riscv", "lib.so");
        BindingTest.check(other.contains("plan9-riscv") && other.contains("ricemath.solar.lib"), other);
        BindingTest.check(Platform.os("Mac OS X").equals("macos") && Platform.os("Windows 11").equals("windows")
            && Platform.arch("amd64").equals("x86_64") && Platform.arch("arm64").equals("aarch64"), "names");
        String classes = Path.of("target/java/classes").toAbsolutePath().toString();
        String library = Path.of("target/release", System.mapLibraryName("ricemath_solar_capi"))
            .toAbsolutePath().toString();
        String missing = Path.of("target/java/missing").toAbsolutePath().toString();
        String system = Path.of("target/release").toAbsolutePath().toString();
        run(classes, library, missing, missing, true);
        run(classes, null, library, missing, true);
        run(classes, "", library, missing, true);
        run(classes, missing, library, system, false);
        run(classes, null, null, system, true);
        run(classes, null, null, missing, false);
        Path packed = Path.of("target/java/loader-test.jar");
        try (var jar = new JarOutputStream(Files.newOutputStream(packed));
             var files = Files.walk(Path.of(classes))) {
            for (Path file : files.filter(Files::isRegularFile).toList())
                entry(jar, Path.of(classes).relativize(file).toString().replace('\\', '/'), file);
            entry(jar, "native/" + Platform.current() + "/" + System.mapLibraryName("ricemath_solar_capi"),
                Path.of(library));
        }
        run(packed.toAbsolutePath().toString(), null, null, missing, true);
        System.out.println("loader: property, environment, packed jar, system and failure diagnostics passed");
    }
}
