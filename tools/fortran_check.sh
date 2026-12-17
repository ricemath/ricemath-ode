#!/usr/bin/env bash
# Fortran package (fortran/): build with fpm against the C library, run the tests and the example.
# tools/gate.sh runs this file. fpm and gfortran must be on PATH.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --offline --locked -j 2 --release -p ricemath-ode-capi
FC_BIN=$(command -v gfortran || command -v x86_64-conda-linux-gnu-gfortran)
export FPM_FC="$FC_BIN"
export LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export RICEMATH_ODE_FIXTURES="$PWD/tests/fixtures/cases.tsv"
LIBS="-L$PWD/target/release -l:libricemath_ode_capi.a -ldl -lpthread -lm"
FLAGS="-Wall -Wextra -Werror -std=f2018"
mkdir -p target/fortran
cd fortran
fpm build --flag "$FLAGS" --link-flag "$LIBS"
fpm test --flag "$FLAGS" --link-flag "$LIBS"
fpm run --example example --flag "$FLAGS" --link-flag "$LIBS" \
  > ../target/fortran/example.actual
cd ..
awk '/^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' fortran/README.md \
  > target/fortran/example.expected
diff -u target/fortran/example.expected target/fortran/example.actual
