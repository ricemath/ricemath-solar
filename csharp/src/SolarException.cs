using System.Text;

namespace RiceMath.Solar;

/// <summary>The kind of a failed calculation.</summary>
public enum SolarErrorKind
{
    /// <summary>An input is invalid.</summary>
    InvalidInput = 1,

    /// <summary>The inputs are valid but have no finite result.</summary>
    NoValue = 2,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The C library caught a panic.</summary>
    Panic = 4,

    /// <summary>The C library gave a failure that this binding does not know.</summary>
    UnknownError = 5,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    InvalidStdDev = 6,

    /// <summary>An uncertain output is not available; Reason says why.</summary>
    Unavailable = 7,

    /// <summary>The formula changes within 2 standard deviations and the output steps; no standard deviation is given.</summary>
    SeamJump = 8,
}

/// <summary>A failed calculation. It holds a copy of every field of the C error detail.</summary>
public sealed class SolarException : Exception
{
    internal SolarException(int status, in ErrorDetail detail)
        : base(Describe(status, in detail))
    {
        Kind = ToKind(status & 255);
        Position = status >= 256 ? (status >> 8) - 1 : -1;
        Set = detail.Set;
        Expected = detail.Expected;
        Found = detail.Found;
        Index = detail.Index;
        ExpectedValue = detail.ExpectedValue;
        FoundValue = detail.FoundValue;
        Field = Text(detail.Field);
        Reason = Text(detail.Reason);
    }

    internal SolarException(SolarErrorKind kind, string field, string reason)
        : base(kind + ": " + field + ": " + reason)
    {
        Kind = kind;
        Position = -1;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public SolarErrorKind Kind { get; }

    /// <summary>Gets the zero-based C argument position, or -1 when none is given.</summary>
    public int Position { get; }

    /// <summary>Gets the presence bits: 1 Expected, 2 Found, 4 Index, 8 ExpectedValue, 16 FoundValue.</summary>
    public uint Set { get; }

    /// <summary>Gets the expected count; meaningful when bit 1 of Set is on.</summary>
    public ulong Expected { get; }

    /// <summary>Gets the found count; meaningful when bit 2 of Set is on.</summary>
    public ulong Found { get; }

    /// <summary>Gets the index of the bad element; meaningful when bit 4 of Set is on.</summary>
    public ulong Index { get; }

    /// <summary>Gets the expected number; meaningful when bit 8 of Set is on.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the found number; meaningful when bit 16 of Set is on.</summary>
    public double FoundValue { get; }

    /// <summary>Gets the name of the input or field.</summary>
    public string Field { get; }

    /// <summary>Gets the reason of the failure.</summary>
    public string Reason { get; }

    internal static SolarErrorKind ToKind(int kind) =>
        kind is >= 1 and <= 5 ? (SolarErrorKind)kind : SolarErrorKind.UnknownError;

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Describe(int status, in ErrorDetail detail) =>
        ToKind(status & 255) + ": " + Text(detail.Field) + ": " + Text(detail.Reason);
}
