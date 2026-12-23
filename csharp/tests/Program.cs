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

        if (args.Length != 3)
        {
            Console.Error.WriteLine("usage: RiceMath.Ode.Tests <fixture_results.tsv> <ricemath_ode.h> <csharp/README.md>");
            return 2;
        }

        var watch = Stopwatch.StartNew();
        Coverage(args[1], args[2]);
        Errors();
        Callbacks();
        Threads();
        Loader();
        PageExample(args[2]);
        ReplayAll(args[0]);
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
