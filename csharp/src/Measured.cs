namespace RiceMath.Solar;

/// <summary>A value with a standard deviation.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation: finite and not negative. 0 is an exact value.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gets the standard deviation. A negative, infinite or NaN number throws SolarException.</summary>
    public double StdDev { get; } = Check(StdDev);

    /// <summary>Makes an exact value.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The value with standard deviation 0.</returns>
    public static Measured Exact(double x) => new(x, 0.0);

    private static double Check(double stdDev)
    {
        if (!double.IsFinite(stdDev) || stdDev < 0.0)
        {
            throw new SolarException(SolarErrorKind.InvalidStdDev, "std_dev", "std_dev must be finite and not negative, found " + stdDev.ToString("R", System.Globalization.CultureInfo.InvariantCulture));
        }

        return stdDev;
    }
}

/// <summary>One output of an uncertain call. Reading Value or StdDev of an output that is not available throws SolarException.</summary>
public sealed record UncertainResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string[] warnings;

    internal UncertainResult(double value, double stdDev, double[] gradient, string[] warnings, string? unavailableReason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = (double[])gradient.Clone();
        this.warnings = warnings;
        UnavailableReason = unavailableReason;
    }

    /// <summary>Gets the reason when the output is not available, otherwise null.</summary>
    public string? UnavailableReason { get; }

    /// <summary>Gets a value that tells whether Value and StdDev can be read.</summary>
    public bool IsAvailable => UnavailableReason is null;

    /// <summary>Gets the nominal output. The bits equal the plain result.</summary>
    public double Value => Need(value);

    /// <summary>Gets the output standard deviation.</summary>
    public double StdDev => Need(stdDev);

    /// <summary>Gets the derivative of the output with respect to each input, also for an exact input.</summary>
    public IReadOnlyList<double> Gradient => Array.AsReadOnly(gradient);

    /// <summary>Gets the near_limit warnings. Each names an input.</summary>
    public IReadOnlyList<string> Warnings => Array.AsReadOnly(warnings);

    /// <inheritdoc/>
    public override string ToString() => IsAvailable
        ? $"UncertainResult {{ Value = {value:R}, StdDev = {stdDev:R}, Warnings = [{string.Join("; ", warnings)}] }}"
        : $"UncertainResult {{ unavailable: {UnavailableReason}, Warnings = [{string.Join("; ", warnings)}] }}";

    private double Need(double x) =>
        UnavailableReason is null ? x : throw new SolarException(SolarErrorKind.Unavailable, string.Empty, UnavailableReason);
}
