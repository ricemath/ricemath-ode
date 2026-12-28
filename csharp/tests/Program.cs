using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using RiceMath.Ode;

namespace RiceMathTests;

internal static class Trig
{
    private static readonly Dictionary<long, double[]> Values = new();

    internal static void Put(long key, double[] value) => Values[key] = value;

    internal static double[] Get(double t) =>
        Values.TryGetValue(BitConverter.DoubleToInt64Bits(t), out var v) ? v : throw new InvalidOperationException("missing trig value " + t);
}

internal static class Program
{
    private static readonly string[] Names =
    {
        "errorNorm", "initialStep", "hermite", "step", "workLen", "solve", "solveWith",
        "solveDense", "solveIntegral", "solveEvent", "solveEventDir", "solveFixed",
        "richardsonWorkLen", "solveFixedRichardson", "luFactor", "luSolve", "bandLen",
        "bandLuFactor", "bandLuSolve", "luDet", "luSolveTranspose", "bandLuDet",
        "matrixNorm1", "luRcond1", "rosenbrock23WorkLen", "fdJacobian", "rosenbrock23Step",
        "rosenbrock23", "rosenbrock23FdWorkLen", "rosenbrock23Fd",
    };

    private static int failures;

    private static void Check(bool ok, string what)
    {
        if (!ok)
        {
            failures++;
            Console.Error.WriteLine("FAIL: " + what);
        }
    }

    internal static string Example()
    {
        var y = new[] { 1.0 };
        var stats = Ode.Solve(Method.Dopri5, (t, yy, dy) => dy[0] = -yy[0], 0.0, 1.0, y, new Options(1e-8, 1e-10, 0.0, double.PositiveInfinity, 100000), new double[16]);
        return string.Create(CultureInfo.InvariantCulture, $"y(1) = {y[0]:F6}, exact {Math.Exp(-1):F6}, accepted steps {stats.Accepted}");
    }

    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--loader-child")
        {
            try
            {
                _ = Ode.Version();
                return 1;
            }
            catch (DllNotFoundException e)
            {
                Console.WriteLine(e.Message);
                return 0;
            }
        }

        if (args.Length == 1 && args[0] == "--example")
        {
            Console.WriteLine(Example());
            return 0;
        }

        // Package replay has no results table on a machine without cargo: the same checks run,
        // and the bit-exact table is included only when that path is passed.
        string? results;
        string header;
        string readme;
        if (args.Length >= 3 && args[0] == "--package-replay")
        {
            header = args[1];
            readme = args[2];
            results = args.Length >= 4 ? args[3] : null;
        }
        else if (args.Length == 3)
        {
            results = args[0];
            header = args[1];
            readme = args[2];
        }
        else
        {
            Console.Error.WriteLine("usage: RiceMath.Ode.Tests <fixture_results.tsv> <ricemath_ode.h> <csharp/README.md>");
            return 2;
        }

        var watch = Stopwatch.StartNew();
        Coverage(header, readme);
        Errors();
        Callbacks();
        Stiff(header);
        Dae(header);
        Dop853();
        Threads();
        Loader();
        PageExample(readme);
        if (results is not null)
        {
            ReplayAll(results);
        }

