package com.ricemath.solar;

import java.util.Locale;

/** Platform names used for the packed native library path. */
final class Platform {
    private Platform() {}
    /** Operating system name: linux, macos or windows; other names are kept in lower case. */
    static String os(String name) {
        String lower = name.toLowerCase(Locale.ROOT);
        if (lower.contains("linux")) return "linux";
        if (lower.contains("mac") || lower.contains("darwin")) return "macos";
        if (lower.contains("windows")) return "windows";
        return lower.trim();
    }
    /** Architecture name: x86_64 or aarch64; other names are kept in lower case. */
    static String arch(String name) {
        String lower = name.toLowerCase(Locale.ROOT);
        if (lower.equals("amd64") || lower.equals("x86_64") || lower.equals("x64")) return "x86_64";
        if (lower.equals("aarch64") || lower.equals("arm64")) return "aarch64";
        return lower.trim();
    }
    /** Platform name of this machine, for example linux-x86_64. */
    static String current() {
        return os(System.getProperty("os.name", "")) + "-" + arch(System.getProperty("os.arch", ""));
    }
    /** Jar entry of the library for a platform. */
    static String resource(String platform, String file) {
        return "/native/" + platform + "/" + file;
    }
    /** Error text for a platform that the jar does not hold. */
    static String missing(String platform, String file) {
        return "The jar holds no native library for platform " + platform + " (" + resource(platform, file)
            + "). Set the property -Dricemath.solar.lib=/path/" + file + " or RICEMATH_SOLAR_LIB.";
    }
}
