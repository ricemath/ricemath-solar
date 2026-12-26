using System.Runtime.InteropServices;

namespace RiceMath.Solar;

/// <summary>Asks for a histogram of <paramref name="Bins"/> equal bins between <paramref name="Low"/> and <paramref name="High"/>.</summary>
public sealed record HistogramOptions(double Low, double High, ulong Bins);

/// <summary>The statistics of the results of one set of rows. A failed row is counted and left out.</summary>
/// <param name="Count">Rows with a finite result.</param>
/// <param name="Failed">Rows that failed.</param>
/// <param name="Mean">Mean of the results.</param>
/// <param name="StdDev">Sample standard deviation.</param>
/// <param name="HasMin">True when there is a smallest value.</param>
/// <param name="HasMax">True when there is a largest value.</param>
/// <param name="MinRow">Row of the smallest value.</param>
/// <param name="Min">Smallest value.</param>
/// <param name="MaxRow">Row of the largest value.</param>
/// <param name="Max">Largest value.</param>
/// <param name="State">State words of the C library, used by the merge only.</param>
public sealed record BulkSummary(
    ulong Count, ulong Failed, double Mean, double StdDev, bool HasMin, bool HasMax,
    ulong MinRow, double Min, ulong MaxRow, double Max, ulong[] State);

/// <summary>The number of results below a limit and at or above it.</summary>
public sealed record LimitCount(double Limit, ulong Below, ulong AtOrAbove);

/// <summary>The histogram of a call.</summary>
public sealed record HistogramCounts(double Low, double High, ulong[] Counts, ulong Below, ulong Above);

/// <summary>The statistics that a bulk call fills. They describe the results of the formula, not the uncertainty of the inputs.</summary>
/// <remarks>A percentile from the histogram is a range between two bin edges.</remarks>
public sealed record BulkStats(
    BulkSummary? Summary, LimitCount[] Limits, HistogramCounts? Histogram, BulkSummary[] Groups)
{
    internal uint Parts { get; init; }
}

public static partial class Bulk
{
    // Sizes of the C structures of ricemath_solar_bulk.h on a 64-bit machine.
    private const int SummarySize = 176;
    private const int LimitSize = 24;
    private const int StatsSize = 296;
    private const int StatsHeader = 24;

    /// <summary>Runs the plain function on every row and fills the statistics in the same pass.</summary>
    /// <param name="name">The name of the plain function.</param>
    /// <param name="inputs">One array for each input, as in <see cref="Call(string, double[][], double[], int[])"/>.</param>
    /// <param name="output">Receives one result for each row.</param>
    /// <param name="status">Receives one code for each row.</param>
    /// <param name="summary">True asks for count, failed rows, mean, standard deviation, smallest and largest value.</param>
    /// <param name="limits">Asks for the rows below and at or above each limit.</param>
    /// <param name="histogram">Asks for a histogram.</param>
    /// <param name="groups">The number of groups; <paramref name="groupIds"/> has one group number for each row of the call.</param>
    /// <param name="groupIds">One group number for each row of the call.</param>
    /// <param name="firstRow">The number of the first row of the call in the whole table.</param>
    /// <returns>The statistics, or null when none was asked for (the result is then that of the call with no statistics).</returns>
    /// <exception cref="ArgumentException">The name is unknown, or a length is wrong. Nothing is written.</exception>
    /// <exception cref="SolarException">The C library refuses the arguments.</exception>
    public static BulkStats? Call(
        string name, double[][] inputs, double[] output, int[] status,
        bool summary = false, double[]? limits = null, HistogramOptions? histogram = null,
        ulong groups = 0, uint[]? groupIds = null, ulong firstRow = 0)
    {
        uint parts = (summary ? 1u : 0) | (limits is { Length: > 0 } ? 2u : 0) | (histogram is not null ? 4u : 0) | (groups > 0 ? 8u : 0);
        if (parts == 0)
        {
            Call(name, inputs, output, status);
            return null;
        }

        ArgumentNullException.ThrowIfNull(output);
        if (groups > 0 && (groupIds is null || (ulong)groupIds.Length != (ulong)output.Length))
        {
            throw new ArgumentException("groupIds needs one group number for each row", nameof(groupIds));
        }

        var memory = new List<IntPtr>();
        IntPtr stats = Alloc(memory, StatsSize);
        try
        {
            Marshal.WriteInt64(stats, 0, StatsSize);
            Marshal.WriteInt64(stats, 8, (long)firstRow);
            Marshal.WriteInt32(stats, 16, (int)parts);
            if ((parts & 2) != 0)
            {
                IntPtr table = Alloc(memory, limits!.Length * LimitSize);
                for (int i = 0; i < limits.Length; i++)
                {
                    Marshal.WriteInt64(table, i * LimitSize, BitConverter.DoubleToInt64Bits(limits[i]));
                }

                Marshal.WriteInt64(stats, 200, limits.Length);
                Marshal.WriteIntPtr(stats, 208, table);
            }

            if ((parts & 4) != 0)
            {
                IntPtr counts = Alloc(memory, checked((int)histogram!.Bins * 8));
                Marshal.WriteInt64(stats, 216, BitConverter.DoubleToInt64Bits(histogram.Low));
                Marshal.WriteInt64(stats, 224, BitConverter.DoubleToInt64Bits(histogram.High));
                Marshal.WriteInt64(stats, 232, (long)histogram.Bins);
                Marshal.WriteIntPtr(stats, 240, counts);
            }

            GCHandle ids = default;
            if ((parts & 8) != 0)
            {
                Marshal.WriteInt64(stats, 264, (long)groups);
                Marshal.WriteIntPtr(stats, 272, Alloc(memory, checked((int)groups * SummarySize)));
                ids = GCHandle.Alloc(groupIds, GCHandleType.Pinned);
                Marshal.WriteInt64(stats, 280, groupIds!.Length);
                Marshal.WriteIntPtr(stats, 288, ids.AddrOfPinnedObject());
            }

            try
            {
                Run(name, inputs, output, status, stats);
                return Read(stats, parts);
            }
            finally
            {
                if (ids.IsAllocated)
                {
                    ids.Free();
                }
            }
        }
        finally
        {
            foreach (IntPtr p in memory)
            {
                Marshal.FreeHGlobal(p);
            }
        }
    }

