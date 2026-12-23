using System;
using System.Runtime.InteropServices;

namespace RiceMath.Ode;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

/// <summary>The C library rejected a call. The fields are those of the C error detail.</summary>
public sealed class OdeException : Exception
{
    private OdeException(string message)
        : base(message)
    {
    }

    /// <summary>Gets the kind of the error.</summary>
    public OdeErrorKind Kind { get; private init; }

    /// <summary>Gets the index (from 0) of the argument at fault, when the library names one.</summary>
    public int? ArgumentIndex { get; private init; }

    /// <summary>Gets the expected count, when present.</summary>
    public ulong? Expected { get; private init; }

    /// <summary>Gets the found count, when present.</summary>
    public ulong? Found { get; private init; }

    /// <summary>Gets the index, when present.</summary>
    public ulong? Index { get; private init; }

    /// <summary>Gets the expected value, when present.</summary>
    public double? ExpectedValue { get; private init; }

    /// <summary>Gets the found value, when present.</summary>
    public double? FoundValue { get; private init; }

    /// <summary>Gets the name of the field at fault; empty when the library gives none.</summary>
    public string Field { get; private init; } = string.Empty;

    /// <summary>Gets the reason text of the library.</summary>
    public string Reason { get; private init; } = string.Empty;

    internal static unsafe OdeException Create(int status, Detail detail)
    {
        var raw = detail.Code != 0 ? detail.Code : status;
        var k = raw & 255;
        var kind = k is >= 1 and <= 8 ? (OdeErrorKind)k : OdeErrorKind.UnknownError;
        var arg = raw >> 8;
        var field = Marshal.PtrToStringUTF8((nint)detail.Field) ?? string.Empty;
        var reason = Marshal.PtrToStringUTF8((nint)detail.Reason) ?? string.Empty;
        var text = reason.Length > 0 ? $"{kind}: {reason}" : kind.ToString();
        if (field.Length > 0)
        {
            text += $" (field {field})";
        }

        return new OdeException(text)
        {
            Kind = kind,
            ArgumentIndex = arg > 0 ? arg - 1 : null,
            Expected = (detail.Set & 1) != 0 ? detail.Expected : null,
            Found = (detail.Set & 2) != 0 ? detail.Found : null,
            Index = (detail.Set & 4) != 0 ? detail.Index : null,
            ExpectedValue = (detail.Set & 8) != 0 ? detail.ExpectedValue : null,
            FoundValue = (detail.Set & 16) != 0 ? detail.FoundValue : null,
            Field = field,
            Reason = reason,
        };
    }
}
