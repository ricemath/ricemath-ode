#!/usr/bin/env bash
# Run from the repository root. Keep Ada outputs in target/.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }

export RICEMATH_ODE_ADA_OBJ="$PWD/target/ada"
step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -j2 -P ada/ricemath_ode.gpr -p -q
else echo "SKIPPED: gprbuild"; fi
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_ode.gpr
else echo "SKIPPED: gnatformat"; fi
step "Ada: gnatcheck"
if command -v gnatcheck >/dev/null 2>&1; then
  gnatcheck -P ada/ricemath_ode.gpr -rules -from=ada/gnatcheck.rules
else echo "SKIPPED: gnatcheck"; fi
step "Ada: gnatprove level 2, silver, on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_ode.gpr --level=2 --mode=silver --warnings=error -q
else echo "SKIPPED: gnatprove"; fi
step "Ada: AUnit tests for Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1 && gprls -P ada/tests/ricemath_ode_tests.gpr >/dev/null 2>&1; then
  gprbuild -j2 -P ada/tests/ricemath_ode_tests.gpr -p -q
  "$RICEMATH_ODE_ADA_OBJ/bin/test_runner"
else echo "SKIPPED: AUnit"; fi
step "Ada: the build left no file under ada/"
test -z "$(find ada -type f \( -name '*.o' -o -name '*.ali' -o -name '*.bexch' -o -name '*.a' -o -name 'b__*' \) -print -quit)" || fail "the Ada build left a file under ada/"
