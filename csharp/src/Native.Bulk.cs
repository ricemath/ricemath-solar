using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Solar;

internal static partial class Native
{
    // Hand-written from capi/include/ricemath_solar_bulk.h: the header is not in the generated list.
    [LibraryImport(Library, EntryPoint = "rm_solar_bulk_function_id", StringMarshalling = StringMarshalling.Utf8)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_bulk_function_id(string name, out uint id, IntPtr detail);

    [LibraryImport(Library, EntryPoint = "rm_solar_bulk_call")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_bulk_call(uint function, ulong rows, IntPtr[] inputs, ulong[] inputLengths, IntPtr[] outputs, int[] rowStatus, ref ErrorDetail detail);
}
