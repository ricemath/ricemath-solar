using System.Runtime.InteropServices;

namespace RiceMath.Solar;

/// <summary>Bulk call: one call of the C library runs a function of the table on a whole column.</summary>
/// <remarks>Each row is the plain function of the same name. Status codes: 0 ok, 1 invalid input, 2 no value, 3 other.</remarks>
public static partial class Bulk
{
    private const int MaxInputs = 8;
    private static long callsMade;

    /// <summary>Gets the number of calls of rm_solar_bulk_call since the program started (for tests).</summary>
    public static long CallsMade => Interlocked.Read(ref callsMade);

    /// <summary>Runs the plain function <paramref name="name"/> on every row with one call of the C library.</summary>
    /// <param name="name">The name of the plain function, for example ross_temperature.</param>
    /// <param name="inputs">One array for each input. An array of length 1 is used for every row; any other array has as many values as <paramref name="output"/>.</param>
    /// <param name="output">Receives one result for each row; a bad row has NaN.</param>
    /// <param name="status">Receives one code for each row, as long as <paramref name="output"/>; a bad row has a code that is not 0.</param>
    /// <exception cref="ArgumentException">The name is unknown, or a length is wrong. Nothing is written.</exception>
    /// <exception cref="SolarException">The C library refuses the arguments.</exception>
    public static void Call(string name, double[][] inputs, double[] output, int[] status) =>
        Run(name, inputs, output, status, IntPtr.Zero);

    private static void Run(string name, double[][] inputs, double[] output, int[] status, IntPtr stats)
    {
        ArgumentNullException.ThrowIfNull(name);
        ArgumentNullException.ThrowIfNull(inputs);
        ArgumentNullException.ThrowIfNull(output);
        ArgumentNullException.ThrowIfNull(status);
        if (inputs.Length > MaxInputs || status.Length != output.Length)
        {
            throw new ArgumentException("too many inputs, or a status array of another length");
        }

        Loader.Install();
        if (Native.rm_solar_bulk_function_id(name, out uint id, IntPtr.Zero) != 0)
        {
            throw new ArgumentException("unknown function " + name, nameof(name));
        }

        if (output.Length == 0)
        {
            return;
        }

        var pointers = new IntPtr[MaxInputs];
        var lengths = new ulong[MaxInputs];
        Array.Fill(lengths, 1UL);
        var handles = new List<GCHandle>();
        try
        {
            for (int i = 0; i < inputs.Length; i++)
            {
                lengths[i] = (ulong)inputs[i].Length;
                if (inputs[i].Length > 0)
                {
                    var h = GCHandle.Alloc(inputs[i], GCHandleType.Pinned);
                    handles.Add(h);
                    pointers[i] = h.AddrOfPinnedObject();
                }
            }

            var result = GCHandle.Alloc(output, GCHandleType.Pinned);
            handles.Add(result);
            var detail = default(ErrorDetail);
            Interlocked.Increment(ref callsMade);
            IntPtr[] outputs = [result.AddrOfPinnedObject()];
            int code = stats == IntPtr.Zero
                ? Native.rm_solar_bulk_call(id, (ulong)output.Length, pointers, lengths, outputs, status, ref detail)
                : Native.rm_solar_bulk_call_stats(id, (ulong)output.Length, pointers, lengths, outputs, status, stats, ref detail);
            if (code != 0)
            {
                throw new SolarException(code, detail);
            }
        }
        finally
        {
            foreach (var h in handles)
            {
                h.Free();
            }
        }
    }
}
