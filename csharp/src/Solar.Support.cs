using System.Runtime.InteropServices;

namespace RiceMath.Solar;

public static partial class Solar
{
    static Solar()
    {
        Loader.Install();
    }

    /// <summary>Gets the version text of the C library.</summary>
    /// <returns>The version.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_solar_version()) ?? string.Empty;

    /// <summary>Gets the error kind of a C status code.</summary>
    /// <param name="code">The C status code, as found in a C error detail.</param>
    /// <returns>The kind.</returns>
    public static SolarErrorKind ErrorKind(int code) => SolarException.ToKind(Native.rm_solar_error_kind(code));

    /// <summary>Gets the C name of the error kind of a status code.</summary>
    /// <param name="code">The C status code.</param>
    /// <returns>The name, such as invalid_input.</returns>
    public static string ErrorKindName(int code) =>
        Marshal.PtrToStringUTF8(Native.rm_solar_error_kind_name(code)) ?? string.Empty;
}
