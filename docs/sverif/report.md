# SVERIF-2 report: check of release 0.1 against docs/sverif/dod.md

Base commit `f4496b58`. 134 statements. Files: tests/sverif.rs, tools/sverif/fresh_points.py,
tests/sverif/generated/fresh_points.tsv (72 rows of error_norm, hermite, lu_solve, solve; route O, mpmath 1.4.1,
70 digits; all inputs exact in f32 and f64; no row equals a fixture row after rounding).

## Result

No function is missing, stubbed or wrong on the fresh points that were drawn. One binding lacks 15 functions (F1,
grade C). The crate grade is C. 12 statements are yes, 2 are no, the rest are SKIPPED (F4).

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
- F5 (grade B, D7.11): the gate does not end in GATE GREEN on this machine; it fails at the Octave test step, which this row did not touch. See the D7.11 row.
- F4 (grade B): SKIPPED statements. Every statement with SKIPPED in the table was not checked or checked in part.
  Reasons: numpy and scipy are not installed (route X, D2.6, D2.8, D2.20), no network for more than one download
  (the mpmath download into target/sverif-venv worked once; no second download was tried), Go, Python and node
  tests were not run, `cargo public-api` is not installed, and the 40 minute session ended before the other checks.

## Tools missing

numpy and scipy (route X: column `x` of the tsv is `-`, header says `upstream none`); `cargo public-api` (the `pub use`
lines were read instead); `cargo llvm-cov` ran: TOTAL line coverage 95.77 percent, function 99.21 percent (coverage
is not correctness evidence). Tolerances: tests/common helpers were not used (they are built for the fixture replay
and an unused item is a lint error in a new test file); the bound of each row is `k eps scale` with k = 32 or 256
(f64 and f32 alike), and `64 (atol + rtol |o|)` for `solve`, in the range of the k of the fixture rows (1 to 128).

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.2 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.3 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.4 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.5 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.6 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.7 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.8 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.9 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.10 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.11 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.12 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.13 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.14 | no | F2: the root `pub use` lines of src/lib.rs omit `solve_integral`, `solve_fixed_richardson`, `solve_event_dir`, `fd_jacobian`, `rosenbrock23_fd`, `band_lu_*`, `lu_det`, `lu_solve_transpose`, `matrix_norm1`, `lu_rcond1` and the six fixed tableaus; they are reachable by module path only (doc finding) |
| D1.15 | SKIPPED | partly checked: the tests of this row call error_norm, hermite, lu_factor, lu_solve, solve with f32 and f64 (F4) |
| D1.16 | yes | `grep -rnE "todo!|unimplemented!|panic!|unreachable!" src/` printed nothing |
| D1.17 | yes | `ls spec | wc -l` is 22; `grep -L "status: implemented" spec/*.yaml` printed nothing |
| D1.18 | SKIPPED | partly read: `#![forbid(unsafe_code)]` and `no_std` attribute are in src/lib.rs; `cargo build --no-default-features` and Cargo.toml were not checked (see F4) |
| D1.19 | yes | grep of Vec/Box/String/alloc in src/ found one hit, the `ToString` import of a test in src/error.rs |
| D1.20 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.21 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.22 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.23 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.24 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D1.25 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.1 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.2 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.3 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.4 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.5 | SKIPPED | partly checked: `fresh_solve_f64`, `fresh_solve_f32` pass for BS23, DOPRI5, RKF45, CASH_KARP on decay, oscillator, logistic (12 rows per method); the closed-form problems are those of the oracle, not 3 new ones (F4) |
| D2.6 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.7 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.8 | SKIPPED | partly checked: `fresh_error_norm_f64/_f32` pass on 12 fresh rows against route O; route X and route S not run (F4) |
| D2.9 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.10 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.11 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.12 | SKIPPED | partly checked: `fresh_hermite_f64/_f32` pass on 7 fresh rows (inside, at the ends, outside) against route O; route S not run (F4) |
| D2.13 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.14 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.15 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.16 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.17 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.18 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.19 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.20 | SKIPPED | partly checked: `fresh_lu_solve_f64/_f32` pass on n = 1, 2, 3, 4, 6 against `mpmath.lu_solve`; Cramer and numpy not run (F4) |
| D2.21 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.22 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.23 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.24 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D2.25 | SKIPPED | partly checked: `work_len(7,2) = 18` and a work slice one short is `InvalidInput` for `solve` (test `d2_25_...`); the other work_len functions not checked (F4) |
| D2.26 | SKIPPED | partly checked: the f32 fresh rows pass for error_norm, hermite, lu_solve and solve with bound k eps scale (F4) |
| D3.1 | SKIPPED | partly checked: `solve` with NaN, +inf, -inf `t1` is `InvalidInput t1` (test `d3_1_...`); the other 13 functions not checked (F4) |
| D3.2 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.3 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.4 | SKIPPED | partly checked for `solve` (test `d3_4_...`); 4 other functions not checked (F4) |
| D3.5 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.6 | yes | test `d3_6_solve_with_equal_times_keeps_y`: y unchanged, steps = 0 |
| D3.7 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.8 | yes | test `d3_8_too_many_steps_reports_t_inside_span`: `TooManySteps` with t inside (0, 50) |
| D3.9 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.10 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.11 | SKIPPED | partly checked: `lu_factor` of [[1,2],[2,4]] gives `SingularMatrix { column: 1 }` (test `d3_11_...`); six other functions not checked (F4) |
| D3.12 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.13 | SKIPPED | partly checked: `hermite` with t0 = t1 gives NaN (test `d3_13_...`); extrapolation checked by `fresh_hermite_*` at -0.5 and 1.5 steps (F4) |
| D3.14 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.15 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.16 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.17 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.18 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.19 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.20 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.21 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.22 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.23 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.24 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.25 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.26 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D3.27 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.1 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.2 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.3 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.4 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.5 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.6 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.7 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.8 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.9 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.10 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.11 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.12 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.13 | yes | test `d4_13_lu_det_changes_sign_with_row_swap` |
| D4.14 | yes | test `d4_14_error_norm_zero_scale_and_symmetry`: zero for zero err, symmetric, linear |
| D4.15 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.16 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D4.17 | yes | test `d4_17_solve_is_deterministic`: equal bits and equal `Stats` |
| D4.18 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.1 | SKIPPED | header read by grep: 33 function names, each with an `_f32` form not individually compared with the Rust list (F4) |
| D5.2 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.3 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.4 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.5 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.6 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.7 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.8 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.9 | no | F1: go/cgo/odecgo.go lacks SolveIntegral, SolveEventDir, SolveFixedRichardson, RichardsonWorkLen, BandLen, Rosenbrock23FdWorkLen, BandLuFactor, BandLuSolve, LuDet, LuSolveTranspose, BandLuDet, MatrixNorm1, LuRcond1, FdJacobian, Rosenbrock23Fd; go/cgo/doc.go lists them as "Pure Go only". Ignored test `d5_9_go_cgo_has_every_c_function` |
| D5.10 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.11 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.12 | SKIPPED | partly read: capi/tests/replay.rs replays error_norm, hermite, initial_step, lu_factor, lu_solve, rosenbrock23, rosenbrock23_step, solve, solve_dense, solve_event, solve_fixed, solve_with, step only; the other functions are in capi/tests/smoke.c. Go, Python, wasm replay tests were not run (F3, F4) |
| D5.13 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.14 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.15 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.16 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D5.17 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D6.1 | yes | Cargo.toml `[lints]` sets `missing_docs = "deny"` (not an attribute in src/lib.rs); `cargo test` and the gate compile with it |
| D6.2 | SKIPPED | `python3 -I tools/lint/check_fn_docs.py` printed "public function rustdoc sections: ok"; units, range and citation per function not read (F4) |
| D6.3 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D6.4 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D6.5 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D6.6 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D6.7 | yes | `grep -rn "/home/\|/Users/" docs src go python wasm capi README.md` printed nothing outside this row |
| D6.8 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D6.9 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D6.10 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D7.1 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D7.2 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D7.3 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D7.4 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D7.5 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D7.6 | yes | `grep -rn "#\[ignore\|should_panic" tests src`: only the two `should_panic(expected = "failed rows")` of tests/replay_guard.rs; the ignored test of this row has a reason |
| D7.7 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D7.8 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D7.9 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D7.10 | SKIPPED | not checked in this row: time limit of the session (F4) |
| D7.11 | no | `bash tools/gate.sh` with run-local folders exits 1 in the step "MATLAB: mkoctfile --mex build and Octave tests" (the Octave run prints "2493 R lines, 30 functions, 0 differences" and then fails); every earlier step passed, among them fmt, clippy, the lint standard, `cargo test` (tests/sverif.rs: 19 passed, 1 ignored). This row changed no file of matlab/; cause not investigated (F5). No `allow(` check was run |

SVERIF: C 2026-12-06 f4496b58
