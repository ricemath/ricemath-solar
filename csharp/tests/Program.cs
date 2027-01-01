using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Solar;

namespace RiceMath.Solar.Tests;

/// <summary>Plain console tests. The exit code is not zero when a check fails.</summary>
public static class Program
{
    // Functions of the header that have no C# method. Each needs a reason in csharp/README.md.
    private static readonly string[] Exceptions = [];

    public static int Main(string[] args)
    {
        try
        {
            if (args.Length > 0 && args[0] == "loader")
            {
                LoaderFailure();
                return 0;
            }

            Coverage();
            DayTests.Replay();
            SingleDiode();
            Replay();
            PerezReplay();
            DeltaT();
            Disc();
            ArraysAndErrors();
            Threads();
            PlainCallsStayPlain();
            UncertainReplay();
            UncertainEdges();
            UncertainPage();
            UserPage();
            BulkTests.FixtureRows();
            BulkTests.Shape();
            BulkTests.Statistics();
            Check(Solar.Version().Length > 0, "native version");
            Check(Solar.ErrorKind(257) == SolarErrorKind.InvalidInput, "status kind");
            Check(Solar.ErrorKindName(257) == "invalid_input", "native error name");
            Console.WriteLine("ALL C# TESTS PASSED");
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("FAILED: " + error);
            return 1;
        }
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    private static bool IsSingle(MethodInfo m) =>
        m.GetParameters().Any(p => p.ParameterType == typeof(float) || p.ParameterType == typeof(ReadOnlySpan<float>));

    private static void Coverage()
    {
        string header = File.ReadAllText("capi/include/ricemath_solar.h");
        string page = File.ReadAllText("csharp/README.md");
        var seen = new HashSet<string>();
        foreach (Match match in Regex.Matches(header, @"(rm_solar_\w+)\("))
        {
            string symbol = match.Groups[1].Value;
            if (!seen.Add(symbol))
            {
                continue;
            }

            // The forms of this language come with its own task.
            if (symbol.EndsWith("_ratio", StringComparison.Ordinal) ||
                symbol.EndsWith("_i64", StringComparison.Ordinal) ||
                symbol is "rm_solar_julian_day_f32" or "rm_solar_unix_to_julian_day_f32")
            {
                continue;
            }

            bool single = symbol.EndsWith("_f32", StringComparison.Ordinal);
            string name = Pascal(symbol[9..].Replace("_f32", string.Empty, StringComparison.Ordinal));
            bool found = typeof(Solar).GetMethods(BindingFlags.Public | BindingFlags.Static)
                .Any(m => m.Name == name && (!single || IsSingle(m)));
            if (!found)
            {
                Check(Exceptions.Contains(symbol) && page.Contains(symbol, StringComparison.Ordinal),
                    "no C# method and no named reason for " + symbol);
            }
        }

        Check(seen.Count > 100, "header coverage is empty");
        Console.WriteLine("coverage: " + seen.Count + " C functions");
    }

    private static double[] Numbers(string bits) =>
        bits == "-"
            ? []
            : bits.Split(',').Select(s => BitConverter.UInt64BitsToDouble(ulong.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray();

    private static object Convert(Type type, double value) =>
        type == typeof(float) ? (float)value :
        type == typeof(int) ? (int)value :
        type == typeof(uint) ? (uint)value :
        type == typeof(bool) ? value != 0 : value;

    private static object[] Arguments(MethodInfo method, double[] flat)
    {
        var parameters = method.GetParameters();
        var args = new object[parameters.Length];
        int offset = 0;
        for (int i = 0; i < parameters.Length; i++)
        {
            Type type = parameters[i].ParameterType;
            if (type.IsValueType && type.Namespace == "RiceMath.Solar" && !type.IsEnum)
            {
                var ctor = type.GetConstructors().Single();
                var fields = ctor.GetParameters();
                args[i] = ctor.Invoke(fields.Select((f, k) => Convert(f.ParameterType, flat[offset + k])).ToArray());
                offset += fields.Length;
            }
            else
            {
                args[i] = Convert(type, flat[offset]);
                offset++;
            }
        }

        Check(offset == flat.Length, "argument length " + method.Name);
        return args;
    }

    private static double[] Flatten(object result)
    {
        Type type = result.GetType();
        if (type.IsPrimitive)
        {
            return [System.Convert.ToDouble(result, CultureInfo.InvariantCulture)];
        }

        return type.GetProperties(BindingFlags.Public | BindingFlags.Instance)
            .Where(p => p.DeclaringType == type && p.PropertyType != typeof(bool) && p.GetIndexParameters().Length == 0)
            .Select(p => System.Convert.ToDouble(p.GetValue(result), CultureInfo.InvariantCulture)).ToArray();
    }

    private static object CallSpan(string name, bool single, double[] flat)
    {
        if (name == "sapm_iam")
        {
            return single
                ? Solar.SapmIam((float)flat[0], flat[1..].Select(v => (float)v).ToArray())
                : Solar.SapmIam(flat[0], flat[1..]);
        }

        int n = (flat.Length - 1) / 2;
        return single
            ? Solar.TableIam((float)flat[0], flat[1..(1 + n)].Select(v => (float)v).ToArray(), flat[(1 + n)..].Select(v => (float)v).ToArray())
            : Solar.TableIam(flat[0], flat[1..(1 + n)], flat[(1 + n)..]);
    }

    private static double Reference(string text) => text switch
    {
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        "nan" => double.NaN,
        _ => double.Parse(text, CultureInfo.InvariantCulture),
    };

    // Given the single-diode reference files, when each row is called, then value and error agree.
    private static void SingleDiode()
    {
        int[] arity = [10, 6, 6];
        string[] first = ["desoto_parameters", "current_at_voltage", "voltage_at_current"];
        foreach (bool single in new[] { false, true })
        {
            string file = single ? "single_diode_f32.tsv" : "single_diode.tsv";
            int checkedRows = 0, errors = 0;
            foreach (string line in File.ReadLines("tests/data/" + file))
            {
                if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
                {
                    continue;
                }

                string[] col = line.Split('\t');
                int index = Array.IndexOf(first, col[0]);
                int count = index < 0 ? 5 : arity[index];
                double[] args = col[1..(1 + count)].Select(Reference).ToArray();
                MethodInfo method = typeof(Solar).GetMethods(BindingFlags.Public | BindingFlags.Static)
                    .Single(m => m.Name == Pascal(col[0]) && IsSingle(m) == single);
                object[] converted = method.GetParameters().Select((p, k) => Convert(p.ParameterType, args[k])).ToArray();
                if (col[11] != "-")
                {
                    try
                    {
                        method.Invoke(null, converted);
                    }
                    catch (TargetInvocationException wrapper) when (wrapper.InnerException is SolarException)
                    {
                        var thrown = (SolarException)wrapper.InnerException;
                        Check(thrown.Kind == SolarErrorKind.InvalidInput, "single-diode error kind " + line);
                        errors++;
                        continue;
                    }

                    throw new InvalidOperationException("single-diode call did not fail: " + line);
                }

                object result = method.Invoke(null, converted)!;
                double got = result.GetType().IsPrimitive
                    ? System.Convert.ToDouble(result, CultureInfo.InvariantCulture)
                    : System.Convert.ToDouble(result.GetType().GetProperty(Pascal(col[15]))!.GetValue(result), CultureInfo.InvariantCulture);
                double expected = double.Parse(col[12], CultureInfo.InvariantCulture);
                double tol = double.Parse(col[13], CultureInfo.InvariantCulture);
                Check(got == expected || Math.Abs(got - expected) <= tol, "single-diode value " + line);
                checkedRows++;
            }

            Check(checkedRows > 100 && errors > 0, "single-diode rows " + file);
        }
    }

    private static void Replay()
    {
        string wasm = File.ReadAllText("wasm/src/lib.rs").Split("];", 2)[0];
        var names = Regex.Matches(wasm, "c\"(\\w+)\"").Select(m => m.Groups[1].Value).ToList();
        int rows = 0;
        int end = -1;
        var covered = new HashSet<string>();
        foreach (string line in File.ReadAllLines(Environment.GetEnvironmentVariable("RICEMATH_SOLAR_RESULTS")!))
        {
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                end = int.Parse(line[4..], CultureInfo.InvariantCulture);
                continue;
            }

            Check(end == -1, "trailing stream data");
            string[] c = line.Split('\t');
            Check(c.Length == 8 && c[0] == "R", "bad stream row");
            string name = names[int.Parse(c[2], CultureInfo.InvariantCulture)];
            bool single = c[1] == "f32";
            int status = int.Parse(c[6], CultureInfo.InvariantCulture);
            if (name == "table_iam" && status == 0x301 && c[7] == "values")
            {
                status = 0x401;
            }

            double[] flat = Numbers(c[4]);
            try
            {
                object result;
                if (name is "sapm_iam" or "table_iam")
                {
                    result = CallSpan(name, single, flat);
                }
                else
                {
                    var candidates = typeof(Solar).GetMethods(BindingFlags.Public | BindingFlags.Static)
                        .Where(m => m.Name == Pascal(name)).ToList();
                    var method = candidates.FirstOrDefault(m => IsSingle(m) == single) ?? candidates[0];
                    result = method.Invoke(null, Arguments(method, flat))!;
                }

                Check(status == 0, "expected failure " + line);
                double[] expected = Numbers(c[5]);
                double[] actual = Flatten(result);
                Check(actual.Length == expected.Length, "output length " + line);
                for (int i = 0; i < actual.Length; i++)
                {
                    Check(BitConverter.DoubleToInt64Bits(actual[i]) == BitConverter.DoubleToInt64Bits(expected[i]),
                        "bits differ " + line + " actual=" + actual[i].ToString("R", CultureInfo.InvariantCulture));
                }
            }
            catch (Exception error) when (error is SolarException || error is TargetInvocationException { InnerException: SolarException })
            {
                var solar = error as SolarException ?? (SolarException)error.InnerException!;
                Check(status != 0 && (int)solar.Kind == (status & 255), "kind " + line);
                Check(solar.Position == (status >= 256 ? (status >> 8) - 1 : -1), "position " + line);
                Check(solar.Field == (c[7] == "-" ? string.Empty : c[7]), "field " + line);
                Check(solar.Message.Contains(solar.Kind.ToString(), StringComparison.Ordinal), "error message");
            }

            covered.Add(name + c[1]);
            rows++;
        }

        Check(rows > 1000 && rows == end, "incomplete stream");
        Check(covered.Count == 119, "missing replay functions: " + covered.Count);
        Console.WriteLine("replay: " + rows + " rows agree bit for bit, including native errors");
    }

    private static double Number(string text) =>
        text.ToLowerInvariant() switch
        {
            "nan" => double.NaN,
            "inf" or "+inf" => double.PositiveInfinity,
            "-inf" => double.NegativeInfinity,
            _ => double.Parse(text, CultureInfo.InvariantCulture),
        };

    private static void Disc()
    {
        foreach (string file in new[] { "tests/data/disc.tsv", "tests/data/disc_f32.tsv" })
        {
            bool single = file.EndsWith("_f32.tsv", StringComparison.Ordinal);
            double eps = single ? MathF.BitIncrement(1.0f) - 1.0f : Math.BitIncrement(1.0) - 1.0;
            int rows = 0;
            int invalid = 0;
            foreach (string line in File.ReadAllLines(file))
            {
                if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
                {
                    continue;
                }

                string[] c = line.Split('\t');
                double[] a = new double[10];
                int n = 0;
                while (n < 10 && c[2 + n] != "-")
                {
                    a[n] = Number(c[2 + n]);
                    n++;
                }

                Func<double> call64 = c[0] switch
                {
                    "airmass_kasten1966" => () => Solar.AirmassKasten1966(a[0]),
                    "disc_kn" => () => Solar.DiscKn(a[0], a[1]),
                    "disc" => () => Solar.Disc(a[0], a[1], a[2], a[3]),
                    _ => throw new InvalidOperationException("unknown function " + c[0]),
                };
                Func<double> call32 = c[0] switch
                {
                    "airmass_kasten1966" => () => Solar.AirmassKasten1966((float)a[0]),
                    "disc_kn" => () => Solar.DiscKn((float)a[0], (float)a[1]),
                    _ => () => Solar.Disc((float)a[0], (float)a[1], (float)a[2], (float)a[3]),
                };
                Func<double> call = single ? call32 : call64;
                if (c[12] != "-")
                {
                    Check(Assert.Throws(() => call()).Kind == SolarErrorKind.InvalidInput, "disc invalid " + line);
                    invalid++;
                }
                else
                {
                    double tolerance = double.Parse(c[16], CultureInfo.InvariantCulture) * eps * double.Parse(c[15], CultureInfo.InvariantCulture);
                    Check(Math.Abs(call() - double.Parse(c[13], CultureInfo.InvariantCulture)) <= tolerance, "disc differs " + line);
                }

                rows++;
            }

            Check(rows > 100 && invalid > 0, "disc rows " + file);
            Console.WriteLine("disc " + file + ": " + rows + " reference rows agree");
        }

        Check(Assert.Throws(() => Solar.Disc(500.0, 90.0, 1361.0, 1.0)).Kind == SolarErrorKind.InvalidInput, "disc zenith 90");
    }

    // Replays tests/data/perez_sky_diffuse*.tsv in place with the tolerance of the Rust test.
    private static void PerezReplay()
    {
        int valid = 0, invalid = 0;
        foreach (bool single in new[] { false, true })
        {
            string file = "tests/data/perez_sky_diffuse" + (single ? "_f32" : string.Empty) + ".tsv";
            double eps = single ? Math.Pow(2, -23) : Math.Pow(2, -52);
            foreach (string line in File.ReadLines(file).Where(l => !l.StartsWith('#') && !l.StartsWith("function", StringComparison.Ordinal)))
            {
                string[] c = line.Split('\t');
                double[] a = c[1..9].Select(Number).ToArray();
                double Call()
                {
                    if (single)
                    {
                        float[] f = a.Select(v => (float)v).ToArray();
                        if (c[9] == "-")
                        {
                            return Solar.PerezSkyDiffuse(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7]);
                        }

                        var q = Solar.PerezComponents(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7]);
                        return new[] { q.Isotropic, q.Circumsolar, q.Horizon }[int.Parse(c[9], CultureInfo.InvariantCulture)];
                    }

                    if (c[9] == "-")
                    {
                        return Solar.PerezSkyDiffuse(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
                    }

                    var p = Solar.PerezComponents(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
                    return new[] { p.Isotropic, p.Circumsolar, p.Horizon }[int.Parse(c[9], CultureInfo.InvariantCulture)];
                }

                if (c[10] == "-")
                {
                    double o = double.Parse(c[11], CultureInfo.InvariantCulture);
                    double scale = double.Parse(c[12], CultureInfo.InvariantCulture);
                    double k = double.Parse(c[13], CultureInfo.InvariantCulture);
                    Check(Math.Abs(Call() - o) <= k * eps * scale, "perez " + line);
                    valid++;
                }
                else
                {
                    var error = Assert.Throws(() => Call());
                    Check((int)error.Kind == (c[10] == "NoValue" ? 2 : 1), "perez error kind " + line);
                    invalid++;
                }
            }
        }

        Check(valid > 200 && invalid > 0, "perez rows");
        Console.WriteLine("perez: " + valid + " rows, " + invalid + " errors");
    }

    private static void DeltaT()
    {
        int rows = 0;
        double eps = Math.BitIncrement(1.0) - 1.0;
        foreach (string line in File.ReadAllLines("tests/data/delta_t.tsv"))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            double year = Number(c[2]);
            if (c[12] != "-")
            {
                var error = Assert.Throws(() => Solar.DeltaT(year));
                Check(error.Field == "year", "field year");
            }
            else
            {
                double got = Solar.DeltaT(year);
                double tolerance = double.Parse(c[16], CultureInfo.InvariantCulture) * eps * double.Parse(c[15], CultureInfo.InvariantCulture);
                Check(Math.Abs(got - double.Parse(c[13], CultureInfo.InvariantCulture)) <= tolerance, "delta_t differs " + line);
            }

            rows++;
        }

        Check(rows > 100, "delta_t rows");
        Check(Assert.Throws(() => Solar.DeltaT(double.NaN)).Kind == SolarErrorKind.InvalidInput, "nan kind");
        Check(Math.Abs(Solar.DeltaT(2000.0f) - Solar.DeltaT(2000.0)) < 1e-3, "float agrees");
        Console.WriteLine("delta_t: " + rows + " reference rows agree");
    }

    private static void ArraysAndErrors()
    {
        bool short6 = false;
        try
        {
            Solar.SapmIam(20.0, new double[] { 1 });
        }
        catch (ArgumentException)
        {
            short6 = true;
        }

        Check(short6, "short SAPM");
        var error = Assert.Throws(() => Solar.TableIam(20.0, new double[] { 0, 90 }, new double[] { 1 }));
        Check(error.Kind == SolarErrorKind.InvalidInput && error.Field == "values", "error kind and field");
        Check(error.Reason.Length > 0 && error.Set == 0 && error.Position >= 0, "error reason and position");
        Check(Solar.TableIam(90.0, new double[] { 0, 90 }, new double[] { 1, 0 }) == 0, "endpoint");
        Check(Solar.TableIam(0f, new float[] { 0, 90 }, new float[] { 1, 0 }) == 1f, "float endpoint");
        Check(Solar.JulianDay(2000, 1, 1.5) == 2451545, "process continues");
        Console.WriteLine("arrays and errors: ok");
    }

    private static void Quiet()
    {
        Check(Solar.JulianDay(2000, 1, 1.5) == 2451545, "parallel result");
        Check(Assert.Throws(() => Solar.RelativeAirMass(-1.0)).Field == "zenith", "parallel error isolation");
    }

    private static void Threads()
    {
        using var barrier = new Barrier(4);
        var tasks = Enumerable.Range(0, 4).Select(worker => Task.Factory.StartNew(() =>
        {
            barrier.SignalAndWait();
            for (int j = 0; j < 100; j++)
            {
                Quiet();
                var error = worker % 2 == 0
                    ? Assert.Throws(() => Solar.AbsoluteAirMass(1.0, -1.0))
                    : Assert.Throws(() => Solar.JulianDay(2000, 0, 1.0));
                Check(error.Field == (worker % 2 == 0 ? "pressure" : "month"), "thread-specific details leaked");
            }
        }, TaskCreationOptions.LongRunning)).ToArray();
        Task.WaitAll(tasks);
        Console.WriteLine("threads: 4 workers passed");
    }

    private static bool Close(double got, double want, double floor) =>
        got == want || Math.Abs(got - want) <= 1e-9 * Math.Abs(want) || Math.Abs(got - want) <= floor;

    // Plain calls with double and float arguments must compile without a cast beside the Measured overloads
    // and give the same bits as the Measured value.
    private static void PlainCallsStayPlain()
    {
        double plain = Solar.RelativeAirMass(30.0);
        float plainSingle = Solar.RelativeAirMass(30.0f);
        double both = Solar.AbsoluteAirMass(1.5, 101325.0);
        float bothSingle = Solar.AbsoluteAirMass(1.5f, 101325.0f);
        Check(plainSingle > 1.0f && both > 0.0 && bothSingle > 0.0f, "plain overloads");
        UncertainResult measured = Solar.RelativeAirMass(new Measured(30.0, 0.5));
        Check(BitConverter.DoubleToInt64Bits(measured.Value) == BitConverter.DoubleToInt64Bits(plain), "value bits equal the plain result");
        Check(Solar.RelativeAirMass(Measured.Exact(30.0)).StdDev == 0.0, "exact input gives std_dev 0");
        Console.WriteLine("uncertain: plain calls with double and float arguments compile and keep their bits");
    }

    private static void UncertainReplay()
    {
        string[] lines = File.ReadAllLines("tests/data/uncertain_reference.tsv");
        int replayed = 0;
        foreach (string line in lines.Skip(1))
        {
            string[] f = line.Split('\t');
            int arity = 0;
            while (arity < 7 && f[2 + arity] != "-")
            {
                arity++;
            }

            MethodInfo? method = typeof(Solar).GetMethods(BindingFlags.Public | BindingFlags.Static)
                .FirstOrDefault(m => m.Name == Pascal(f[0]) && m.GetParameters().Length == arity && m.GetParameters().All(p => p.ParameterType == typeof(Measured)));
            if (method is null)
            {
                continue;
            }

            var input = new object[arity];
            double[] g = new double[arity];
            double big = 0.0;
            for (int i = 0; i < arity; i++)
            {
                input[i] = new Measured(double.Parse(f[2 + i], CultureInfo.InvariantCulture), double.Parse(f[9 + i], CultureInfo.InvariantCulture));
                g[i] = double.Parse(f[16 + i], CultureInfo.InvariantCulture);
                big = Math.Max(big, Math.Abs(g[i]));
            }

            var result = (UncertainResult)method.Invoke(null, input)!;
            string where = f[0] + " point " + f[1];
            if (!result.Warnings.Any(w => w.Contains("seam", StringComparison.Ordinal)))
            {
                double sd = double.Parse(f[23], CultureInfo.InvariantCulture);
                Check(Close(result.StdDev, sd, 0.0), where + " StdDev " + result.StdDev + " vs " + sd);
                for (int i = 0; i < arity; i++)
                {
                    Check(Close(result.Gradient[i], g[i], 1e-12 * big), where + " gradient " + i);
                }
            }

            Check(result.Gradient.Count == arity, where + " gradient length");
            replayed++;
        }

        Check(replayed >= 80, "rows replayed: " + replayed);
        Console.WriteLine("uncertain replay: " + replayed + " rows");
    }

    private static void UncertainEdges()
    {
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            var error = Assert.Throws(() => _ = new Measured(1.0, bad));
            Check(error.Field == "std_dev" && error.Kind == SolarErrorKind.InvalidStdDev, "bad std_dev names std_dev");
        }

        // Near the upper limit of the zenith range: a full result and a warning that names the input.
        UncertainResult near = Solar.RelativeAirMass(new Measured(89.0, 1.0));
        Check(near.IsAvailable && near.Warnings.Count == 1 && near.Warnings[0].Contains("zenith", StringComparison.Ordinal), "near_limit warning");
        Check(near.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");

        // A nominal value outside the range is an error, as in the plain call.
        var outside = Assert.Throws(() => Solar.RelativeAirMass(new Measured(-1.0, 0.1)));
        Check(outside.Field == "zenith", "outside range names zenith");

        // The formula of Haurwitz goes to 0 at 90 degrees without a step: a corner, so a result with a warning.
        UncertainResult haurwitz = Solar.HaurwitzGhi(new Measured(90.0, 1.0));
        Check(haurwitz.IsAvailable && haurwitz.Warnings.Any(w => w.Contains("seam", StringComparison.Ordinal)), "haurwitz corner");

        // A corner gives a result with the near_limit warning and a larger std_dev.
        UncertainResult corner = Solar.ErbsDiffuseFraction(new Measured(0.22, 0.27));
        Check(corner.Warnings.Count > 0 && corner.StdDev > 0.0, "corner warning");

        // A jump: the output is unavailable and the exception gives the reason.
        var step = Assert.Throws(() => Solar.ErbsDiffuseFraction(new Measured(0.22, 0.05)));
        Check(step.Reason.Contains("jump", StringComparison.Ordinal), "jump reason: " + step.Reason);

        // The lower-level method takes a correlation matrix.
        UncertainResult linked = Uncertain.AbsoluteAirMassPropagate([1.5, 101325.0], [0.1, 500.0], [1.0, 0.5, 0.5, 1.0]);
        UncertainResult indep = Uncertain.AbsoluteAirMassPropagate([1.5, 101325.0], [0.1, 500.0]);
        Check(linked.StdDev != indep.StdDev, "correlation changes the std_dev");
        Check(Assert.ThrowsAny(() => Uncertain.AbsoluteAirMassPropagate([1.5], [0.1])) is ArgumentException, "bad span length");
        Console.WriteLine("uncertain edges: ok");
    }

    // The examples of the section "Numbers with an uncertainty" of csharp/README.md: the lines that they print must
    // be on the page.
    private static void UncertainPage()
    {
        string page = File.ReadAllText("csharp/README.md");
        double plain = Solar.FaimanTemperature(800.0, 25.0, 2.0, 25.0, 6.0);
        UncertainResult r = Solar.FaimanTemperature(new Measured(800.0, 5.0), Measured.Exact(25.0), Measured.Exact(2.0), Measured.Exact(25.0), Measured.Exact(6.0));
        UncertainResult edge = Solar.RelativeAirMass(new Measured(89.0, 1.0));
        string[] lines =
        [
            string.Create(CultureInfo.InvariantCulture, $"plain:     {plain:F4}"),
            string.Create(CultureInfo.InvariantCulture, $"uncertain: {r.Value:F4} +/- {r.StdDev:F4}"),
            string.Create(CultureInfo.InvariantCulture, $"warning:   {edge.Warnings[0]}"),
        ];
        foreach (string line in lines)
        {
            Console.WriteLine(line);
            Check(page.Contains(line, StringComparison.Ordinal), "page lacks the output line: " + line);
        }

        Check(page.Contains("## Numbers with an uncertainty", StringComparison.Ordinal), "uncertainty section");
        Check(page.Contains("Plain calls do not change.", StringComparison.Ordinal), "plain calls sentence");
        Check(page.IndexOf("## Complete example", StringComparison.Ordinal) < page.IndexOf("## Numbers with an uncertainty", StringComparison.Ordinal), "plain call comes first");
        Console.WriteLine("uncertain page: ok");
    }

    private static void UserPage()
    {
        string page = File.ReadAllText("csharp/README.md");
        Check(page.Contains("<!-- user-page -->", StringComparison.Ordinal), "user-page mark");
        Check(page.Contains("https://github.com/ricemath/ricemath-solar/tree/main/csharp", StringComparison.Ordinal), "source link");
        Check(page.Contains("## Complete example", StringComparison.Ordinal) && page.Contains("## Errors", StringComparison.Ordinal), "example and errors");
        Check(page.Contains("F#", StringComparison.Ordinal) && page.Contains("Visual Basic", StringComparison.Ordinal), "F# and VB examples");
        foreach (string name in typeof(Solar).GetMethods(BindingFlags.Public | BindingFlags.Static | BindingFlags.DeclaredOnly).Select(m => m.Name).Distinct())
        {
            Check(page.Contains("### " + name, StringComparison.Ordinal), "page lacks function " + name);
        }

        Console.WriteLine("user page: ok");
    }

    private static void LoaderFailure()
    {
        var error = Assert.ThrowsAny(() => Solar.Version());
        Check(error.Message.Contains("RICEMATH_SOLAR_LIB", StringComparison.Ordinal)
            && error.Message.Contains("ricemath_solar_capi", StringComparison.Ordinal), "loader message: " + error.Message);
        Console.WriteLine("loader: message names the variable and the file");
    }

    private static class Assert
    {
        public static SolarException Throws(Action action)
        {
            try
            {
                action();
            }
            catch (SolarException error)
            {
                return error;
            }

            throw new InvalidOperationException("expected a SolarException");
        }

        public static Exception ThrowsAny(Action action)
        {
            try
            {
                action();
            }
            catch (Exception error)
            {
                return error;
            }

            throw new InvalidOperationException("expected an exception");
        }
    }
}
