using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Solar;

[InlineArray(32)]
internal struct FieldBuffer
{
    private byte first;
}

[InlineArray(128)]
internal struct ReasonBuffer
{
    private byte first;
}

[StructLayout(LayoutKind.Sequential)]
internal struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public FieldBuffer Field;
    public ReasonBuffer Reason;
}
