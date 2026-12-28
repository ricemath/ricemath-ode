#!/usr/bin/env bash
# Visual Basic gate: build the C library, replay, tests, and the example on the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "error: Visual Basic gate: $*" >&2; exit 1; }
export CARGO_NET_OFFLINE=true
ROOT="$PWD"
LIB="$ROOT/target/release/libricemath_ode_capi.so"
NOSRC="$ROOT/target/vb/nosrc"

block() {
  awk -v kind="$1" -v want="$2" '$0 == "```" kind { n++; if (n == want) { on = 1; next } } $0 == "```" { on = 0 } on { print }' vb/README.md
}

compile_page() {
  local dir="$1"
  local asm="$2"
  mkdir -p "$dir"
  cat > "$dir/Page.vbproj" <<EOF
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <AssemblyName>${asm}</AssemblyName>
    <OptionStrict>On</OptionStrict>
    <OptionExplicit>On</OptionExplicit>
    <OptionInfer>On</OptionInfer>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="${ROOT}/csharp/src/RiceMath.Ode.csproj" />
  </ItemGroup>
</Project>
EOF
  dotnet restore "$dir/Page.vbproj" -p:RestoreSources="$NOSRC"
  dotnet build "$dir/Page.vbproj" -c Release --no-restore -warnaserror
}

echo "== Visual Basic: C library"
cargo build --release --offline --locked -p ricemath-ode-capi
[ -f "$LIB" ] || fail "the C library was not built"

echo "== Visual Basic: replay data"
mkdir -p target/vb
cargo run --offline --locked -j 2 --quiet -p ricemath-ode-wasm --example fixture_results > target/vb/fixture_results.tsv
[ -s target/vb/fixture_results.tsv ] || fail "replay data is empty"

echo "== Visual Basic: restore and build"
mkdir -p "$NOSRC"
if [ -n "$(ls -A "$NOSRC")" ]; then
  fail "target/vb/nosrc is not an empty package source"
fi
for proj in vb/example/Example.vbproj vb/tests/RiceMath.Ode.Vb.Tests.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$NOSRC"
  dotnet build "$proj" -c Release --no-restore -warnaserror
done

echo "== Visual Basic: tests"
RICEMATH_ODE_LIB="$LIB" dotnet target/vb/bin/RiceMath.Ode.Vb.Tests/release/RiceMath.Ode.Vb.Tests.dll target/vb/fixture_results.tsv vb/README.md

echo "== Visual Basic: example project"
RICEMATH_ODE_LIB="$LIB" dotnet target/vb/bin/Example/release/RiceMath.Ode.Example.dll > target/vb/example-actual.txt

echo "== Visual Basic: example of the page"
mkdir -p target/vb/page target/vb/page-error
block vb 1 > target/vb/page/Program.vb
[ -s target/vb/page/Program.vb ] || fail "no Visual Basic example on the page"
block text 1 > target/vb/page/expected.txt
diff -u vb/example/Program.vb target/vb/page/Program.vb || fail "the example on the page differs from vb/example/Program.vb"
compile_page target/vb/page RiceMath.Ode.PageExample
RICEMATH_ODE_LIB="$LIB" dotnet target/vb/page/bin/Release/net10.0/RiceMath.Ode.PageExample.dll > target/vb/page/actual.txt
diff -u target/vb/page/expected.txt target/vb/page/actual.txt || fail "the example output differs from the page"
diff -u target/vb/page/expected.txt target/vb/example-actual.txt || fail "the example project output differs from the page"

echo "== Visual Basic: error example of the page"
block vb 2 > target/vb/page-error/Program.vb
[ -s target/vb/page-error/Program.vb ] || fail "no error example on the page"
block text 2 > target/vb/page-error/expected.txt
compile_page target/vb/page-error RiceMath.Ode.PageError
RICEMATH_ODE_LIB="$LIB" dotnet target/vb/page-error/bin/Release/net10.0/RiceMath.Ode.PageError.dll > target/vb/page-error/actual.txt
diff -u target/vb/page-error/expected.txt target/vb/page-error/actual.txt || fail "the error example output differs from the page"
echo "Visual Basic gate: all checks passed"
