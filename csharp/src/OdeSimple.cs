using System;

namespace RiceMath.Ode;

/// <summary>Array-only helpers for languages that cannot use spans, such as Visual Basic.</summary>
public static class OdeSimple
{
    /// <summary>Solves with an adaptive step. The array y holds the start state, then the end state.</summary>
    /// <param name="method">The method; it needs an error estimate.</param>
    /// <param name="f">Your rate function: time, state, and the array to fill with the rate of change.</param>
    /// <param name="t0">Start time.</param>
    /// <param name="t1">End time.</param>
    /// <param name="y">The state.</param>
    /// <param name="options">The tolerances.</param>
    /// <returns>The counters of the solve.</returns>
    public static Stats Solve(Method method, Action<double, double[], double[]> f, double t0, double t1, double[] y, Options options)
    {
        ArgumentNullException.ThrowIfNull(f);
        ArgumentNullException.ThrowIfNull(y);
        var work = new double[checked((int)Ode.WorkLen(checked((int)Ode.MethodStages(method)), y.Length))];
        var state = new double[y.Length];
        var rate = new double[y.Length];
        return Ode.Solve(
            method,
            (t, yy, dy) =>
            {
                yy.CopyTo(state);
                f(t, state, rate);
                rate.CopyTo(dy);
            },
            t0,
            t1,
            y,
            options,
            work);
    }
}
