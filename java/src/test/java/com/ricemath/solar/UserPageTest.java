package com.ricemath.solar;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.regex.Pattern;

/** Compile and run the complete example directly from the user page. */
public final class UserPageTest {
    private UserPageTest() {}
    private static String execute(List<String> command) throws Exception {
        var process = new ProcessBuilder(command).redirectErrorStream(true).start();
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        BindingTest.check(process.waitFor() == 0, command + " " + output);
        return output;
    }
    /** Verify the user example and function reference.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var example = Pattern.compile("```java\\n(.*?)```", Pattern.DOTALL).matcher(page);
        BindingTest.check(example.find(), "complete Java example missing");
        Path source = Path.of("target/java/Example.java");
        Files.writeString(source, example.group(1));
        String bin = Path.of(System.getProperty("java.home"), "bin").toString();
        execute(List.of(Path.of(bin, "javac").toString(), "--release", "22", "-Xlint:all", "-Werror",
            "-cp", "target/java/classes", "-d", "target/java/classes", source.toString()));
        String actual = execute(List.of(Path.of(bin, "java").toString(), "--enable-native-access=ALL-UNNAMED",
            "-Dricemath.solar.lib=" + Path.of("target/release", System.mapLibraryName("ricemath_solar_capi")).toAbsolutePath(),
            "-cp", "target/java/classes", "Example"));
        var expected = Pattern.compile("```text\\n(.*?)```", Pattern.DOTALL).matcher(page);
        BindingTest.check(expected.find(), "example output missing");
        BindingTest.check(actual.replace("\r\n", "\n").equals(expected.group(1)), "example output differs: " + actual);
        for (var method : Solar.class.getDeclaredMethods()) {
            if (java.lang.reflect.Modifier.isPublic(method.getModifiers()))
                BindingTest.check(page.contains("### " + method.getName() + "\n"), "undocumented method " + method);
        }
        BindingTest.check(page.contains("## Release notes") && page.contains("## Errors and memory"), "missing user guidance");
        System.out.println("user page: example output, errors and every Java method passed");
    }
}
