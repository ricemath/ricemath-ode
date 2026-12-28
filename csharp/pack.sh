#!/usr/bin/env bash
# Packs RiceMath.Ode into target/csharp/pkg, checks the metadata, then builds and runs the replay
# against that package with no other package source and no library variable. Run by tools/gate.sh and nuget.yml.
# Usage: csharp/pack.sh [native-dir]   native-dir holds <rid>/native/<library file> for each platform;
# with no argument the library of this platform in target/release is used.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/target/csharp"
command -v dotnet >/dev/null 2>&1 || { echo "csharp/pack.sh: required tool dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
unset RICEMATH_ODE_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$version" ] || { echo "csharp/pack.sh: no version in Cargo.toml" >&2; exit 1; }
proj_version=$(sed -n 's|.*<Version>\(.*\)</Version>.*|\1|p' csharp/src/RiceMath.Ode.csproj)
[ "$proj_version" = "$version" ] || { echo "csharp/pack.sh: csproj version $proj_version differs from Cargo.toml $version" >&2; exit 1; }

native="${1:-}"
if [ -z "$native" ]; then
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) rid=linux-x64; file=libricemath_ode_capi.so ;;
    Linux-aarch64|Linux-arm64) rid=linux-arm64; file=libricemath_ode_capi.so ;;
    Darwin-x86_64) rid=osx-x64; file=libricemath_ode_capi.dylib ;;
    Darwin-arm64) rid=osx-arm64; file=libricemath_ode_capi.dylib ;;
    MINGW*-x86_64|MSYS*-x86_64) rid=win-x64; file=ricemath_ode_capi.dll ;;
    *) echo "csharp/pack.sh: unknown platform $(uname -s)-$(uname -m)" >&2; exit 1 ;;
  esac
  [ -f "target/release/$file" ] || { echo "csharp/pack.sh: build the C library first (target/release/$file)" >&2; exit 1; }
  native="$out/native"
  rm -rf "$native"
  mkdir -p "$native/$rid/native"
  cp "target/release/$file" "$native/$rid/native/"
fi
native="$(cd "$native" && pwd)"

rm -rf "$out/pkg" "$out/pkgtest" "$out/pkgcache" "$out/empty-feed"
mkdir -p "$out/pkg" "$out/pkgtest" "$out/empty-feed"
# An empty folder is the only restore source, so the pack stays offline.
dotnet pack csharp/src -c Release -p:NativeDir="$native" -o "$out/pkg" --source "$out/empty-feed"
nupkg="$out/pkg/RiceMath.Ode.$version.nupkg"
[ -f "$nupkg" ] || { echo "csharp/pack.sh: $nupkg was not made" >&2; exit 1; }

# Metadata and contents of the package.
python3 -I - "$nupkg" "$version" "$native" <<'PY'
import os, re, sys, zipfile
nupkg, version, native = sys.argv[1:4]
z = zipfile.ZipFile(nupkg)
names = z.namelist()
spec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
def need(cond, msg):
    if not cond:
        sys.exit("csharp/pack.sh: package check failed: " + msg)
need("<id>RiceMath.Ode</id>" in spec, "id")
need(f"<version>{version}</version>" in spec, "version equals Cargo.toml")
need("<authors>Kevin J. Rice</authors>" in spec, "authors")
need('<license type="expression">MIT OR Apache-2.0</license>' in spec, "licence expression")
need(re.search(r'<repository [^>]*url="https://github.com/ricemath/ricemath-ode"', spec), "repository url")
need(re.search(r"<projectUrl>https://ricemath.com/?</projectUrl>", spec), "project url")
need("<readme>README.md</readme>" in spec and "README.md" in names, "readme")
need("<dependency " not in spec, "no package dependency")
need("<tags>" in spec and "</tags>" in spec, "tags")
need(any(n.endswith("/RiceMath.Ode.xml") for n in names), "XML documentation")
for rid in sorted(os.listdir(native)):
    native_dir = os.path.join(native, rid, "native")
    if not os.path.isdir(native_dir):
        continue
    for f in os.listdir(native_dir):
        need(f"runtimes/{rid}/native/{f}" in names, f"native file runtimes/{rid}/native/{f}")
PY

# The bit-exact replay reads the results table. The gate may have written it already.
# When it is missing and cargo is present, make it. A machine with neither still replays
# the committed reference files through the same program.
results="$out/fixture_results.tsv"
if [ ! -s "$results" ] && command -v cargo >/dev/null 2>&1; then
  cargo run --offline --locked -j 2 --quiet -p ricemath-ode-wasm --example fixture_results > "$results.part"
  mv "$results.part" "$results"
fi

# Replay against the package: a local folder is the only package source.
# This library's replay is split across the test sources, so copy every one of them.
cp csharp/tests/*.cs "$out/pkgtest/"
cat > "$out/pkgtest/PackageReplay.csproj" <<XML
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>disable</ImplicitUsings>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <RootNamespace>RiceMathTests</RootNamespace>
    <AssemblyName>RiceMath.Ode.Tests</AssemblyName>
    <RestorePackagesPath>$out/pkgcache</RestorePackagesPath>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="RiceMath.Ode" Version="$version" />
  </ItemGroup>
</Project>
XML
dotnet restore "$out/pkgtest" --source "$out/pkg"
dotnet build "$out/pkgtest" --no-restore -o "$out/pkgtest/out"
dll="$out/pkgtest/out/RiceMath.Ode.Tests.dll"
header="$PWD/capi/include/ricemath_ode.h"
readme="$PWD/csharp/README.md"
if [ -s "$results" ]; then
  dotnet "$dll" "$results" "$header" "$readme"
else
  echo "csharp/pack.sh: no results table on this machine; replaying the committed reference files" >&2
  dotnet "$dll" --package-replay "$header" "$readme"
fi