        Console.WriteLine($"C# tests: {watch.ElapsedMilliseconds} ms, {failures} failures");
        return failures == 0 ? 0 : 1;
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static void Coverage(string header, string readme)
    {
        var text = File.ReadAllText(header);
        var functions = Regex.Matches(text, @"^(?:int32_t |const char \*)(rm_ode_\w+)\(", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToList();
        Check(functions.Count >= 60, "header lists " + functions.Count + " functions");
        var methods = typeof(Ode).GetMethods(BindingFlags.Public | BindingFlags.Static);
        var page = File.ReadAllText(readme);
        foreach (var fn in functions)
        {
            var f32 = fn.EndsWith("_f32", StringComparison.Ordinal);
            var baseName = Pascal(fn["rm_ode_".Length..].Replace("_f32", string.Empty, StringComparison.Ordinal));
            var found = methods.Any(m =>
                (m.Name == baseName && (!f32 || m.GetParameters().Any(p => p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal) || p.ParameterType.Name.EndsWith("F32", StringComparison.Ordinal))))
                || (f32 && m.Name == baseName + "F32"));
            if (!found)
            {
                Check(page.Contains("`" + fn + "`", StringComparison.Ordinal), "no method and no named reason for " + fn);
            }
        }

        // a C# method must exist for the 64-bit and the 32-bit form of the core solve
        Check(methods.Any(m => m.Name == "Solve" && m.GetParameters().Any(p => p.ParameterType == typeof(Span<float>))), "Solve has a float form");
    }

    private static void Rob(double t, ReadOnlySpan<double> y, Span<double> dy)
    {
        var r1 = 0.04 * y[0];
        var r2 = 1e4 * y[1] * y[2];
        var r3 = 3e7 * y[1] * y[1];
        dy[0] = -r1 + r2;
        dy[1] = r1 - r2 - r3;
        dy[2] = r3;
    }

    private static void RobJac(double t, ReadOnlySpan<double> y, Span<double> j)
    {
        double[] m = { -0.04, 1e4 * y[2], 1e4 * y[1], 0.04, (-1e4 * y[2]) - (6e7 * y[1]), -1e4 * y[1], 0.0, 6e7 * y[1], 0.0 };
        m.CopyTo(j);
    }

    private static List<(double T, int Index, double Value)> Rows(string path, string problem) =>
        File.ReadAllLines(path)
            .Where(l => !l.StartsWith('#'))
            .Select(l => l.Split('\t'))
            .Where(p => p.Length == 6 && p[2] == problem)
            .Select(p => (double.Parse(p[3], CultureInfo.InvariantCulture), int.Parse(p[4], CultureInfo.InvariantCulture), double.Parse(p[5], CultureInfo.InvariantCulture)))
            .ToList();

    private static bool Near(double got, double want, double rel, double abs) => Math.Abs(got - want) <= (rel * Math.Abs(want)) + abs;

