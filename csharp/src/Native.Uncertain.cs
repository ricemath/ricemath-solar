using System.Collections.Concurrent;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Solar;

internal static unsafe partial class Native
{
    private static readonly ConcurrentDictionary<string, IntPtr> Exports = new();
    private static IntPtr library;

    private static IntPtr Export(string name) => Exports.GetOrAdd(name, key =>
    {
        Loader.Install();
        if (library == IntPtr.Zero)
        {
            library = NativeLibrary.Load(Library, typeof(Native).Assembly, null);
        }

        return NativeLibrary.GetExport(library, key);
    });

    [LibraryImport(Library, EntryPoint = "rm_solar_note_text")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    private static partial IntPtr rm_solar_note_text(int note);

    // One shared runner keeps every Propagate method a one-line call.
    internal static UncertainResult Propagate(string name, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> corr, params string[] inputs)
    {
        int n = inputs.Length;
        if (values.Length != n || stdDevs.Length != n)
        {
            throw new ArgumentException("values and stdDevs need " + n + " items");
        }

        if (!corr.IsEmpty && corr.Length != n * n)
        {
            throw new ArgumentException("corr needs " + (n * n) + " items or none");
        }

        IntPtr function = Export("rm_solar_" + name + "_propagate");
        double outValue = 0.0;
        double outStd = 0.0;
        int outNote = 0;
        double[] grad = new double[n];
        var detail = default(ErrorDetail);
        int status;
        fixed (double* v = values)
        fixed (double* u = stdDevs)
        fixed (double* r = corr)
        fixed (double* g = grad)
        {
            status = ((delegate* unmanaged[Cdecl]<double*, double*, double*, double*, double*, int*, double*, ErrorDetail*, int>)function)(
                v, u, corr.IsEmpty ? null : r, &outValue, &outStd, &outNote, g, &detail);
        }

        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        var warnings = new List<string>();
        string? reason = null;
        if ((outNote & 255) == 1)
        {
            int at = (outNote >>> 8) - 1;
            warnings.Add("near_limit: input " + (at >= 0 && at < n ? inputs[at] : "unknown") + " is within 2 standard deviations of its limit");
        }
        else if ((outNote & 255) == 2)
        {
            reason = Marshal.PtrToStringUTF8(rm_solar_note_text(outNote)) ?? "unavailable";
        }

        return new UncertainResult(outValue, outStd, grad, [.. warnings], reason);
    }
}
