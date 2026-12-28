#!/usr/bin/env bash
# Swift package gate: generator check, build, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "error: Swift gate: $*" >&2; exit 1; }
export CARGO_NET_OFFLINE=true

echo "== Swift: generated files"
python3 -I tools/gen_swift.py --check

echo "== Swift: C library and replay data"
cargo build --release --offline --locked -p ricemath-ode-capi
rm -rf target/swift
mkdir -p target/swift/page
cargo run --offline --locked -j 2 --quiet -p ricemath-ode-wasm --example fixture_results > target/swift/fixture_results.tsv
[ -s target/swift/fixture_results.tsv ] || fail "the replay data is empty"
LIB_DIR="$PWD/target/release"
FLAGS=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")

echo "== Swift: build"
swift build "${FLAGS[@]}"

echo "== Swift: tests"
export RICEMATH_ODE_RESULTS="$PWD/target/swift/fixture_results.tsv"
swift test "${FLAGS[@]}" 2>&1 | tee target/swift/test.log
grep -qE "error:|with [1-9][0-9]* failures?" target/swift/test.log && fail "a test failed"
grep -qi "skipped" target/swift/test.log && fail "a test was skipped"
RAN="$(grep -E "^[[:space:]]*Executed [0-9]+ tests?," target/swift/test.log | tail -n 1 | sed -E 's/^[[:space:]]*Executed ([0-9]+) tests?,.*/\1/')"
[ -n "$RAN" ] && [ "$RAN" -gt 0 ] || fail "no XCTest test was executed"
echo "Swift: $RAN tests executed"

echo "== Swift: example of the page"
block() { awk -v kind="$1" -v want="$2" '$0 == "```" kind { n++; if (n == want) { on = 1; next } } $0 == "```" { on = 0 } on { print }' swift/README.md; }
block swift 1 > target/swift/page/main.swift
[ -s target/swift/page/main.swift ] || fail "no Swift example on the page"
block text 1 > target/swift/page/expected.txt
[ -s target/swift/page/expected.txt ] || fail "no output text on the page"
diff target/swift/page/main.swift swift/Sources/RiceMathOdeExample/main.swift || fail "the example program differs from the page"
swift run "${FLAGS[@]}" RiceMathOdeExample > target/swift/page/actual.txt
diff target/swift/page/expected.txt target/swift/page/actual.txt || fail "the example output differs from the page"
echo "Swift gate: all checks passed"
