KEY_TAIL: SVERIF-FIX-1-GO-CGO-MISSING-FUNCTIONS
TITLE: Go cgo: add the 15 functions that the C header declares
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D5.9). Turn on the ignored test `d5_9_go_cgo_has_every_c_function` of tests/sverif.rs: go/cgo/odecgo.go must have SolveIntegral, SolveEventDir, SolveFixedRichardson, RichardsonWorkLen, BandLen, Rosenbrock23FdWorkLen, BandLuFactor, BandLuSolve, LuDet, LuSolveTranspose, BandLuDet, MatrixNorm1, LuRcond1, FdJacobian, Rosenbrock23Fd (f64 and f32). Files it may change: go/cgo/*.go, go/cgo/doc.go, docs/go.md, tests/sverif.rs (remove the `#[ignore]` line only). Pass when: `cargo test --offline --test sverif -- --ignored` passes and `tools/gate.sh` exits 0 with the last line GATE GREEN.
CRITERIA:
1. Given go/cgo/odecgo.go, when the C header names are compared with its functions, then every C function has a Go cgo function.
2. Given the 15 new functions, when each is called with a fresh point of tests/sverif/generated/fresh_points.tsv style inputs, then it equals the pure Go result.
3. Given a bad input, when a new function is called, then the error variant equals that of the pure Go function.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-2-REPLAY-AND-ROOT-EXPORTS
TITLE: Replay tests for the remaining C functions and root re-exports
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2 (D1.14) and F3 (D5.12). Add the missing functions to the `pub use` lines of src/lib.rs (solve_integral, solve_fixed_richardson, solve_event_dir, fd_jacobian, rosenbrock23_fd, band_lu_*, lu_det, lu_solve_transpose, matrix_norm1, lu_rcond1, the six fixed tableaus) or document the module path in each doc; extend capi/tests/replay.rs with the functions that only smoke.c covers. Files it may change: src/lib.rs, capi/tests/replay.rs, tests/*.rs. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given src/lib.rs, when a scratch example imports each function by `ricemath_ode::name`, then it compiles.
2. Given capi/tests/replay.rs, when it runs, then it replays every function of the C header with a fixture or tests/data row.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-3-SKIPPED-CHECKS
TITLE: Run the statements that SVERIF-2 had to skip
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4. Check the SKIPPED statements of docs/sverif/report.md with numpy and scipy installed: route X (D2.6, D2.8, D2.20), the other 13 functions of D3.1 and D3.2, D3.11, D2.25, the binding checks D5.13 to D5.16, and D6.2 to D6.4. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given numpy and scipy, when tools/sverif/fresh_points.py runs, then column `x` of the tsv holds upstream values and the header names the scipy version.
2. Given the new tests, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
3. Given the report, when it is read, then each statement that was SKIPPED has yes, no or a new SKIPPED reason.
