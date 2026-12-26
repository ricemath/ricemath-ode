using System;
using System.Runtime.InteropServices;

namespace RiceMath.Ode;

/// <summary>Options of an adaptive solve.</summary>
/// <param name="Rtol">Relative tolerance.</param>
/// <param name="Atol">Absolute tolerance.</param>
/// <param name="FirstStep">First step size; 0 lets the library choose.</param>
/// <param name="MaxStep">Largest step size.</param>
/// <param name="MaxSteps">Largest number of steps.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Options(double Rtol, double Atol, double FirstStep, double MaxStep, uint MaxSteps);

/// <summary>Result of a solve with an event function.</summary>
/// <param name="T">Time of the event.</param>
/// <param name="Found">True when the event happened.</param>
/// <param name="Stats">Counters of the solve.</param>
public readonly record struct Event(double T, bool Found, Stats Stats);

/// <summary>One accepted step.</summary>
/// <param name="T0">Start time.</param>
/// <param name="T1">End time.</param>
/// <param name="Y0">State at the start.</param>
/// <param name="Y1">State at the end.</param>
/// <param name="F0">Derivative at the start.</param>
/// <param name="F1">Derivative at the end.</param>
public readonly record struct Accepted(double T0, double T1, double[] Y0, double[] Y1, double[] F0, double[] F1);

/// <summary>Right-hand side: write dy for the state y at time t.</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <param name="dy">Derivative to write.</param>
public delegate void Rhs(double t, ReadOnlySpan<double> y, Span<double> dy);

/// <summary>Jacobian: write the row-major matrix dfdy and the vector dfdt.</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <param name="dfdy">Matrix to write, n*n entries.</param>
/// <param name="dfdt">Time derivative to write.</param>
public delegate void Jac(double t, ReadOnlySpan<double> y, Span<double> dfdy, Span<double> dfdt);

/// <summary>Jacobian of a stiff solver: write the row-major matrix dfdy (n*n entries; the band layout for the band solver).</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <param name="dfdy">Matrix to write.</param>
public delegate void Jacobian(double t, ReadOnlySpan<double> y, Span<double> dfdy);

/// <summary>Residual F(t, y, y') of an implicit equation: write F into out.</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <param name="yp">Derivative of the state.</param>
/// <param name="output">Residual to write.</param>
public delegate void Residual(double t, ReadOnlySpan<double> y, ReadOnlySpan<double> yp, Span<double> output);

/// <summary>Jacobian of an implicit equation: write dF/dy + c dF/dy' (row-major; the band layout for the band solver).</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <param name="yp">Derivative of the state.</param>
/// <param name="c">Weight of dF/dy'.</param>
/// <param name="output">Matrix to write.</param>
public delegate void DaeJacobian(double t, ReadOnlySpan<double> y, ReadOnlySpan<double> yp, double c, Span<double> output);

/// <summary>Called after each accepted Radau IIA step with the start state and the 3*n stage increments.</summary>
/// <param name="t0">Start time.</param>
/// <param name="t1">End time.</param>
/// <param name="y0">State at the start.</param>
/// <param name="z">Stage increments, 3*n values.</param>
public delegate void RadauObserver(double t0, double t1, ReadOnlySpan<double> y0, ReadOnlySpan<double> z);

/// <summary>Called after each accepted BDF step with the order and order+1 rows of n backward differences.</summary>
/// <param name="t0">Start time.</param>
/// <param name="t1">End time.</param>
/// <param name="order">Order used.</param>
/// <param name="d">Backward differences, order+1 rows of n values.</param>
public delegate void BdfObserver(double t0, double t1, int order, ReadOnlySpan<double> d);

/// <summary>Event function: the event is where it crosses zero.</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <returns>The value of the event function.</returns>
public delegate double EventFn(double t, ReadOnlySpan<double> y);

/// <summary>Called for each accepted step. Return true to stop the solve.</summary>
/// <param name="step">The accepted step.</param>
/// <returns>True to stop.</returns>
public delegate bool Observer(Accepted step);

[StructLayout(LayoutKind.Sequential)]
internal struct NativeEvent
{
    public double T;
    public int Found;
    public Stats Stats;
}

[StructLayout(LayoutKind.Sequential)]
internal readonly unsafe struct NativeAccepted
{
    public readonly double T0;
    public readonly double T1;
    public readonly double* Y0;
    public readonly double* Y1;
    public readonly double* F0;
    public readonly double* F1;
    public readonly nuint N;

    public NativeAccepted(double t0, double t1, double* y0, double* y1, double* f0, double* f1, nuint n)
    {
        T0 = t0;
        T1 = t1;
        Y0 = y0;
        Y1 = y1;
        F0 = f0;
        F1 = f1;
        N = n;
    }
}

internal sealed class State64
{
    internal Rhs? OnRhs;
    internal Jac? OnJac;
    internal EventFn? OnEvent;
    internal Observer? OnObserver;
    internal Jacobian? OnJacobian;
    internal RadauObserver? OnRadauObserver;
    internal BdfObserver? OnBdfObserver;
    internal Residual? OnResidual;
    internal DaeJacobian? OnDaeJacobian;
    internal Exception? Error;

    internal void Rethrow()
    {
        if (Error is not null)
        {
            System.Runtime.ExceptionServices.ExceptionDispatchInfo.Throw(Error);
        }
    }
}