    /// <summary>Joins the statistics of two parts of a table: the result equals the statistics of the joined rows.</summary>
    /// <param name="first">The statistics of the first part.</param>
    /// <param name="second">The statistics of the second part; it needs the same parts, limits, bins, edges and group count.</param>
    /// <returns>The joined statistics.</returns>
    /// <exception cref="SolarException">The two do not fit; nothing is changed.</exception>
    public static BulkStats Merge(BulkStats first, BulkStats second)
    {
        ArgumentNullException.ThrowIfNull(first);
        ArgumentNullException.ThrowIfNull(second);
        var memory = new List<IntPtr>();
        try
        {
            IntPtr dst = Build(memory, first);
            IntPtr src = Build(memory, second);
            var detail = default(ErrorDetail);
            int code = Native.rm_solar_bulk_stats_merge(dst, src, ref detail);
            if (code != 0)
            {
                throw new SolarException(code, detail);
            }

            return Read(dst, first.Parts);
        }
        finally
        {
            foreach (IntPtr p in memory)
            {
                Marshal.FreeHGlobal(p);
            }
        }
    }

    private static IntPtr Alloc(List<IntPtr> memory, int bytes)
    {
        IntPtr p = Marshal.AllocHGlobal(Math.Max(bytes, 8));
        for (int i = 0; i < Math.Max(bytes, 8); i += 8)
        {
            Marshal.WriteInt64(p, i, 0);
        }

        memory.Add(p);
        return p;
    }

    private static IntPtr Build(List<IntPtr> memory, BulkStats s)
    {
        IntPtr stats = Alloc(memory, StatsSize);
        Marshal.WriteInt64(stats, 0, StatsSize);
        Marshal.WriteInt32(stats, 16, (int)s.Parts);
        if (s.Summary is not null)
        {
            WriteSummary(stats + StatsHeader, s.Summary);
        }

        if (s.Limits.Length > 0)
        {
            IntPtr table = Alloc(memory, s.Limits.Length * LimitSize);
            for (int i = 0; i < s.Limits.Length; i++)
            {
                Marshal.WriteInt64(table, i * LimitSize, BitConverter.DoubleToInt64Bits(s.Limits[i].Limit));
                Marshal.WriteInt64(table, (i * LimitSize) + 8, (long)s.Limits[i].Below);
                Marshal.WriteInt64(table, (i * LimitSize) + 16, (long)s.Limits[i].AtOrAbove);
            }

            Marshal.WriteInt64(stats, 200, s.Limits.Length);
            Marshal.WriteIntPtr(stats, 208, table);
        }

        if (s.Histogram is not null)
        {
            IntPtr counts = Alloc(memory, s.Histogram.Counts.Length * 8);
            for (int i = 0; i < s.Histogram.Counts.Length; i++)
            {
                Marshal.WriteInt64(counts, i * 8, (long)s.Histogram.Counts[i]);
            }

            Marshal.WriteInt64(stats, 216, BitConverter.DoubleToInt64Bits(s.Histogram.Low));
            Marshal.WriteInt64(stats, 224, BitConverter.DoubleToInt64Bits(s.Histogram.High));
            Marshal.WriteInt64(stats, 232, s.Histogram.Counts.Length);
            Marshal.WriteIntPtr(stats, 240, counts);
            Marshal.WriteInt64(stats, 248, (long)s.Histogram.Below);
            Marshal.WriteInt64(stats, 256, (long)s.Histogram.Above);
        }

        if (s.Groups.Length > 0)
        {
            IntPtr table = Alloc(memory, s.Groups.Length * SummarySize);
            for (int i = 0; i < s.Groups.Length; i++)
            {
                WriteSummary(table + (i * SummarySize), s.Groups[i]);
            }

            Marshal.WriteInt64(stats, 264, s.Groups.Length);
            Marshal.WriteIntPtr(stats, 272, table);
        }

        return stats;
    }

