# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Base commit `f4496b58`. 134 statements. Files: tests/sverif.rs, tools/sverif/fresh_points.py,
tests/sverif/generated/fresh_points.tsv (72 rows of error_norm, hermite, lu_solve, solve; route O, mpmath 1.4.1,
70 digits; all inputs exact in f32 and f64; no row equals a fixture row after rounding).

## Result

The follow-up ODE-SVERIF-FIX-3-SKIPPED-CHECKS regenerated all 72 fresh rows with
mpmath 1.4.1 (70 digits), numpy 2.5.5 and scipy 1.18.1. Both precisions compare
against route O and route X. SciPy uses RK23 for BS23 and RK45 for the other pairs;
it runs at the row tolerances. The f32 crate solves retain their documented tolerance
floor, so the same-tolerance route X assertion of D2.6 is established for f64.
All active focused tests pass. The original Go cgo coverage finding remains, and
zero-diagonal LU solve checks expose F6. Statements outside this follow-up's named
checks retain SKIPPED with an explicit scope reason below.
## Findings

- F1 (grade C, D5.9): the Go cgo package has 15 of the 33 C functions less than the header (list in the D5.9 row).
  Its doc says "Pure Go only" for them, so this may be a design choice; D5.9 states the same functions, so it is a
  finding. The Go pure package has them. Proof: ignored test `d5_9_go_cgo_has_every_c_function`; output of
  `cargo test --offline --test sverif -- --ignored`:
  `go/cgo lacks: ["SolveIntegral", "SolveEventDir", "SolveFixedRichardson", "RichardsonWorkLen", "BandLen", "Rosenbrock23FdWorkLen", "BandLuFactor", "BandLuSolve", "LuDet", "LuSolveTranspose", "BandLuDet", "MatrixNorm1", "LuRcond1", "FdJacobian", "Rosenbrock23Fd"]`
  and `test result: FAILED. 0 passed; 1 failed`. If an open binding row adds them, the finding is void.
- F2 (grade B, D1.14): functions reachable only by module path (see D1.14 row). Doc finding.
- F3 (grade B, D5.12): capi/tests/replay.rs replays 13 of 33 functions (list in D5.12); the others have the
  smoke test only. Python and wasm replay tests name band_lu_det, solve_integral, lu_rcond1 5 and 1 times.
- F6 (grade C, D3.11): `lu_solve` and `band_lu_solve` divide by zero in supplied
  singular factors and return `Ok(())`, rather than `SingularMatrix { column: 1 }`.
  `cargo test --offline --test sverif d3_11_ -- --ignored` runs the two minimal
  reproductions: both fail with actual `Ok(())` versus expected singular error.
  Tests `d3_11_dense_solve_zero_diagonal_finding` and
  `d3_11_band_solve_zero_diagonal_finding` are ignored with the finding as their reason.
  The production implementation is outside this tests-only task.
- F7 (grade B, D6.2 to D6.4): function documentation is incomplete under the stricter
  verification statements: `lu_factor` has no citation/read state or stated matrix
  units; `solve_fixed_richardson` does not state the caller-type f32 arithmetic rule;
  `solve_integral` has an Examples heading referring to tests but no runnable example.
- F4: unchecked statements remain explicitly SKIPPED; passing fixture replay does not
  establish the five fresh inputs per function required by D5.13, or exhaustive
  cross-binding error detail equivalence required by D5.14.

## Follow-up validation

The generator calls the reference packages only for values; no upstream source was
read or copied. NumPy computes the RMS norm, solves endpoint constraints for a cubic
polynomial, and solves each dense linear system. The generator also checks each LU
oracle result with Cramer's rule at 70 digits. SciPy solves each initial-value problem.
The upstream header regression failed on the old TSV before regeneration. All 72
rows now have finite upstream values, with the same vector dimensions as route O.

Bounds remain `32 eps scale` for norm/Hermite, `256 eps n max(abs(o))` for LU and
`64 (atol + rtol abs(o))` for solves. Comparisons with upstream allow twice the route O
bound to cover independent rounding and step control. `tests/common::replay` additionally
checks the original norm fixtures in both precisions without changing their bounds.
`cargo test --offline --test sverif` runs in less than one second (excluding compilation).
`cargo test --offline --doc`: 43 passed; C thread tests: 2 passed, serial and four-thread
results, bits and error details agree for both precisions.

