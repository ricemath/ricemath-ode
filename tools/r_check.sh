#!/usr/bin/env bash
# R package (r/): build and install into target/r/lib, then the testthat tests.
# tools/gate.sh runs this file. R, Rscript and testthat must be on PATH.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --offline --locked -j 2 --release -p ricemath-ode-capi
mkdir -p target/r/lib
cargo run --offline --locked -j 2 --quiet -p ricemath-ode-wasm --example fixture_results > target/r/fixture_results.tsv
export RICEMATH_ODE_INCLUDE="$PWD/capi/include" RICEMATH_ODE_LIB_DIR="$PWD/target/release"
export R_LIBS="$PWD/target/r/lib${R_LIBS:+:$R_LIBS}"
R CMD INSTALL --preclean --clean --library=target/r/lib r
RICEMATH_ODE_RESULTS="$PWD/target/r/fixture_results.tsv" Rscript -e \
  'testthat::test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