    // Replays the Radau IIA and BDF reference files with the tolerances of the Rust tests and checks one invalid input.
    private static void Stiff(string header)
    {
        var data = Path.Combine(Path.GetDirectoryName(header)!, "..", "..", "tests", "data");
        var radau = Path.Combine(data, "radau5.tsv");
        var bdf = Path.Combine(data, "bdf_reference.tab");
        var c = new double[3];
        var a = new double[9];
        Ode.Radau5Tableau(c, a);
        foreach (var (t, _, v) in Rows(radau, "node"))
        {
            Check(Near(c[(int)t], v, 1e-14, 1e-15), "radau5 node " + t);
        }

        foreach (var (t, j, v) in Rows(radau, "matrix"))
        {
            Check(Near(a[(3 * (int)t) + j], v, 1e-13, 1e-14), "radau5 matrix " + t + "," + j);
        }

        var rw = new double[(int)Ode.Radau5WorkLen(3)];
        var rp = new nuint[9];
        foreach (var (t, i, v) in Rows(radau, "robertson"))
        {
            var y = new[] { 1.0, 0.0, 0.0 };
            Ode.Radau5(Rob, RobJac, 0.0, t, y, new Options(1e-10, 1e-14, 0.0, double.PositiveInfinity, 100000), rw, rp);
            Check(Near(y[i], v, 1e-6, 1e-12), "radau5 robertson " + i);
        }

        foreach (var (t, i, v) in Rows(radau, "robertson_x"))
        {
            var y = new[] { 1.0, 0.0, 0.0 };
            var steps = 0;
            var st = Ode.Radau5Observe(Rob, RobJac, (t0, t1, y0, z) => steps += z.Length == 9 && y0.Length == 3 ? 1 : 0, 0.0, t, y, new Options(1e-9, 1e-13, 0.0, double.PositiveInfinity, 100000), rw, rp);
            Check(Near(y[i], v, 1e-5, 1e-11) && steps == st.Accepted, "radau5 robertson_x " + i);
        }

        var bw = new double[(int)Ode.BdfWorkLen(3)];
        var bp = new nuint[3];
        foreach (var (t, problem, rel, abs) in new[] { (0.4, "robertson", 1e-5, 1e-10), (40.0, "robertson_x", 1e-4, 1e-9) })
        {
            foreach (var (_, i, v) in Rows(bdf, problem))
            {
                var y = new[] { 1.0, 0.0, 0.0 };
                var steps = 0;
                var st = Ode.BdfObserve(Rob, RobJac, (t0, t1, order, d) => steps += order >= 1 && d.Length == (order + 1) * 3 ? 1 : 0, 0.0, t, y, new Options(1e-8, 1e-12, 0.0, double.PositiveInfinity, 100000), bw, bp);
                Check(Near(y[i], v, rel, abs) && steps == st.Accepted, "bdf " + problem + " " + i);
            }
        }

        try
        {
            Ode.Bdf(Rob, RobJac, 0.0, 1.0, new[] { 1.0, 0.0, 0.0 }, new Options(-1.0, 1e-12, 0.0, double.PositiveInfinity, 1000), bw, bp);
            Check(false, "negative rtol must be rejected by bdf");
        }
        catch (OdeException e)
        {
            Check(e.Kind == OdeErrorKind.InvalidInput, "bdf error kind " + e.Kind);
        }

        try
        {
            Ode.Radau5(Rob, (t, y, j) => throw new InvalidOperationException("jac"), 0.0, 1.0, new[] { 1.0, 0.0, 0.0 }, Ode.DefaultOptions(), rw, rp);
            Check(false, "jacobian exception must be thrown again");
        }
        catch (InvalidOperationException e)
        {
            Check(e.Message == "jac", "jacobian exception does not cross the C call");
        }
    }

    private static void DaeRes(double t, ReadOnlySpan<double> y, ReadOnlySpan<double> yp, Span<double> r)
    {
        r[0] = yp[0] + (0.04 * y[0]) - (1e4 * y[1] * y[2]);
        r[1] = yp[1] - (0.04 * y[0]) + (1e4 * y[1] * y[2]) + (3e7 * y[1] * y[1]);
        r[2] = y[0] + y[1] + y[2] - 1.0;
    }

    private static void DaeJac(double t, ReadOnlySpan<double> y, ReadOnlySpan<double> yp, double c, Span<double> m)
    {
        double[] v = { 0.04 + c, -1e4 * y[2], -1e4 * y[1], -0.04, (1e4 * y[2]) + (6e7 * y[1]) + c, 1e4 * y[1], 1.0, 1.0, 1.0 };
        v.CopyTo(m);
    }

