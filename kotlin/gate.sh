#!/usr/bin/env bash
# Kotlin package gate: generator check, build, coverage, replay, errors, page and page example.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "error: Kotlin gate: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
KOTLINC_REAL="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || fail "kotlin-stdlib.jar is not in ../lib beside $KOTLINC_REAL"
export CARGO_NET_OFFLINE=true

echo "== Kotlin: generated files"
python3 -I tools/gen_kotlin.py --check

echo "== Kotlin: C library and replay data"
cargo build --release --offline --locked -p ricemath-ode-capi
rm -rf target/kotlin
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/page
cargo run --offline --locked -j 2 --quiet -p ricemath-ode-wasm --example fixture_results > target/kotlin/fixture_results.tsv
LIB="$PWD/target/release/libricemath_ode_capi.so"

echo "== Kotlin: compile"
javac --release 22 -parameters -d target/kotlin/java java/src/main/java/com/ricemath/ode/*.java
kotlinc -Werror -jvm-target 22 -java-parameters -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/ode/kotlin/*.kt kotlin/src/test/kotlin/*.kt
CP="target/kotlin/java:target/kotlin/classes:$STDLIB"
run() { java --enable-native-access=ALL-UNNAMED -Dricemath.ode.lib="$LIB" -cp "$1" "${@:2}"; }

echo "== Kotlin: tests"
run "$CP" com.ricemath.ode.kotlin.TestMainKt coverage
run "$CP" com.ricemath.ode.kotlin.TestMainKt replay target/kotlin/fixture_results.tsv
run "$CP" com.ricemath.ode.kotlin.TestMainKt errors
run "$CP" com.ricemath.ode.kotlin.TestMainKt page

echo "== Kotlin: example of the page"
block() { awk -v kind="$1" -v want="$2" '$0 == "```" kind { n++; if (n == want) { on = 1; next } } $0 == "```" { on = 0 } on { print }' kotlin/README.md; }
block kotlin 1 > target/kotlin/page/Example.kt
[ -s target/kotlin/page/Example.kt ] || fail "no Kotlin example on the page"
block text 1 > target/kotlin/page/expected.txt
kotlinc -Werror -jvm-target 22 -cp "$CP" -d target/kotlin/page target/kotlin/page/Example.kt
run "target/kotlin/page:$CP" ExampleKt > target/kotlin/page/actual.txt
diff target/kotlin/page/expected.txt target/kotlin/page/actual.txt || fail "the example output differs from the page"
# The error example is the second Kotlin block; wrap it in main.
{
  echo "import com.ricemath.ode.kotlin.*"
  echo "fun main() {"
  block kotlin 2
  echo "}"
} > target/kotlin/page/ErrorExample.kt
block text 2 > target/kotlin/page/expected2.txt
kotlinc -Werror -jvm-target 22 -cp "$CP" -d target/kotlin/page target/kotlin/page/ErrorExample.kt
run "target/kotlin/page:$CP" ErrorExampleKt > target/kotlin/page/actual2.txt
diff target/kotlin/page/expected2.txt target/kotlin/page/actual2.txt || fail "the error example output differs from the page"
echo "Kotlin gate: all checks passed"