    private static void WriteSummary(IntPtr p, BulkSummary s)
    {
        Marshal.WriteInt64(p, 0, (long)s.Count);
        Marshal.WriteInt64(p, 8, (long)s.Failed);
        Marshal.WriteInt64(p, 16, BitConverter.DoubleToInt64Bits(s.Mean));
        Marshal.WriteInt64(p, 24, BitConverter.DoubleToInt64Bits(s.StdDev));
        Marshal.WriteInt32(p, 32, s.HasMin ? 1 : 0);
        Marshal.WriteInt32(p, 36, s.HasMax ? 1 : 0);
        Marshal.WriteInt64(p, 40, (long)s.MinRow);
        Marshal.WriteInt64(p, 48, BitConverter.DoubleToInt64Bits(s.Min));
        Marshal.WriteInt64(p, 56, (long)s.MaxRow);
        Marshal.WriteInt64(p, 64, BitConverter.DoubleToInt64Bits(s.Max));
        for (int i = 0; i < 13; i++)
        {
            Marshal.WriteInt64(p, 72 + (i * 8), (long)s.State[i]);
        }
    }

    private static BulkSummary ReadSummary(IntPtr p)
    {
        var state = new ulong[13];
        for (int i = 0; i < 13; i++)
        {
            state[i] = (ulong)Marshal.ReadInt64(p, 72 + (i * 8));
        }

        return new BulkSummary(
            (ulong)Marshal.ReadInt64(p, 0), (ulong)Marshal.ReadInt64(p, 8),
            BitConverter.Int64BitsToDouble(Marshal.ReadInt64(p, 16)), BitConverter.Int64BitsToDouble(Marshal.ReadInt64(p, 24)),
            Marshal.ReadInt32(p, 32) != 0, Marshal.ReadInt32(p, 36) != 0,
            (ulong)Marshal.ReadInt64(p, 40), BitConverter.Int64BitsToDouble(Marshal.ReadInt64(p, 48)),
            (ulong)Marshal.ReadInt64(p, 56), BitConverter.Int64BitsToDouble(Marshal.ReadInt64(p, 64)), state);
    }

    private static BulkStats Read(IntPtr stats, uint parts)
    {
        BulkSummary? summary = (parts & 1) != 0 ? ReadSummary(stats + StatsHeader) : null;
        var limits = new LimitCount[(parts & 2) != 0 ? (int)Marshal.ReadInt64(stats, 200) : 0];
        IntPtr table = Marshal.ReadIntPtr(stats, 208);
        for (int i = 0; i < limits.Length; i++)
        {
            limits[i] = new LimitCount(
                BitConverter.Int64BitsToDouble(Marshal.ReadInt64(table, i * LimitSize)),
                (ulong)Marshal.ReadInt64(table, (i * LimitSize) + 8), (ulong)Marshal.ReadInt64(table, (i * LimitSize) + 16));
        }

        HistogramCounts? histogram = null;
        if ((parts & 4) != 0)
        {
            var counts = new ulong[(int)Marshal.ReadInt64(stats, 232)];
            IntPtr cp = Marshal.ReadIntPtr(stats, 240);
            for (int i = 0; i < counts.Length; i++)
            {
                counts[i] = (ulong)Marshal.ReadInt64(cp, i * 8);
            }

            histogram = new HistogramCounts(
                BitConverter.Int64BitsToDouble(Marshal.ReadInt64(stats, 216)), BitConverter.Int64BitsToDouble(Marshal.ReadInt64(stats, 224)),
                counts, (ulong)Marshal.ReadInt64(stats, 248), (ulong)Marshal.ReadInt64(stats, 256));
        }

        var groups = new BulkSummary[(parts & 8) != 0 ? (int)Marshal.ReadInt64(stats, 264) : 0];
        IntPtr gp = Marshal.ReadIntPtr(stats, 272);
        for (int i = 0; i < groups.Length; i++)
        {
            groups[i] = ReadSummary(gp + (i * SummarySize));
        }

        return new BulkStats(summary, limits, histogram, groups) { Parts = parts };
    }
}