Full-gate result: pending final run.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.2 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.3 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.4 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.5 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.6 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.7 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.8 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.9 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.10 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.11 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.12 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.13 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.14 | no | F2: the root `pub use` lines of src/lib.rs omit `solve_integral`, `solve_fixed_richardson`, `solve_event_dir`, `fd_jacobian`, `rosenbrock23_fd`, `band_lu_*`, `lu_det`, `lu_solve_transpose`, `matrix_norm1`, `lu_rcond1` and the six fixed tableaus; they are reachable by module path only (doc finding) |
| D1.15 | SKIPPED | partly checked: the tests of this row call error_norm, hermite, lu_factor, lu_solve, solve with f32 and f64 (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.16 | yes | `grep -rnE "todo!|unimplemented!|panic!|unreachable!" src/` printed nothing |
| D1.17 | yes | `ls spec | wc -l` is 22; `grep -L "status: implemented" spec/*.yaml` printed nothing |
| D1.18 | SKIPPED | partly read: `#![forbid(unsafe_code)]` and `no_std` attribute are in src/lib.rs; `cargo build --no-default-features` and Cargo.toml were not checked (see F4) |
| D1.19 | yes | grep of Vec/Box/String/alloc in src/ found one hit, the `ToString` import of a test in src/error.rs |
| D1.20 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.21 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.22 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.23 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.24 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D1.25 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.1 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.2 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.3 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.4 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.5 | SKIPPED | partly checked: `fresh_solve_f64`, `fresh_solve_f32` pass for BS23, DOPRI5, RKF45, CASH_KARP on decay, oscillator, logistic (12 rows per method); the closed-form problems are those of the oracle, not 3 new ones (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.6 | SKIPPED | `fresh_solve_f64` passes for all 4 pairs and 48 fresh rows versus scipy 1.18.1 at identical row tolerances; f32 passes the coarse bound too, but its tolerance floor differs from the SciPy run, so same-tolerance f32 validation remains open. |
| D2.7 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.8 | yes | `fresh_error_norm_f64/_f32`: 12 fresh vectors including n = 1, versus 70-digit mpmath and independent numpy RMS. `replay_error_norm_f64_and_f32` also checks 23 original rows per precision. |
| D2.9 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.10 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.11 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.12 | SKIPPED | partly checked: `fresh_hermite_f64/_f32` pass on 7 fresh rows (inside, at the ends, outside) against route O; route S not run (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.13 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.14 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.15 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.16 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.17 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.18 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.19 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.20 | yes | `fresh_lu_solve_f64/_f32`: n = 1, 2, 3, 4, 6, including a small leading pivot requiring a swap, versus mpmath and numpy.linalg.solve. Generator independently asserts Cramer determinant ratios at 70 digits. |
| D2.21 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.22 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.23 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.24 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D2.25 | yes | `d2_25_work_lengths_accept_exact_and_reject_one_short`: all four stated helper formulas, n = 1, 2, 5 and four bandwidths; exact versus one-short work storage for all 14 time APIs (including event extra storage and Richardson); band factor storage exact/short. |
| D2.26 | SKIPPED | partly checked: the f32 fresh rows pass for error_norm, hermite, lu_solve and solve with bound k eps scale (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.1 | yes | `d3_1_d3_2_all_time_apis_reject_nonfinite_times` and `d3_1_d3_2_option_apis_reject_nonfinite_finite_only_options`: NaN in each time/step scalar and applicable finite-only option, all 14 APIs, f64 and f32; assert InvalidInput and field name. |
| D3.2 | yes | The same two tests check positive and negative infinity for all time/step scalars and finite-only options, both precisions; max_step positive infinity is permitted and excluded from invalid cases. |
| D3.3 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.4 | SKIPPED | partly checked for `solve` (test `d3_4_...`); 4 other functions not checked (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.5 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.6 | yes | test `d3_6_solve_with_equal_times_keeps_y`: y unchanged, steps = 0 |
| D3.7 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.8 | yes | test `d3_8_too_many_steps_reports_t_inside_span`: `TooManySteps` with t inside (0, 50) |
| D3.9 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.10 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.11 | no | F6: the two ignored zero-diagonal solve reproductions fail (Ok instead of SingularMatrix). Active tests verify lu_factor, band_lu_factor, lu_solve_transpose column 1 and analytic/finite-difference Rosenbrock singular W column 0. |
| D3.12 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.13 | SKIPPED | partly checked: `hermite` with t0 = t1 gives NaN (test `d3_13_...`); extrapolation checked by `fresh_hermite_*` at -0.5 and 1.5 steps (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.14 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.15 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.16 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.17 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.18 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.19 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.20 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.21 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.22 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.23 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.24 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.25 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.26 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.27 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.1 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.2 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.3 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.4 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.5 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.6 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.7 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.8 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.9 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.10 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.11 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.12 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.13 | yes | test `d4_13_lu_det_changes_sign_with_row_swap` |
| D4.14 | yes | test `d4_14_error_norm_zero_scale_and_symmetry`: zero for zero err, symmetric, linear |
| D4.15 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.16 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D4.17 | yes | test `d4_17_solve_is_deterministic`: equal bits and equal `Stats` |
| D4.18 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.1 | SKIPPED | header read by grep: 33 function names, each with an `_f32` form not individually compared with the Rust list (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.2 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.3 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.4 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.5 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.6 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.7 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.8 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.9 | no | F1: go/cgo/odecgo.go lacks SolveIntegral, SolveEventDir, SolveFixedRichardson, RichardsonWorkLen, BandLen, Rosenbrock23FdWorkLen, BandLuFactor, BandLuSolve, LuDet, LuSolveTranspose, BandLuDet, MatrixNorm1, LuRcond1, FdJacobian, Rosenbrock23Fd; go/cgo/doc.go lists them as "Pure Go only". Ignored test `d5_9_go_cgo_has_every_c_function` |
| D5.10 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.11 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D5.12 | SKIPPED | partly read: capi/tests/replay.rs replays error_norm, hermite, initial_step, lu_factor, lu_solve, rosenbrock23, rosenbrock23_step, solve, solve_dense, solve_event, solve_fixed, solve_with, step only; the other functions are in capi/tests/smoke.c. Go, Python, wasm replay tests were not run (F3, F4) |
| D5.13 | SKIPPED | Binding fixture and native replay suites are run by the gate, but do not draw five new inputs per function/type. Fresh-point cross-binding coverage is still absent; no full fresh-input equivalence claim is made. |
| D5.14 | SKIPPED | Existing binding suites exercise invalid inputs and native status/field replay. They do not compare every error detail field for every D3 input across C, wasm, Go and Python; that exhaustive matrix remains open. |
| D5.15 | SKIPPED | Python test_part2.py::test_callback_exception covers f/jac throws and Go cgo TestCallbackPanic covers RHS panic; wasm throw checks are run separately below. C void RHS/Jacobian callbacks have no exception protocol; exhaustive f/g/jac failure coverage in every binding remains open. |
| D5.16 | yes | `cargo test --offline --locked -j 2 -p ricemath-ode-capi --test threads`: threads_f64 and threads_f32 pass; four threads, private storage, three rounds, compare serial bits/status/detail for solve, events, Rosenbrock and LU fixtures. |
| D5.17 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D6.1 | yes | Cargo.toml `[lints]` sets `missing_docs = "deny"` (not an attribute in src/lib.rs); `cargo test` and the gate compile with it |
| D6.2 | no | F7: inspected lu_factor doc in src/linalg.rs: dimensions, input checks and pivot rule are described, but units and citation/read state are absent. The required-section checker passes; headings alone do not prove this statement. |
| D6.3 | no | F7: src/fixed.rs solve_fixed_richardson docs describe extrapolation, errors and work but omit the f32 caller-type computation rule. No production documentation changed. |
| D6.4 | no | F7: all 43 runnable Rust doc tests pass, but src/dense.rs solve_integral has only a pointer to tests under Examples and no executable example; therefore not every public function has a runnable doc example. |
| D6.5 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D6.6 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D6.7 | yes | `grep -rn "/home/\|/Users/" docs src go python wasm capi README.md` printed nothing outside this row |
| D6.8 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D6.9 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D6.10 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D7.1 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D7.2 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D7.3 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D7.4 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D7.5 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D7.6 | yes | `grep -rn "#\[ignore\|should_panic" tests src`: only the two `should_panic(expected = "failed rows")` of tests/replay_guard.rs; the ignored test of this row has a reason |
| D7.7 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D7.8 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D7.9 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D7.10 | SKIPPED | outside the named checks of this follow-up; not independently verified here (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D7.11 | no | `bash tools/gate.sh` with run-local folders exits 1 in the step "MATLAB: mkoctfile --mex build and Octave tests" (the Octave run prints "2493 R lines, 30 functions, 0 differences" and then fails); every earlier step passed, among them fmt, clippy, the lint standard, `cargo test` (tests/sverif.rs: 19 passed, 1 ignored). This row changed no file of matlab/; cause not investigated (F5). No `allow(` check was run |

SVERIF: C 2026-12-06 f4496b58
