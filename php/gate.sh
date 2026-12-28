#!/usr/bin/env bash
# Gate of the PHP package: generated files up to date, build the C library, replay, tests, page.
set -euo pipefail
here="${BASH_SOURCE[0]}"
case "$here" in */*) here="${here%/*}" ;; *) here=. ;; esac
cd "$here/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
fail() { echo "PHP gate: $*" >&2; exit 1; }
php -r 'exit(version_compare(PHP_VERSION, "8.2.0", ">=") ? 0 : 1);' || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail 'the PHP extension ffi is not loaded'
python3 -I tools/gen_php.py --check
echo "== PHP: build the C library and the replay data"
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-ode-capi
mkdir -p target/php
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-ode-wasm --example fixture_results > target/php/fixture_results.tsv
LIB="$PWD/target/release/libricemath_ode_capi.so"
case "$(uname -s)" in Darwin) LIB="$PWD/target/release/libricemath_ode_capi.dylib" ;; esac
[ -f "$LIB" ] || fail "the C library was not built: $LIB"
export RICEMATH_ODE_LIB="$LIB"
echo "== PHP: syntax"
find php -name '*.php' -print0 | xargs -0 -n 1 php -l >/dev/null
echo "== PHP: tests"
for t in coverage errors loader page; do
  php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$t.php"
done
php -d ffi.enable=1 -d error_reporting=-1 php/tests/replay.php target/php/fixture_results.tsv
echo "PHP gate: ok"
