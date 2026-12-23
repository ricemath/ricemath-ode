using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Ode;

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_ode_capi";
    internal const string Variable = "RICEMATH_ODE_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName() =>
        OperatingSystem.IsWindows() ? "ricemath_ode_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_ode_capi.dylib"
        : "libricemath_ode_capi.so";

    private static string Rid()
    {
        var os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        var arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X86 => "x86",
            _ => "x64",
        };
        return os + "-" + arch;
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return 0;
        }

        var file = FileName();
        var env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env) && NativeLibrary.TryLoad(env, out var fromEnv))
        {
            return fromEnv;
        }

        foreach (var dir in new[] { Path.Combine(AppContext.BaseDirectory, "runtimes", Rid(), "native"), AppContext.BaseDirectory })
        {
            if (NativeLibrary.TryLoad(Path.Combine(dir, file), out var fromPackage))
            {
                return fromPackage;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, path, out var fromSystem))
        {
            return fromSystem;
        }

        throw new DllNotFoundException(
            $"RiceMath.Ode cannot load the C library. Set the environment variable {Variable} to the full path of {file}, or put {file} where the system finds libraries.");
    }
}
