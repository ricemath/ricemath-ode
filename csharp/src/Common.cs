using System;

namespace RiceMath.Ode;

/// <summary>The integration method.</summary>
public enum Method
{
    /// <summary>Bogacki-Shampine 3(2).</summary>
    Bs23 = 0,

    /// <summary>Dormand-Prince 5(4).</summary>
    Dopri5 = 1,

    /// <summary>Fehlberg 4(5).</summary>
    Rkf45 = 2,

    /// <summary>Cash-Karp 5(4).</summary>
    CashKarp = 3,

    /// <summary>Classical Runge-Kutta 4.</summary>
    Rk4 = 4,

    /// <summary>Fixed-step euler method.</summary>
    Euler = 5,

    /// <summary>Fixed-step midpoint method.</summary>
    Midpoint = 6,

    /// <summary>Fixed-step heun method.</summary>
    Heun = 7,

    /// <summary>Fixed-step ralston method.</summary>
    Ralston = 8,

    /// <summary>Fixed-step ssprk3 method.</summary>
    Ssprk3 = 9,

    /// <summary>Fixed-step rk38 method.</summary>
    Rk38 = 10,
}

/// <summary>The kind of an error of the C library.</summary>
public enum OdeErrorKind
{
    /// <summary>Invalid input.</summary>
    InvalidInput = 1,

    /// <summary>Step size below time resolution.</summary>
    StepSizeTooSmall = 2,

    /// <summary>Step limit reached.</summary>
    TooManySteps = 3,

    /// <summary>Non-finite derivative.</summary>
    NonFiniteValue = 4,

    /// <summary>Singular matrix.</summary>
    SingularMatrix = 5,

    /// <summary>Null pointer or callback.</summary>
    NullPointer = 6,

    /// <summary>Caught Rust panic.</summary>
    Panic = 7,

    /// <summary>Unrecognized core error variant.</summary>
    UnknownError = 8,
}

/// <summary>Counters of one solve.</summary>
/// <param name="Steps">Steps tried.</param>
/// <param name="Accepted">Steps accepted.</param>
/// <param name="Rejected">Steps rejected.</param>
/// <param name="Evaluations">Right-hand side evaluations.</param>
/// <param name="Jacobians">Jacobian evaluations.</param>
public readonly record struct Stats(uint Steps, uint Accepted, uint Rejected, uint Evaluations, uint Jacobians);

internal static class Check
{
    internal static nuint Size(int value, string name)
    {
        if (value < 0)
        {
            throw new ArgumentOutOfRangeException(name, "must not be negative");
        }

        return (nuint)value;
    }

    internal static void AtLeast(int have, int need, string name)
    {
        if (have < need)
        {
            throw new ArgumentException($"{name} has {have} elements; {need} are needed", name);
        }
    }

    internal static void Accepted(int y0, int y1, int f0, int f1)
    {
        AtLeast(y1, y0, "Y1");
        AtLeast(f0, y0, "F0");
        AtLeast(f1, y0, "F1");
    }
}
