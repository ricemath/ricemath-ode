using System.Runtime.InteropServices;

namespace RiceMath.Ode;

/// <summary>Solvers for ordinary differential equations. Each method calls one function of the C library.</summary>
public static unsafe partial class Ode
{
    /// <summary>Returns the version text of the C library.</summary>
    /// <returns>The version.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;
}