    // Replays tests/data/dae_reference.tab (Robertson, relative error 1e-5 as in tests/dae.rs) and checks invalid input and callback errors.
    private static void Dae(string header)
    {
        var file = Path.Combine(Path.GetDirectoryName(header)!, "..", "..", "tests", "data", "dae_reference.tab");
        var work = new double[(int)Ode.DaeWorkLen(3)];
        var fdWork = new double[(int)Ode.DaeFdWorkLen(3)];
        var piv = new nuint[3];
        var opt = new Options(1e-8, 1e-12, 0.0, double.PositiveInfinity, 100000);
        var flags = new byte[] { 1, 1, 0 };
        foreach (var (t, i, v) in Rows(file, "robertson"))
        {
            var y = new[] { 1.0, 0.0, 0.0 };
            var yp = new[] { -0.04, 0.04, 0.0 };
            Ode.Dae(DaeRes, DaeJac, 0.0, t, y, yp, opt, work, piv);
            Check(Near(y[i], v, 1e-5, 1e-9), "dae robertson " + t + " " + i);
            var y2 = new[] { 1.0, 0.0, 0.0 };
            Ode.DaeFd(DaeRes, 0.0, t, y2, new[] { -0.04, 0.04, 0.0 }, opt, fdWork, piv);
            Check(Near(y2[i], v, 1e-5, 1e-9), "dae_fd robertson " + t + " " + i);
        }

        var steps = 0;
        var y3 = new[] { 1.0, 0.0, 0.0 };
        var st = Ode.DaeObserve(DaeRes, DaeJac, (t0, t1, order, d) => steps += order >= 1 && d.Length == (order + 1) * 3 ? 1 : 0, 0.0, 0.4, y3, new[] { -0.04, 0.04, 0.0 }, opt, work, piv);
        Check(steps == st.Accepted && steps > 0, "dae_observe counts steps");
        var y4 = new[] { 1.0, 0.0, 0.0 };
        Ode.DaeDifferential(DaeRes, DaeJac, flags, 0.0, 0.4, y4, new[] { -0.04, 0.04, 0.0 }, opt, work, piv);
        Check(Near(y4[0], y3[0], 1e-6, 1e-9), "dae_differential agrees with dae_observe");
        var ys = new[] { 1.0, 0.0, 0.0 };
        var yps = new[] { 0.0, 0.0, 0.0 };
        Ode.DaeConsistentStart(DaeRes, DaeJac, 0.0, ys, yps, flags, opt, new double[(int)Ode.DaeConsistentStartWorkLen(3)], piv);
        Check(Near(yps[0], -0.04, 1e-6, 1e-9) && Near(yps[1], 0.04, 1e-6, 1e-9), "dae_consistent_start");
        Ode.DaeConsistentStartFd(DaeRes, 0.0, ys, yps, flags, opt, new double[(int)Ode.DaeConsistentStartFdWorkLen(3)], piv);
        Check(Near(yps[0], -0.04, 1e-6, 1e-9), "dae_consistent_start_fd");
        Check(Ode.DaeBandWorkLen(3, 2, 2) > 0, "dae_band work length");

        try
        {
            Ode.Dae(DaeRes, DaeJac, 0.0, 1.0, new[] { 1.0, 0.0, 0.0 }, new[] { -0.04, 0.04, 0.0 }, new Options(-1.0, 1e-12, 0.0, double.PositiveInfinity, 1000), work, piv);
            Check(false, "negative rtol must be rejected by dae");
        }
        catch (OdeException e)
        {
            Check(e.Kind == OdeErrorKind.InvalidInput, "dae error kind " + e.Kind);
        }

        try
        {
            Ode.Dae((t, y, yp, r) => throw new InvalidOperationException("res"), DaeJac, 0.0, 1.0, new[] { 1.0, 0.0, 0.0 }, new[] { -0.04, 0.04, 0.0 }, opt, work, piv);
            Check(false, "residual exception must be thrown again");
        }
        catch (InvalidOperationException e)
        {
            Check(e.Message == "res", "residual exception does not cross the C call");
        }

        var f32 = new float[] { 1f, 0f };
        var w32 = new float[(int)Ode.DaeWorkLenF32(2)];
        Ode.Dae((float t, ReadOnlySpan<float> y, ReadOnlySpan<float> yp, Span<float> r) => { r[0] = yp[0] + y[0]; r[1] = y[1]; }, (float t, ReadOnlySpan<float> y, ReadOnlySpan<float> yp, float c, Span<float> m) => { m[0] = 1f + c; m[1] = 0f; m[2] = 0f; m[3] = 1f; }, 0f, 1f, f32, new float[] { -1f, 0f }, new OptionsF32(1e-5f, 1e-8f, 0f, float.PositiveInfinity, 10000), w32, new nuint[2]);
        Check(Math.Abs(f32[0] - Math.Exp(-1)) < 1e-3, "dae f32");
    }

