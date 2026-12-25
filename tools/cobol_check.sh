#!/usr/bin/env bash
# COBOL binding (cobol/): compile each test of cobol/tests with cobc (GnuCOBOL 3 or later)
# against the static C library of target/release and run it. tools/gate.sh runs this file.
# A missing cobc is an error, never a skip.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cobc >/dev/null 2>&1 || { echo "required tool cobc is not installed" >&2; exit 1; }
cobc_major=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\..*/\1/p')
[ "${cobc_major:-0}" -ge 3 ] || { echo "cobc must be GnuCOBOL 3 or later" >&2; exit 1; }
cargo build --offline --locked -j 2 --release -p ricemath-ode-capi
export RICEMATH_ODE_FIXTURES="$PWD/tests/fixtures/cases.tsv"
mkdir -p target/cobol
count=0
for src in cobol/tests/*.cob; do
  name=$(basename "$src" .cob)
  cobc -x -free -Wall -I cobol/copy -o "target/cobol/$name" "$src" \
    -Ltarget/release -l:libricemath_ode_capi.a -ldl -lpthread -lm
  "target/cobol/$name"
  count=$((count + 1))
done
[ "$count" -gt 0 ] || { echo "no COBOL test found in cobol/tests" >&2; exit 1; }
echo "COBOL: $count test program(s) passed"
