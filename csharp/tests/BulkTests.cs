using System.Globalization;
using System.Reflection;

namespace RiceMath.Solar.Tests;

/// <summary>Replays the reference rows of tests/fixtures/values.tsv through the bulk call and the plain call.</summary>
public static class BulkTests
{
    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static double Number(string text) => text.ToLowerInvariant() switch
    {
        "nan" => double.NaN,
        "inf" or "+inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(text, CultureInfo.InvariantCulture),
    };

    private static MethodInfo? Plain(string name, int arity)
    {
        string method = string.Concat(name.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
        return typeof(Solar).GetMethods(BindingFlags.Public | BindingFlags.Static).FirstOrDefault(m =>
            m.Name == method && m.ReturnType == typeof(double) && m.GetParameters().Length == arity
            && m.GetParameters().All(p => p.ParameterType == typeof(double)));
    }

    /// <summary>Given the reference rows, when the bulk call runs, then good rows equal the plain call and bad rows have NaN and a code.</summary>
    public static void FixtureRows()
    {
        var rows = new Dictionary<(string, int), List<double[]>>();
        foreach (string line in File.ReadLines("tests/fixtures/values.tsv"))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] f = line.Split('\t');
            if (f[1] != "-")
            {
                continue;
            }

            int arity = 0;
            while (arity < 10 && f[2 + arity] != "-")
            {
                arity++;
            }

            var key = (f[0], arity);
            if (!rows.TryGetValue(key, out var list))
            {
                rows[key] = list = [];
            }

            list.Add(Enumerable.Range(0, arity).Select(i => Number(f[2 + i])).ToArray());
        }

        int replayed = 0, bad = 0;
        foreach (var ((name, arity), list) in rows)
        {
            var method = Plain(name, arity);
            if (method == null)
            {
                continue;
            }

            var cols = Enumerable.Range(0, arity).Select(i => list.Select(r => r[i]).ToArray()).ToArray();
            var output = new double[list.Count];
            var status = new int[list.Count];
            long before = Bulk.CallsMade;
            try
            {
                Bulk.Call(name, cols, output, status);
            }
            catch (ArgumentException)
            {
                continue; // not in the bulk table
            }

            Check(Bulk.CallsMade - before == 1, name + ": not one C call");
            for (int r = 0; r < list.Count; r++)
            {
                try
                {
                    double want = (double)method.Invoke(null, list[r].Select(v => (object)v).ToArray())!;
                    Check(status[r] == 0, name + " row " + r + ": status " + status[r]);
                    Check(BitConverter.DoubleToInt64Bits(output[r]) == BitConverter.DoubleToInt64Bits(want), name + " row " + r + " differs");
                }
                catch (TargetInvocationException e) when (e.InnerException is SolarException)
                {
                    Check(status[r] is 1 or 2, name + " row " + r + ": status " + status[r]);
                    Check(double.IsNaN(output[r]), name + " row " + r + ": bad row is not NaN");
                    bad++;
                }
            }

            replayed++;
        }