    private static void Errors()
    {
        var y = new[] { 1.0 };
        try
        {
            Ode.Solve(Method.Dopri5, (t, yy, dy) => dy[0] = -yy[0], 0.0, 1.0, y, new Options(-1.0, 1e-9, 0.0, double.PositiveInfinity, 1000), new double[16]);
            Check(false, "negative rtol must be rejected");
        }
        catch (OdeException e)
        {
            Check(e.Kind == OdeErrorKind.InvalidInput, "kind " + e.Kind);
            Check(e.Reason.Length > 0 && e.Field.Length > 0, "reason and field are set: " + e.Message);
            Console.WriteLine("error example: " + e.Message);
        }

        try
        {
            Ode.Solve(Method.Dopri5, (t, yy, dy) => dy[0] = -yy[0], 0.0, 1.0, y, Ode.DefaultOptions(), new double[1]);
            Check(false, "short work must be rejected");
        }
        catch (OdeException e)
        {
            Check(e.Kind == OdeErrorKind.InvalidInput && e.Field == "work", "short work: " + e.Message);
        }

        try
        {
            Ode.LuFactor(Array.Empty<double>(), 0, Array.Empty<nuint>());
            Check(false, "empty matrix must be rejected");
        }
        catch (OdeException)
        {
        }

        try
        {
            Ode.LuFactor(new double[] { 0, 0, 0, 0 }, 2, new nuint[2]);
            Check(false, "singular matrix must be rejected");
        }
        catch (OdeException e)
        {
            Check(e.Kind == OdeErrorKind.SingularMatrix, "singular kind " + e.Kind);
        }

        Check(Ode.Version().Length > 0, "version text");
    }

    private static void Callbacks()
    {
        var y = new[] { 1.0 };
        try
        {
            Ode.Solve(Method.Dopri5, (t, yy, dy) => throw new InvalidOperationException("boom"), 0.0, 1.0, y, Ode.DefaultOptions(), new double[16]);
            Check(false, "rhs exception must be thrown again");
        }
        catch (InvalidOperationException e)
        {
            Check(e.Message == "boom", "rhs exception message");
        }

        try
        {
            Ode.SolveWith(Method.Dopri5, (t, yy, dy) => dy[0] = -yy[0], s => throw new ArgumentException("observer"), 0.0, 1.0, new[] { 1.0 }, Ode.DefaultOptions(), new double[16]);
            Check(false, "observer exception must be thrown again");
        }
        catch (ArgumentException e)
        {
            Check(e.Message == "observer", "observer exception message");
        }

        var count = 0;
        var s2 = Ode.SolveWith(Method.Dopri5, (t, yy, dy) => dy[0] = -yy[0], s => ++count == 2, 0.0, 1.0, new[] { 1.0 }, Ode.DefaultOptions(), new double[16]);
        Check(count == 2 && s2.Accepted >= 2, "observer stops the solve");

        try
        {
            Ode.SolveEvent(Method.Dopri5, (t, yy, dy) => dy[0] = -yy[0], (t, yy) => throw new FormatException("event"), 0.0, 1.0, new[] { 1.0 }, Ode.DefaultOptions(), new double[16]);
            Check(false, "event exception must be thrown again");
        }
        catch (FormatException)
        {
        }

        var yf = new[] { 1.0f };
        Ode.Solve(Method.Dopri5, (float t, ReadOnlySpan<float> yy, Span<float> dy) => dy[0] = -yy[0], 0f, 1f, yf, new OptionsF32(1e-5f, 1e-7f, 0f, float.PositiveInfinity, 100000), new float[16]);
        Check(Math.Abs(yf[0] - (float)Math.Exp(-1)) < 1e-4f, "float solve");
    }

