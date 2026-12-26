using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Ode;

// An exception never crosses the C call: it is kept, the solve is stopped (NaN or a stop code), and the
// wrapper throws it again after the call.
internal static unsafe partial class Trampolines
{
    private static State32 Of32(nint ctx) => (State32)GCHandle.FromIntPtr(ctx).Target!;

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void Rhs32(float t, float* y, float* dy, nuint n, nint ctx)
    {
        var state = Of32(ctx);
        var d = new Span<float>(dy, (int)n);
        if (state.Error is null)
        {
            try
            {
                state.OnRhs!(t, new ReadOnlySpan<float>(y, (int)n), d);
                return;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        d.Fill(float.NaN);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void Jac32(float t, float* y, float* dfdy, float* dfdt, nuint n, nint ctx)
    {
        var state = Of32(ctx);
        var m = new Span<float>(dfdy, checked((int)(n * n)));
        var v = new Span<float>(dfdt, (int)n);
        m.Clear();
        v.Clear();
        if (state.Error is null)
        {
            try
            {
                state.OnJac!(t, new ReadOnlySpan<float>(y, (int)n), m, v);
                return;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        m.Fill(float.NaN);
        v.Fill(float.NaN);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static float Event32(float t, float* y, nuint n, nint ctx)
    {
        var state = Of32(ctx);
        if (state.Error is null)
        {
            try
            {
                return state.OnEvent!(t, new ReadOnlySpan<float>(y, (int)n));
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        return float.NaN;
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static int Observer32(NativeAcceptedF32* step, nint ctx)
    {
        var state = Of32(ctx);
        if (state.Error is null)
        {
            try
            {
                var n = (int)step->N;
                var managed = new AcceptedF32(
                    step->T0,
                    step->T1,
                    new ReadOnlySpan<float>(step->Y0, n).ToArray(),
                    new ReadOnlySpan<float>(step->Y1, n).ToArray(),
                    new ReadOnlySpan<float>(step->F0, n).ToArray(),
                    new ReadOnlySpan<float>(step->F1, n).ToArray());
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
    internal static void Jacobian32(float t, float* y, float* dfdy, nuint n, nint ctx)
    {
        var state = Of32(ctx);
        var m = new Span<float>(dfdy, checked((int)(n * n)));
        m.Clear();
        if (state.Error is null)
        {
            try
            {
                state.OnJacobian!(t, new ReadOnlySpan<float>(y, (int)n), m);
                return;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        m.Fill(float.NaN);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void RadauObserver32(float t0, float t1, float* y0, float* z, nuint n, nint ctx)
    {
        var state = Of32(ctx);
        if (state.Error is null)
        {
            try
            {
                state.OnRadauObserver!(t0, t1, new ReadOnlySpan<float>(y0, (int)n).ToArray(), new ReadOnlySpan<float>(z, checked((int)(3 * n))).ToArray());
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void BdfObserver32(float t0, float t1, nuint order, float* d, nuint n, nint ctx)
    {
        var state = Of32(ctx);
        if (state.Error is null)
        {
            try
            {
                state.OnBdfObserver!(t0, t1, (int)order, new ReadOnlySpan<float>(d, checked((int)((order + 1) * n))).ToArray());
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void Residual32(float t, float* y, float* yp, float* output, nuint n, nint ctx)
    {
        var state = Of32(ctx);
        var m = new Span<float>(output, (int)n);
        if (state.Error is null)
        {
            try
            {
                state.OnResidual!(t, new ReadOnlySpan<float>(y, (int)n), new ReadOnlySpan<float>(yp, (int)n), m);
                return;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        m.Fill(float.NaN);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static void DaeJacobian32(float t, float* y, float* yp, float c, float* output, nuint n, nint ctx)
    {
        var state = Of32(ctx);
        var m = new Span<float>(output, checked((int)(n * n)));
        m.Clear();
        if (state.Error is null)
        {
            try
            {
                state.OnDaeJacobian!(t, new ReadOnlySpan<float>(y, (int)n), new ReadOnlySpan<float>(yp, (int)n), c, m);
                return;
            }
            catch (Exception e)
            {
                state.Error = e;
            }
        }

        m.Fill(float.NaN);
    }
}
