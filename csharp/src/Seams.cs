namespace RiceMath.Solar;

/// <summary>Runs a Propagate method for measured arguments and handles the seams of the formula.
/// A seam is a place where the formula changes. At run time the step s of the value across the seam and the
/// standard deviation of each side are calculated; u is the largest of them.</summary>
internal static class Seams
{
    internal delegate UncertainResult Propagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> corr);

    private const double Limit = 2.0;
    private const double Corner = 0.01;
    private static readonly double[] DeltaTYears = [-500, 500, 1600, 1700, 1800, 1860, 1900, 1920, 1941, 1961, 1986, 2005, 2050, 2150];

    // Seams that docs/uncertainty-scope.md reads from an input: the input name, its position and the places where
    // the formula changes. Seams of a derived quantity are not listed: the C function reports the limits of its inputs.
    private static readonly Dictionary<string, (string Input, int Index, double[] At)[]> Table = new()
    {
        ["HaurwitzGhi"] = [("zenith", 0, [90.0])],
        ["ErbsDiffuseFraction"] = [("clearnessIndex", 0, [0.22, 0.8])],
        ["OrgillHollandsDiffuseFraction"] = [("clearnessIndex", 0, [0.35, 0.75])],
        ["ClosureDni"] = [("zenith", 2, [90.0])],
        ["ClosureGhi"] = [("zenith", 2, [90.0])],
        ["ClosureDhi"] = [("zenith", 2, [90.0])],
        ["DeltaT"] = [("year", 0, DeltaTYears)],
        ["AshraeIam"] = [("aoi", 0, [90.0])],
        ["MartinRuizIam"] = [("aoi", 0, [90.0])],
        ["PhysicalIam"] = [("aoi", 0, [90.0])],
        ["SchlickIam"] = [("aoi", 0, [90.0])],
    };

    internal static UncertainResult Run(string name, Propagate method, params Measured[] args)
    {
        int n = args.Length;
        double[] v = new double[n];
        double[] u = new double[n];
        for (int i = 0; i < n; i++)
        {
            v[i] = args[i].Value;
            u[i] = args[i].StdDev;
        }

        UncertainResult nominal = method(v, u, default);
        var inputs = new List<int>();
        var probes = new List<double[]>();
        var names = new List<string>();
        foreach (var (input, index, at) in Table.GetValueOrDefault(name) ?? [])
        {
            var near = at.Where(t => Math.Abs(v[index] - t) <= Limit * u[index]).ToList();
            if (near.Count == 0)
            {
                continue;
            }

            // One probe point per region: just below the first seam, then just above each seam.
            double[] points = new double[near.Count + 1];
            for (int k = 0; k <= near.Count; k++)
            {
                double t = near[k == 0 ? 0 : k - 1];
                double eps = Math.Max(1.0, Math.Abs(t)) * 1e-9;
                points[k] = k == 0 ? t - eps : t + eps;
            }

            inputs.Add(index);
            probes.Add(points);
            names.Add(input);
        }

        if (inputs.Count == 0)
        {
            return nominal;
        }

        // Every combination of sides; never a mix of the slopes of different sides.
        int combos = probes.Aggregate(1, (acc, p) => acc * p.Length);
        double uMax = -1.0;
        double[] uGrad = [];
        double lo = double.PositiveInfinity;
        double hi = double.NegativeInfinity;
        for (int c = 0; c < combos; c++)
        {
            double[] w = (double[])v.Clone();
            int rest = c;
            for (int k = 0; k < inputs.Count; k++)
            {
                w[inputs[k]] = probes[k][rest % probes[k].Length];
                rest /= probes[k].Length;
            }

            UncertainResult side = method(w, u, default);
            lo = Math.Min(lo, side.Value);
            hi = Math.Max(hi, side.Value);
            if (side.StdDev > uMax)
            {
                uMax = side.StdDev;
                uGrad = [.. side.Gradient];
            }
        }

        double s = hi - lo;
        string list = string.Join(", ", names);
        if (!(s <= Corner * uMax))
        {
            // Every function here has one output, so no output is left: this is an error.
            throw new SolarException(SolarErrorKind.SeamJump, list,
                "the formula changes within 2 standard deviations of " + list + " and the output steps by " + s
                + " (more than 1 % of " + uMax + "); no standard deviation is given");
        }

        double scale = uMax > 0.0 ? (uMax + s) / uMax : 1.0;
        for (int i = 0; i < uGrad.Length; i++)
        {
            uGrad[i] *= scale;
        }

        string[] warnings = [.. nominal.Warnings, "near_limit: input " + list + " is within 2 standard deviations of a seam"];
        return new UncertainResult(nominal.Value, uMax + s, uGrad, warnings, null);
    }
}