        Check(replayed >= 15, "only " + replayed + " functions replayed");
        Check(bad > 0, "the reference rows have no bad row");
        Console.WriteLine("bulk replay: " + replayed + " functions, " + bad + " bad rows");
    }

    /// <summary>Given a bad row, a column of 1000 rows and a constant input, when the call runs, then the rules of the Rust, C and Python bulk calls hold.</summary>
    public static void Shape()
    {
        var output = new double[3];
        var status = new[] { 9, 9, 9 };
        Bulk.Call("ross_temperature", [[800, -1, 400], [20], [45]], output, status);
        Check(status[0] == 0 && status[1] == 1 && status[2] == 0, "status " + string.Join(",", status));
        Check(double.IsNaN(output[1]) && output[2] == Solar.RossTemperature(400, 20, 45), "values");
        var ghi = Enumerable.Range(0, 1000).Select(r => 100.0 + (r % 900)).ToArray();
        var one = new double[1000];
        long before = Bulk.CallsMade;
        Bulk.Call("ross_temperature", [ghi, [20], [45]], one, new int[1000]);
        Check(Bulk.CallsMade - before == 1, "1000 rows are not one C call");
        var full = new double[1000];
        Bulk.Call("ross_temperature", [ghi, Enumerable.Repeat(20.0, 1000).ToArray(), Enumerable.Repeat(45.0, 1000).ToArray()], full, new int[1000]);
        Check(one.SequenceEqual(full), "a constant input differs from a full column");
        Check(Throws(() => Bulk.Call("nope", [], output, status)), "an unknown name did not throw");
        Check(Throws(() => Bulk.Call("ross_temperature", [[1], [1], [1]], output, new int[2])), "a bad status length did not throw");
    }

    /// <summary>Given a bad row, when the statistics are asked for with named parameters, then the named fields agree with the plain results; two parts merge to the joined rows; no statistics gives null.</summary>
    public static void Statistics()
    {
        double[] ghi = [800, -1, 400, 600];
        double[][] cols(int from, int to) => [ghi[from..to], [20], [45]];
        var good = new[] { 800.0, 400.0, 600.0 }.Select(g => Solar.RossTemperature(g, 20, 45)).ToArray();
        var output = new double[4];
        var status = new int[4];
        var hist = new HistogramOptions(0, 100, 4);
        var st = Bulk.Call("ross_temperature", cols(0, 4), output, status, summary: true, limits: [40.0], histogram: hist, groups: 2, groupIds: [0u, 1u, 0u, 1u])!;
        Check(st.Summary!.Count == 3 && st.Summary.Failed == 1, "count or failed");
        Check(Math.Abs(st.Summary.Mean - good.Average()) < 1e-12, "mean");
        Check(st.Summary.Min == good.Min() && st.Summary.Max == good.Max() && st.Summary.HasMin && st.Summary.HasMax, "min or max");
        Check(st.Limits[0].Below == (ulong)good.Count(v => v < 40) && st.Limits[0].Below + st.Limits[0].AtOrAbove == 3, "limit");
        Check(st.Histogram!.Counts.Aggregate(0UL, (a, b) => a + b) + st.Histogram.Below + st.Histogram.Above == 3, "histogram");
        Check(st.Groups[0].Count + st.Groups[1].Count == 3, "groups");
        Check(double.IsNaN(output[1]) && output[2] == Solar.RossTemperature(400, 20, 45), "values");

        BulkStats Part(int from, int to) =>
            Bulk.Call("ross_temperature", cols(from, to), new double[to - from], new int[to - from], summary: true, limits: [40.0], histogram: hist, firstRow: (ulong)from)!;
        var whole = Part(0, 4);
        var joined = Bulk.Merge(Part(0, 2), Part(2, 4));
        Check(joined.Summary!.Count == whole.Summary!.Count && joined.Summary.Failed == whole.Summary.Failed, "merged count");
        Check(Math.Abs(joined.Summary.Mean - whole.Summary.Mean) < 1e-12 && Math.Abs(joined.Summary.StdDev - whole.Summary.StdDev) < 1e-12, "merged mean");
        Check(joined.Summary.MinRow == whole.Summary.MinRow && joined.Summary.MaxRow == whole.Summary.MaxRow, "merged rows");
        Check(joined.Limits[0] == whole.Limits[0] && joined.Histogram!.Counts.SequenceEqual(whole.Histogram!.Counts), "merged limits or histogram");

        Check(Bulk.Call("ross_temperature", cols(0, 4), output, status, summary: false) is null, "no statistics is not null");
        Check(Throws(() => Bulk.Call("ross_temperature", cols(0, 4), output, status, groups: 2, groupIds: [0u])), "short groupIds did not throw");
    }

    private static bool Throws(Action action)
    {
        try
        {
            action();
            return false;
        }
        catch (ArgumentException)
        {
            return true;
        }
    }
}
