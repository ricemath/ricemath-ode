using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Ode;

// An exception never crosses the C call: it is kept, the solve is stopped (NaN or a stop code), and the
// wrapper throws it again after the call.
internal static unsafe partial class Trampolines
{
    private static State64 Of64(nint ctx) => (State64)GCHandle.FromIntPtr(ctx).Target!;

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void Rhs64(double t, double* y, double* dy, nuint n, nint ctx)
    {
        var state = Of64(ctx);
        var d = new Span<double>(dy, (int)n);
        if (state.Error is null)
        {
            try
            {
                state.OnRhs!(t, new ReadOnlySpan<double>(y, (int)n), d);
                return;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        d.Fill(double.NaN);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void Jac64(double t, double* y, double* dfdy, double* dfdt, nuint n, nint ctx)
    {
        var state = Of64(ctx);
        var m = new Span<double>(dfdy, checked((int)(n * n)));
        var v = new Span<double>(dfdt, (int)n);
        m.Clear();
        v.Clear();
        if (state.Error is null)
        {
            try
            {
                state.OnJac!(t, new ReadOnlySpan<double>(y, (int)n), m, v);
                return;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        m.Fill(double.NaN);
        v.Fill(double.NaN);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static double Event64(double t, double* y, nuint n, nint ctx)
    {
        var state = Of64(ctx);
        if (state.Error is null)
        {
            try
            {
                return state.OnEvent!(t, new ReadOnlySpan<double>(y, (int)n));
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        return double.NaN;
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static int Observer64(NativeAccepted* step, nint ctx)
    {
        var state = Of64(ctx);
        if (state.Error is null)
        {
            try
            {
                var n = (int)step->N;
                var managed = new Accepted(
                    step->T0,
                    step->T1,
                    new ReadOnlySpan<double>(step->Y0, n).ToArray(),
                    new ReadOnlySpan<double>(step->Y1, n).ToArray(),
                    new ReadOnlySpan<double>(step->F0, n).ToArray(),
                    new ReadOnlySpan<double>(step->F1, n).ToArray());
                return state.OnObserver!(managed) ? 1 : 0;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        return 1;
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void Jacobian64(double t, double* y, double* dfdy, nuint n, nint ctx)
    {
        var state = Of64(ctx);
        var m = new Span<double>(dfdy, checked((int)(n * n)));
        m.Clear();
        if (state.Error is null)
        {
            try
            {
                state.OnJacobian!(t, new ReadOnlySpan<double>(y, (int)n), m);
                return;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        m.Fill(double.NaN);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void RadauObserver64(double t0, double t1, double* y0, double* z, nuint n, nint ctx)
    {
        var state = Of64(ctx);
        if (state.Error is null)
        {
            try
            {
                state.OnRadauObserver!(t0, t1, new ReadOnlySpan<double>(y0, (int)n).ToArray(), new ReadOnlySpan<double>(z, checked((int)(3 * n))).ToArray());
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void BdfObserver64(double t0, double t1, nuint order, double* d, nuint n, nint ctx)
    {
        var state = Of64(ctx);
        if (state.Error is null)
        {
            try
            {
                state.OnBdfObserver!(t0, t1, (int)order, new ReadOnlySpan<double>(d, checked((int)((order + 1) * n))).ToArray());
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void Residual64(double t, double* y, double* yp, double* output, nuint n, nint ctx)
    {
        var state = Of64(ctx);
        var m = new Span<double>(output, (int)n);
        if (state.Error is null)
        {
            try
            {
                state.OnResidual!(t, new ReadOnlySpan<double>(y, (int)n), new ReadOnlySpan<double>(yp, (int)n), m);
                return;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        m.Fill(double.NaN);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void DaeJacobian64(double t, double* y, double* yp, double c, double* output, nuint n, nint ctx)
    {
        var state = Of64(ctx);
        var m = new Span<double>(output, checked((int)(n * n)));
        m.Clear();
        if (state.Error is null)
        {
            try
            {
                state.OnDaeJacobian!(t, new ReadOnlySpan<double>(y, (int)n), new ReadOnlySpan<double>(yp, (int)n), c, m);
                return;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        m.Fill(double.NaN);
    }
}
