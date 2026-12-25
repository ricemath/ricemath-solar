using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Solar;

internal static class Loader
{
    internal const string Variable = "RICEMATH_SOLAR_LIB";
    private static readonly object Gate = new();
    private static bool installed;

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_solar_capi.dll" :
        OperatingSystem.IsMacOS() ? "libricemath_solar_capi.dylib" :
        "libricemath_solar_capi.so";

    internal static void Install()
    {
        lock (Gate)
        {
            if (installed)
            {
                return;
            }

            installed = true;
            NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
        }
    }

    private static string Platform()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X64 => "x64",
            Architecture.X86 => "x86",
            _ => "unknown",
        };
        return os + "-" + arch;
    }

    internal static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string? explicitPath = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(explicitPath))
        {
            if (NativeLibrary.TryLoad(explicitPath, out IntPtr chosen))
            {
                return chosen;
            }

            throw Missing("the file named by " + Variable + " (" + explicitPath + ") did not load");
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", Platform(), "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr own))
        {
            return own;
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw Missing("no library was found in the package or the system search path");
    }

    private static DllNotFoundException Missing(string detail) =>
        new("Cannot load the RiceMath solar C library: " + detail +
            ". Set the environment variable " + Variable + " to the full path of " + FileName + ".");
}