    private static void Dop853()
    {
        var tight = new Options(1e-13, 1e-14, 0.0, double.PositiveInfinity, 100000);
        Rhs decay = (t, y, d) => d[0] = -y[0];
        Rhs oscillator = (t, y, d) =>
        {
            d[0] = y[1];
            d[1] = -y[0];
        };
        var rows = 0;
        foreach (var line in File.ReadAllLines("tests/data/dop853.tsv"))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
            {
                continue;
            }

            var f = line.Split('\t');
            var t = double.Parse(f[3], CultureInfo.InvariantCulture);
            var index = int.Parse(f[4], CultureInfo.InvariantCulture);
            var want = double.Parse(f[5], CultureInfo.InvariantCulture);
            var isDecay = f[2] == "decay";
            var y = isDecay ? new[] { 1.0 } : new[] { 1.0, 0.0 };
            Ode.Dop853Solve(isDecay ? decay : oscillator, 0.0, t, y, tight, new double[(int)Ode.Dop853WorkLen(y.Length)]);
            Check(Math.Abs(y[index] - want) < 1e-11, "dop853 solve row " + line);
            rows++;
        }

        Check(rows == 18, "dop853 rows " + rows);
        Check(Ode.Dop853WorkLen(2) == 52, "dop853 work length");
        var y0 = new[] { 1.0, 0.0 };
        var k = new double[26];
        k[1] = -1;
        var yNew = new double[2];
        Ode.Dop853Step(oscillator, 0.0, 0.3, y0, k, yNew, new double[2], new double[2]);
        var k16 = new double[32];
        Array.Copy(k, k16, 26);
        var rc = new double[14];
        Ode.Dop853DensePrepare(oscillator, 0.0, 0.3, y0, yNew, k16, rc);
        var a = new double[2];
        var b = new double[2];
        Ode.Dop853DenseEval(0.0, 0.3, y0, rc, 0.0, a);
        Ode.Dop853DenseEval(0.0, 0.3, y0, rc, 0.3, b);
        Check(a[0] == 1 && a[1] == 0, "dop853 dense start");
        Check(Math.Abs(b[0] - yNew[0]) < 1e-14 && Math.Abs(b[1] - yNew[1]) < 1e-14, "dop853 dense end");
        var q5 = Math.Pow(3e-9 / 2e-6, 2);
        var q3 = Math.Pow(4e-9 / 2e-6, 2);
        var norm = Ode.Dop853ErrorNorm(new[] { 3e-9 }, new[] { 4e-9 }, new[] { 1.0 }, new[] { 0.5 }, 1e-6, 1e-6);
        Check(Math.Abs(norm - (q5 / Math.Sqrt(q5 + (0.01 * q3)))) < 1e-13, "dop853 error norm");
        var tOut = new[] { 0.5, 1.0, 2.0 };
        var yOut = new double[6];
        Ode.Dop853SolveDense(oscillator, 0.0, new[] { 1.0, 0.0 }, tOut, yOut, tight, new double[52]);
        for (var i = 0; i < 3; i++)
        {
            Check(Math.Abs(yOut[2 * i] - Math.Cos(tOut[i])) < 1e-10, "dop853 dense row " + i);
        }

        var ev = Ode.Dop853SolveEvent(oscillator, (t, s) => s[0], 0.0, 3.0, new[] { 1.0, 0.0 }, tight, new double[78]);
        Check(ev.Found && Math.Abs(ev.T - (Math.PI / 2)) < 1e-9, "dop853 event");
        var yf = new[] { 1f };
        Ode.Dop853Solve((t, s, d) => d[0] = -s[0], 0f, 1f, yf, Ode.DefaultOptionsF32(), new float[26]);
        Check(Math.Abs(yf[0] - (float)Math.Exp(-1)) < 1e-3f, "dop853 float solve");
        try
        {
            Ode.Dop853Solve(decay, 0.0, 1.0, new[] { 1.0 }, new Options(-1, 1e-6, 0.0, double.PositiveInfinity, 100000), new double[26]);
            Check(false, "dop853 invalid options accepted");
        }
        catch (OdeException e)
        {
            Check(e.Kind == OdeErrorKind.InvalidInput && e.Field == "rtol", "dop853 field " + e.Field);
        }

