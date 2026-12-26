using System;
using System.Runtime.InteropServices;

namespace RiceMath.Ode;

/// <summary>OptionsF32 of an adaptive solve.</summary>
/// <param name="Rtol">Relative tolerance.</param>
/// <param name="Atol">Absolute tolerance.</param>
/// <param name="FirstStep">First step size; 0 lets the library choose.</param>
/// <param name="MaxStep">Largest step size.</param>
/// <param name="MaxSteps">Largest number of steps.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct OptionsF32(float Rtol, float Atol, float FirstStep, float MaxStep, uint MaxSteps);

/// <summary>Result of a solve with an event function.</summary>
/// <param name="T">Time of the event.</param>
/// <param name="Found">True when the event happened.</param>
/// <param name="Stats">Counters of the solve.</param>
public readonly record struct EventF32(float T, bool Found, Stats Stats);

/// <summary>One accepted step.</summary>
/// <param name="T0">Start time.</param>
/// <param name="T1">End time.</param>
/// <param name="Y0">State at the start.</param>
/// <param name="Y1">State at the end.</param>
/// <param name="F0">Derivative at the start.</param>
/// <param name="F1">Derivative at the end.</param>
public readonly record struct AcceptedF32(float T0, float T1, float[] Y0, float[] Y1, float[] F0, float[] F1);

/// <summary>Right-hand side: write dy for the state y at time t.</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <param name="dy">Derivative to write.</param>
public delegate void RhsF32(float t, ReadOnlySpan<float> y, Span<float> dy);

/// <summary>Jacobian: write the row-major matrix dfdy and the vector dfdt.</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <param name="dfdy">Matrix to write, n*n entries.</param>
/// <param name="dfdt">Time derivative to write.</param>
public delegate void JacF32(float t, ReadOnlySpan<float> y, Span<float> dfdy, Span<float> dfdt);

/// <summary>Jacobian of a stiff solver: write the row-major matrix dfdy (n*n entries; the band layout for the band solver).</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <param name="dfdy">Matrix to write.</param>
public delegate void JacobianF32(float t, ReadOnlySpan<float> y, Span<float> dfdy);

/// <summary>Residual F(t, y, y') of an implicit equation: write F into out.</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <param name="yp">Derivative of the state.</param>
/// <param name="output">Residual to write.</param>
public delegate void ResidualF32(float t, ReadOnlySpan<float> y, ReadOnlySpan<float> yp, Span<float> output);

/// <summary>Jacobian of an implicit equation: write dF/dy + c dF/dy' (row-major; the band layout for the band solver).</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <param name="yp">Derivative of the state.</param>
/// <param name="c">Weight of dF/dy'.</param>
/// <param name="output">Matrix to write.</param>
public delegate void DaeJacobianF32(float t, ReadOnlySpan<float> y, ReadOnlySpan<float> yp, float c, Span<float> output);

/// <summary>Called after each accepted Radau IIA step with the start state and the 3*n stage increments.</summary>
/// <param name="t0">Start time.</param>
/// <param name="t1">End time.</param>
/// <param name="y0">State at the start.</param>
/// <param name="z">Stage increments, 3*n values.</param>
public delegate void RadauObserverF32(float t0, float t1, ReadOnlySpan<float> y0, ReadOnlySpan<float> z);

/// <summary>Called after each accepted BDF step with the order and order+1 rows of n backward differences.</summary>
/// <param name="t0">Start time.</param>
/// <param name="t1">End time.</param>
/// <param name="order">Order used.</param>
/// <param name="d">Backward differences, order+1 rows of n values.</param>
public delegate void BdfObserverF32(float t0, float t1, int order, ReadOnlySpan<float> d);

/// <summary>EventF32 function: the event is where it crosses zero.</summary>
/// <param name="t">Time.</param>
/// <param name="y">State.</param>
/// <returns>The value of the event function.</returns>
public delegate float EventFnF32(float t, ReadOnlySpan<float> y);

/// <summary>Called for each accepted step. Return true to stop the solve.</summary>
/// <param name="step">The accepted step.</param>
/// <returns>True to stop.</returns>
public delegate bool ObserverF32(AcceptedF32 step);

[StructLayout(LayoutKind.Sequential)]
internal struct NativeEventF32
{
    public float T;
    public int Found;
    public Stats Stats;
}

[StructLayout(LayoutKind.Sequential)]
internal readonly unsafe struct NativeAcceptedF32
{
    public readonly float T0;
    public readonly float T1;
    public readonly float* Y0;
    public readonly float* Y1;
    public readonly float* F0;
    public readonly float* F1;
    public readonly nuint N;

    public NativeAcceptedF32(float t0, float t1, float* y0, float* y1, float* f0, float* f1, nuint n)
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

internal sealed class State32
{
    internal RhsF32? OnRhs;
    internal JacF32? OnJac;
    internal EventFnF32? OnEvent;
    internal ObserverF32? OnObserver;
    internal JacobianF32? OnJacobian;
    internal RadauObserverF32? OnRadauObserver;
    internal BdfObserverF32? OnBdfObserver;
    internal ResidualF32? OnResidual;
    internal DaeJacobianF32? OnDaeJacobian;
    internal Exception? Error;

    internal void Rethrow()
    {
        if (Error is not null)
        {
            System.Runtime.ExceptionServices.ExceptionDispatchInfo.Throw(Error);
        }
    }
}