        try
        {
            Ode.Dop853Solve((t, s, d) => throw new InvalidOperationException("dop853-boom"), 0.0, 1.0, new[] { 1.0 }, tight, new double[26]);
            Check(false, "dop853 callback exception lost");
        }
        catch (InvalidOperationException e)
        {
            Check(e.Message == "dop853-boom", "dop853 callback exception");
        }
    }

    private static void Threads()
    {
        string One()
        {
            var y = new[] { 1.0, 0.0 };
            for (var i = 0; i < 50; i++)
            {
                y[0] = 1.0;
                y[1] = 0.0;
                Ode.Solve(Method.Dopri5, (t, yy, dy) => { dy[0] = yy[1]; dy[1] = -yy[0]; }, 0.0, 6.0, y, Ode.DefaultOptions(), new double[32]);
            }

            return BitConverter.DoubleToInt64Bits(y[0]).ToString("x", CultureInfo.InvariantCulture) + BitConverter.DoubleToInt64Bits(y[1]).ToString("x", CultureInfo.InvariantCulture);
        }

        var want = One();
        var got = new string[4];
        var threads = Enumerable.Range(0, 4).Select(i => new Thread(() => got[i] = One())).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(got.All(g => g == want), "four threads give the single-thread result");
    }

    private static void Loader()
    {
        var path = Environment.ProcessPath!;
        var packaged = Directory.Exists(Path.Combine(AppContext.BaseDirectory, "runtimes"));
        var info = new ProcessStartInfo(path, new[] { Path.Combine(AppContext.BaseDirectory, "RiceMath.Ode.Tests.dll"), packaged ? "--example" : "--loader-child" }) { RedirectStandardOutput = true };
        info.Environment["RICEMATH_ODE_LIB"] = "/nonexistent/none.so";
        using var p = Process.Start(info)!;
        var output = p.StandardOutput.ReadToEnd();
        p.WaitForExit();
        if (packaged)
        {
            Check(Environment.GetEnvironmentVariable("RICEMATH_ODE_LIB") is null, "package run: no library variable is set");
            Check(p.ExitCode == 0 && output.Contains("y(1) = ", StringComparison.Ordinal), "package library loads when the variable names a missing file: " + output);
            return;
        }

        Check(p.ExitCode == 0 && output.Contains("RICEMATH_ODE_LIB", StringComparison.Ordinal) && output.Contains("ricemath_ode_capi", StringComparison.Ordinal), "loader message names the variable and the file: " + output);
    }

    private static void PageExample(string readme)
    {
        var page = File.ReadAllText(readme);
        Check(page.Contains(Example(), StringComparison.Ordinal), "README shows the output of the example");
        Check(page.Contains("OdeException", StringComparison.Ordinal) && page.Contains("<!-- user-page -->", StringComparison.Ordinal), "README has an error example and the page mark");
        var options = Ode.DefaultOptions();
        var y = new[] { 1.0 };
        Ode.Radau5((t, s, rate) => rate[0] = -s[0], (t, s, jac) => jac[0] = -1.0, 0.0, 1.0, y, options, new double[Ode.Radau5WorkLen(1)], new nuint[3]);
        var z = new[] { 1.0 };
        Ode.Bdf((t, s, rate) => rate[0] = -s[0], (t, s, jac) => jac[0] = -1.0, 0.0, 1.0, z, options, new double[Ode.BdfWorkLen(1)], new nuint[1]);
        var line1 = string.Create(CultureInfo.InvariantCulture, $"{Math.Abs(y[0] - Math.Exp(-1)) < 1e-3} {Math.Abs(z[0] - Math.Exp(-1)) < 1e-2}");
        var line2 = string.Create(CultureInfo.InvariantCulture, $"{Ode.Radau5WorkLen(2)} {Ode.Radau5FdWorkLen(2)} {Ode.BdfWorkLen(2)} {Ode.BdfFdWorkLen(2)}");
        Check(page.Contains("```text\n" + line1 + "\n" + line2 + "\n```", StringComparison.Ordinal), "README shows the output of the stiff example");
        var dy = new[] { 1.0, 2.0 };
        Ode.Dae((t, yy, yp, r) => { r[0] = yp[0] + yy[0]; r[1] = yy[1] - (2 * yy[0]); }, (t, yy, yp, c, m) => { m[0] = 1.0 + c; m[1] = 0.0; m[2] = -2.0; m[3] = 1.0; }, 0.0, 1.0, dy, new[] { -1.0, -2.0 }, options, new double[Ode.DaeWorkLen(2)], new nuint[2]);
        var dae1 = string.Create(CultureInfo.InvariantCulture, $"{Math.Abs(dy[0] - Math.Exp(-1)) < 1e-2} {Math.Abs(dy[1] - (2 * dy[0])) < 1e-6}");
        Check(page.Contains("```text\n" + dae1 + "\n" + Ode.DaeWorkLen(2) + "\n```", StringComparison.Ordinal), "README shows the output of the dae example");
    }

    private static double[] Decode(string s) =>
        s == "-" ? Array.Empty<double>() : s.Split(',').Select(x => BitConverter.Int64BitsToDouble((long)ulong.Parse(x, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray();

    private static void ReplayAll(string tsv)
    {
        var lines = File.ReadAllLines(tsv);
        foreach (var line in lines.Where(l => l.StartsWith("T\t", StringComparison.Ordinal)))
        {
            var f = line.Split('\t');
            var key = (long)ulong.Parse(f[1], NumberStyles.HexNumber, CultureInfo.InvariantCulture);
            Trig.Put(key, new[] { BitConverter.Int64BitsToDouble((long)ulong.Parse(f[2], NumberStyles.HexNumber, CultureInfo.InvariantCulture)), BitConverter.Int64BitsToDouble((long)ulong.Parse(f[3], NumberStyles.HexNumber, CultureInfo.InvariantCulture)) });
        }

        int count = 0, errors = 0, end = -1;
        var covered = new HashSet<string>();
        foreach (var line in lines)
        {
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                end = int.Parse(line[4..], CultureInfo.InvariantCulture);
            }

            if (!line.StartsWith("R\t", StringComparison.Ordinal))
            {
                continue;
            }

            var row = line.Split('\t');
            var name = Names[int.Parse(row[2], CultureInfo.InvariantCulture)];
            var status = int.Parse(row[6], CultureInfo.InvariantCulture);
            count++;
            covered.Add(name + row[1]);
            try
            {
                var data = Decode(row[4]);
                var result = row[1] == "f32" ? Replay32.Run(name, data) : Replay64.Run(name, data);
                Check(status == 0, "expected an error: " + row[3]);
                var expected = Decode(row[5]);
                Check(result.Count == expected.Length, "result length " + row[3] + " " + name);
                for (var i = 0; i < Math.Min(expected.Length, result.Count); i++)
                {
                    Check(BitConverter.DoubleToInt64Bits(result[i]) == BitConverter.DoubleToInt64Bits(expected[i]), $"{row[3]} {name} {row[1]} index {i}: got {result[i]:R} expected {expected[i]:R}");
                }
            }
            catch (OdeException e)
            {
                errors++;
                Check(status != 0 && ((int)e.Kind == status || ((int)e.Kind) == (status & 255)) && (row[7] == "-" || row[7] == e.Field), $"{row[3]} {name}: {e.Message}");
            }
        }

        Check(count == end && count > 1000, $"END count {count} vs {end}");
        Check(covered.Count >= 55 && errors > 0, "function and error coverage " + covered.Count);
        Console.WriteLine($"C# replay: {count} rows, {covered.Count} function/precision pairs, {errors} expected errors");
    }
}
