# SVERIF report: recheck 2

Recheck date: 2026-12-07. Base commit `d9cdcb1f389fd5eefbb605f062e8e1361f3f1e99`. All 134 original statement ids retained.
This is an evidence audit; no implementation, spec, original fixture or shared replay helper changed.

## Result

Grade B after recheck 2. F6 (singular solves) and F7 (documentation) are closed: their former ignored
regressions now run and pass. F4 stays open at grade B: the statements marked SKIPPED or no below still
lack the requested fresh-point, exhaustive-input, binding or audit evidence. No production code was changed.

## Findings

- F1 (closed, formerly C, D5.9): `d5_9_go_cgo_has_every_c_function` passes; the 15 missing generic wrappers are present, covering both precisions.
- F2 (closed, formerly B, D1.14): `tests/root_exports.rs::root_imports_compile` passes all extension imports.
- F3 (closed, formerly B, C part of D5.12): `cargo test --offline --locked -j 2 -p ricemath-ode-capi --test replay` passes all 20 replay tests, including extensions and helpers in both precisions. Wider binding inventory remains F4.
- F4 (open, grade B; recheck 2: still open, remaining rows itemized in the table and in followups.md): incomplete fresh oracle/property/binding evidence and audit gaps are itemized as SKIPPED or no below. Installed packages remove the old missing-tool reason, but cannot substitute for missing test harnesses.
  Criterion defects (recheck 3: each is yes against its approved disposition): D1.21 stale finite-difference scope; D2.24 reciprocal inequality reversed; D3.5 disallows valid zero rtol; D3.20 requests overflow for a finite result; D7.5 contradicts row-specific bounds. These require clarification of verification text, not numerical changes.
  Concrete audit gaps: D6.5 missing provenance citation inventory; D6.9 validation report omits extension functions. Follow-ups group the remaining evidence by core, bindings and audit.
- F5 (closed, prior gate/cache issue): no new production fix proposed; final gate evidence is recorded below.
- F6 (closed, formerly C, D3.11): `d3_11_dense_solve_zero_diagonal_finding` and `d3_11_band_solve_zero_diagonal_finding` run without ignore and pass (SingularMatrix column 1); `d3_11_dense_and_band_solve_report_zero_pivot` and `d3_11_rosenbrock_drivers_report_singular_w` pass too.
- F7 (closed, formerly B, D6.2-D6.4, D6.6): `d6_2_lu_factor_documents_units_and_citation`, `d6_3_richardson_documents_f32_computation` and `d6_4_integral_has_runnable_example` run without ignore and pass; docs/python.md now names solve_integral, solve_event_dir and solve_fixed_richardson and the error mapping.

- F8 (resolved, grade B, D7.11; see the dispositions below; the text after this is the original finding): the required run-local TMPDIR conflicts with MATLAB package testing. `matlab/tests/test_pkg.m` fails with `Package output must be outside the checkout`; the full gate exits 1 before Excel/XLL. The same Octave command repeated with an explicit count reports one failed block. No protected test, packaging helper or gate was modified.

## Recheck commands and evidence

Recheck 2 (2026-12-07): `cargo test --offline --test sverif`: 65 passed, 0 ignored, 0 failed (0.38 s).
No `#[ignore]` remains in tests/sverif.rs; the fix rows turned on all five former ignored regressions.
Default isolated Python still cannot import mpmath; the approved oracle environment (mpmath 1.4.1, scipy 1.18.1)
runs `-I tools/sverif/fresh_points.py` and prints `312 rows, upstream 1.18.1`. The committed TSV had been written with
mpmath 1.3.0 and scipy 1.16.3; the rerun rewrites its header and the upstream (route X) columns of 138 solve, solve_eff,
lu_solve, lu_solve_t and lu_det rows. The regenerated TSV is committed, and all 65 tests pass against it.
Recheck 2 configured gate (run-local TMPDIR and XDG_CACHE_HOME, as below): exit 0, last line `GATE GREEN`.
The text below this paragraph is the recheck 1 record.

Commands run with `nice -n 10` and Cargo `--offline --locked -j 2` where applicable.
`cargo test --test sverif`: initial 27 passed, 2 ignored, 0 failed (0.04 s).
`cargo test --test sverif d3_11_ -- --ignored`: 0 passed, 2 failed (0.00 s), both actual `Ok(())`.
`cargo test --test sverif d6_ -- --ignored`: 0 passed, 3 failed (0.00 s), doc gaps above.
The report-consistency regression first failed on the stale F1 status; it is updated with this report.
`cargo test --test sverif d3_20_growth_case_is_finite_in_both_precisions`: 1 passed (0.00 s).

Default isolated Python cannot import mpmath. The approved oracle environment imports
mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1. With that interpreter, `-I tools/sverif/fresh_points.py`
prints `72 rows, upstream 1.18.1`; the generated TSV is unchanged. No upstream source was read.
Route O is 70 digits; norm/Hermite/LU/SciPy IVP route X comparisons retain their existing bounds.
The generator now also checks seven Hermite route O values against independent route S Newton form.
`formulas.check_tableaux()` passes the five original exact-rational tableaus (4/17/17/17/8 trees).
`formulas.rosenbrock_order_check()` reports local slopes logistic 3.001 and gaussian 3.002.
`dir(scipy.integrate)` confirms the named SciPy APIs, including RK23/RK45, LSODA and solve_bvp.

Final focused run: 29 passed, 5 ignored, 0 failed (0.06 s); root import test: 1 passed.
C replay: 20 passed (4.35 s); C thread tests: 2 passed (5.84 s), serial/four-thread bits and details agree.
Final configured gate: exit 1 at the Octave suite; no GATE GREEN.
Invocation: `mkdir -p target/sverif-tmp target/sverif-cache`, then
`TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`.
Rust workspace/no_std/clippy/rustdoc/microcontroller, C smoke/examples, Go pure/cgo race and cross builds,
wasm types/2,493 equal-bit rows/callback throws, Python 118 tests and Perl 384 checks pass.
Octave numerical replay reports 2,493 rows, 30 functions and zero differences; the package test fails.
Verbose non-replay blocks: docs 2/2, errors 5/5, part1 4/4, shapes 2/2, package 0/1.
The failure is a directory-policy assertion, not the shutdown `execution_exception` diagnostic.
Excel and XLL were not reached in this run; previous Wine evidence is not claimed as a current result.

## Contract dispositions of the five criterion defects (F4)

The original statements in the table below stay quoted in the Statements section. Each is reconciled with the
approved contract. Numerical code is unchanged. PLAN.md is unchanged.

| Id | Contract that governs | Disposition |
|---|---|---|
| D1.21 | PLAN.md Rows: C, wasm and Python are done | Stale finite-difference scope wording. Read it as the shipped scope. |
| D2.24 | spec/lu_rcond.yaml: inverse-norm estimate | The estimate is a lower bound of the inverse norm, so the reciprocal is bounded above by the exact value. The wording "at most" is read in that sense. |
| D3.5 | Options: rtol = 0 with atol > 0 is valid | Reject only a negative or non-finite rtol, or both tolerances zero. Zero rtol is accepted. |
| D3.20 | the growth case 1e30 exp(10) is finite in f32 | The case demands a finite result. It does not demand overflow. |
| D7.5 | PLAN.md D12: row-specific k bounds | The bound of each row is in the row (32 eps norm and Hermite, 256 eps n scale LU). No universal 16 eps cap. |

F8 (resolved, D7.11): `matlab/tests/test_pkg.m` now makes its work folder outside the checkout when the
run-local TMPDIR is inside it. The `outside the checkout` assertion of `build_pkg` stays and is still tested.
No assertion is removed and no check is skipped.

## Generation and tolerance audits (F4, recheck 3)

Recheck 3 (2026-12-07). Tests: `tests/sverif.rs` (`f4_criterion_rows_are_yes_against_dispositions`,
`d7_1_regenerated_fixtures_match_the_audit_table`, `d7_3_no_writer_of_fixtures_calls_the_crate`,
`d7_4_d7_5_fixture_k_inventory`, `d7_8_route_p_inventory`, `d7_10_hand_mutations_are_recorded`).

### Fixture regeneration (D7.1)

Command: `nice -n 10 <oracle python> -I tools/sverif/fresh_points.py --regen-audit target/sverif-regen`
(mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1, `--date 2026-12-01`, 53 s). It copies tools/oracle into the
scratch folder and runs all ten generators there; the committed files stay untouched. Hash: 64-bit FNV-1a of
the regenerated file. Result: 17 of 21 files are byte-equal. Not equal: the `x` column (numpy cond) of
three ill-conditioned Hilbert rows of lu_rcond (relative difference up to 2e-10) and one f32 row, and the
`o` column of 15 rows of each rosenbrock23_fd file (difference about 1e-15, far below the row bound
k (atol + rtol scale)). Both come from floating-point library results of the platform, not from a typed value.
Finding (F4): the generators of lu_rcond and rosenbrock23_fd are not bit-reproducible; the fixtures are not changed.

| File | Bytes | FNV-1a 64 | Equal |
|---|---|---|---|
| tests/fixtures/MANIFEST | 659 | f43d1f64a97fdf4e | yes |
| tests/fixtures/cases.tsv | 229950 | 620f09064cd281f2 | yes |
| tests/fixtures/cases_f32.tsv | 257008 | 4cadda5534bda0d6 | yes |
| tests/data/band_lu.tsv | 239819 | 63e1b7b31132601c | yes |
| tests/data/band_lu_f32.tsv | 239819 | 4322b9adb9f8ec97 | yes |
| tests/data/event_dir.tsv | 42997 | e68377edfc6330a3 | yes |
| tests/data/event_dir_f32.tsv | 50743 | 8b2cab6de38fbc18 | yes |
| tests/data/fd_jacobian.tsv | 29227 | 8b4cce065ce349dd | yes |
| tests/data/fd_jacobian_f32.tsv | 14776 | 3e6cea06293ddcd1 | yes |
| tests/data/fixed_richardson.tsv | 24189 | ed94fcf97e6028e1 | yes |
| tests/data/fixed_richardson_f32.tsv | 24189 | 517ac73569a2c0e0 | yes |
| tests/data/fixed_tableaus.tsv | 19345 | 31021f72b76af0b5 | yes |
| tests/data/fixed_tableaus_f32.tsv | 19345 | 153f24a8db2b6bb8 | yes |
| tests/data/lu_extras.tsv | 25092 | 8385dc7b2b598a66 | yes |
| tests/data/lu_extras_f32.tsv | 26029 | f2e0bcc1dbcabc7b | yes |
| tests/data/lu_rcond.tsv | 5116 | c769e665a69cf454 | no |
| tests/data/lu_rcond_f32.tsv | 5362 | 4263cfe05f8b2f0a | no |
| tests/data/rosenbrock23_fd.tsv | 5948 | 94be20a2507dcb9c | no |
| tests/data/rosenbrock23_fd_f32.tsv | 7065 | 58e0d7cba155f35e | no |
| tests/data/solve_integral.tsv | 7484 | 64131111191aef57 | yes |
| tests/data/solve_integral_f32.tsv | 8686 | c3fe637534f8d894 | yes |

### Writer audit (D7.3)

No Python file under tools/ imports the crate or a binding (`ricemath`), and no Rust test writes a file
under tests/fixtures or tests/data. Every writer of those folders is a generator of tools/oracle.

### Fixture k inventory (D7.4, D7.5)

Every `k` value of every fixture and data file is read. Files with a `k` that is not a power of two:

| File | Values | Not a power of two |
|---|---|---|
| tests/data/event_dir.tsv | 316 | 138 |
| tests/data/event_dir_f32.tsv | 316 | 151 |
| tests/data/fd_jacobian.tsv | 433 | 1 |
| tests/data/fd_jacobian_f32.tsv | 217 | 1 |
| tests/data/fixed_richardson.tsv | 124 | 4 |
| tests/data/fixed_richardson_f32.tsv | 124 | 4 |
| tests/data/rosenbrock23_fd.tsv | 40 | 35 |
| tests/data/rosenbrock23_fd_f32.tsv | 40 | 35 |

Finding (F4): these extension generators write k as a measured factor, not as the power of two of PLAN.md
D12. The bound of each row is still in the row (the D7.5 disposition); no fixture is changed.

### Route P inventory (D7.8)

Count of `InvalidInput` names in each test file of a spec module. A zero means the file has no direct
route-P error check; for these the input rows come only through the shared replay or other files.

| Test file | InvalidInput |
|---|---|
| tests/band_lu.rs | 3 |
| tests/cash_karp.rs | 0 |
| tests/control.rs | 1 |
| tests/dense.rs | 2 |
| tests/dopri5.rs | 0 |
| tests/event.rs | 2 |
| tests/event_dir.rs | 2 |
| tests/fd_jacobian.rs | 1 |
| tests/fixed.rs | 1 |
| tests/fixed_richardson.rs | 1 |
| tests/fixed_tableaus.rs | 0 |
| tests/hermite.rs | 1 |
| tests/linalg.rs | 8 |
| tests/lu_extras.rs | 2 |
| tests/lu_rcond.rs | 3 |
| tests/rkf45.rs | 0 |
| tests/rosenbrock23.rs | 0 |
| tests/rosenbrock23_fd.rs | 4 |
| tests/solve.rs | 0 |
| tests/solve_integral.rs | 1 |
| tests/step.rs | 0 |
| tests/tableau.rs | no file |

Finding (F4): the files with 0 above do not prove an input error row for each argument.

## Extension coverage (D6.9)

`docs/validation-report.json` holds the 44 route-replay lines of the original function pairs. The extension
functions below have no fixture replay. Each has a measured test file that calls it
(`tests/validation_report.rs::extension_functions_have_measured_tests` reads this table).

| Function | Measured by |
|---|---|
| band_lu_det | tests/lu_extras.rs |
| band_lu_factor | tests/band_lu.rs |
| band_lu_solve | tests/band_lu.rs |
| fd_jacobian | tests/fd_jacobian.rs |
| lu_det | tests/lu_extras.rs |
| lu_factor | tests/linalg.rs |
| lu_rcond1 | tests/lu_rcond.rs |
| lu_solve_transpose | tests/lu_extras.rs |
| matrix_norm1 | tests/lu_rcond.rs |
| rosenbrock23_fd | tests/rosenbrock23_fd.rs |
| solve_event_dir | tests/event_dir.rs |
| solve_fixed_richardson | tests/fixed_richardson.rs |
| solve_integral | tests/solve_integral.rs |

## Statements

`yes` proves the named scope; `SKIPPED` gives the specific missing proof after reinspection.
Existing replay evidence is retained as partial evidence where the statement explicitly requires new inputs.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.2 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.3 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.4 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.5 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.6 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.7 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.8 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.9 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.10 | SKIPPED | sverif::d1_10_default_options_every_field_both_precisions asserts all five default fields and validate() in f64 and f32. Remaining scope stays F4. |
| D1.11 | yes | src/outcome.rs exposes steps, accepted, rejected, evaluations and jacobians; workspace tests compile and compare Stats. |
| D1.12 | yes | src/lib.rs VERSION is env!("CARGO_PKG_VERSION"); capi replay helpers compare the returned version with it. |
| D1.13 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.14 | yes | F2 closed: tests/root_exports.rs::root_imports_compile imports all extensions and fixed tableaus directly from the root and passes. |
| D1.15 | SKIPPED | d1_15_every_time_api_instantiates_and_runs_in_both_precisions runs all 14 time APIs and d1_15_d3_22_linalg_both_precisions_and_anorm_boundaries six dense linalg functions in f32 and f64. Band LU, fd_jacobian, error_norm and hermite have f32 calls in other files but no single per-function inventory test (F4). |
| D1.16 | yes | `grep -rnE "todo! |
| D1.17 | yes | `ls spec |
| D1.18 | yes | Cargo.toml: default std, libm only, no dev dependencies, publish false and MIT OR Apache-2.0; src/lib.rs forbids unsafe; gate runs host no_std tests and microcontroller no_std build. |
| D1.19 | yes | grep of Vec/Box/String/alloc in src/ found one hit, the `ToString` import of a test in src/error.rs |
| D1.20 | yes | Regenerated fresh_solve_f64 passes BS23/RK23 and DOPRI5/RK45 comparisons on 24 rows, with upstream scipy 1.18.1. |
| D1.21 | yes | Approved disposition (Contract dispositions): stale finite-difference scope wording, read as the shipped scope. Test: `tests/root_exports.rs::root_imports_compile`. The original row text stays in dod.md. |
| D1.22 | yes | Recheck 3, approved sources only: `dir(scipy.integrate)` of scipy 1.18.1 lists LSODA, odeint, ode, complex_ode, solve_bvp, OdeSolution, Radau, BDF and DOP853. Each item of D1.22 is reported here as a finding (not in scope, not in Later). SUNDIALS Adams and Hairer `rodas` are named from PLAN.md only; no text of them was read. |
| D1.23 | yes | tests/event_dir.rs::directed_crossings_at_endpoints_and_in_backward_runs and direction_zero_matches_original exercise signed directions and pass; replay covers both types. |
| D1.24 | yes | src/dense.rs::solve_dense accepts t_out; tests/dense.rs::samples_and_endpoints passes start, intermediate and final times in both directions/types. |
| D1.25 | yes | check_specs validates module paths; every spec validation test path exists, checked by a standard-library path scan; workspace tests compile them. |
| D2.1 | yes | fresh_step_f64/f32 replay 33 generated step rows (11 tableaus x oscillator, logistic, gaussian) against route O (stage loop, 70 digits) and route S (fixed-point stage vector); y_new and err agree within 64 eps scale bounds. |
| D2.2 | yes | fresh_step_f64/f32 compare y_new and the error vector of all 11 tableaus with two independent mpmath routes; fresh_tableau_orders_cover_all_eleven checks stages, FSAL flag and orders. |
| D2.3 | yes | tools/sverif/fresh_points.py checks row sums, explicit form and every rational order condition (exact Fractions) of all 11 tableaus: b has order p and not p+1, bhat has the embedded order; tests/sverif.rs replays the declared orders. |
| D2.4 | yes | tests/{step,dopri5,rkf45,cash_karp}.rs::local_error_order pass the embedded local-error ratio checks. |
| D2.5 | yes | fresh_solve_effective_tolerance_f64/f32 add closed-form gaussian, forced (y'=cos t-y) and rotdecay (damped rotation) for four methods, forward and backward spans; route O is exact. |
| D2.6 | yes | solve_eff rows carry the effective tolerance (f32: rtol >= 1e-4, atol >= 1e-6); the generator calls SciPy with those same values and tests/sverif.rs applies no floor and checks 64 (atol + rtol |o|) + 64 eps |o|. |
| D2.7 | SKIPPED | src/solve.rs doc and solve::tests::factors cover the factor bounds; no drawn observer trace independently checks acceptance and the post-rejection clamp together (F4). |
| D2.8 | yes | `fresh_error_norm_f64/_f32`: 12 fresh vectors including n = 1, versus 70-digit mpmath and independent numpy RMS. `replay_error_norm_f64_and_f32` also checks 23 original rows per precision. |
| D2.9 | SKIPPED | control replay and mutants_1 initial-step regressions pass sign/order cases; no new initial_step oracle rows were drawn (F4). |
| D2.10 | SKIPPED | fresh_fixed_f64/f32 add 42 rows (7 fixed tableaus x oscillator, logistic, gaussian, forward and backward spans) against exact-rational route O and route S; no fresh Richardson oracle point is drawn (F4). |
| D2.11 | SKIPPED | fresh_fixed_f64/f32 add 42 rows (7 fixed tableaus x three problems) against two mpmath routes; no fresh solve_fixed_richardson oracle point is drawn (F4). |
| D2.12 | yes | fresh_points.py now asserts agreement with formulas.hermite_s (Newton doubled nodes) at 70 digits for all seven fresh rows; fresh_hermite_f64/f32 pass versus O and independent NumPy endpoint constraints. |
| D2.13 | SKIPPED | dense replay and samples_and_endpoints pass endpoints/interior times; no new dense-output oracle grid was drawn (F4). |
| D2.14 | yes | tests/solve_integral.rs::cubic_integral_and_stats passes the exact cubic integral at 0.5, 2, -1 and 0, including trailing sentinels; oracle_rows passes both types. |
| D2.15 | SKIPPED | event replay and decay_crosses_one_half pass existing cases; three new event functions with independent findroot evidence remain absent (F4). |
| D2.16 | yes | event_dir::directed_crossings_at_endpoints_and_in_backward_runs and replay_f64/replay_f32 pass upward/downward filtering, initial zeros and backward crossings. |
| D2.17 | SKIPPED | rosenbrock23 replay passes and formulas.rosenbrock_order_check reports slopes 3.001/3.002; no fresh stiff inverse-matrix step comparison was drawn (F4). |
| D2.18 | yes | tests/rosenbrock23.rs::stiff_efficiency_and_reuse passes stiff-linear and Prothero-Robinson accuracy/efficiency checks. |
| D2.19 | SKIPPED | fd_jacobian::linear_matrix_within_bound, solver_matches_exact_jacobian and rosenbrock23_fd replay pass; fresh smooth nonlinear Jacobian plus independent route S not established (F4). |
| D2.20 | yes | `fresh_lu_solve_f64/_f32`: n = 1, 2, 3, 4, 6, including a small leading pivot requiring a swap, versus mpmath and numpy.linalg.solve. Generator independently asserts Cramer determinant ratios at 70 digits. |
| D2.21 | SKIPPED | fresh_lu_extras_f64/f32 add lu_det rows against mpmath determinant and numpy; no fresh band matrix rows are drawn (F4). |
| D2.22 | SKIPPED | fresh_lu_extras_f64/f32 add lu_det and lu_solve_transpose rows (Cramer check at 70 digits, numpy route X); band_lu_det and band solves still have no fresh rows (F4). |
| D2.23 | SKIPPED | fresh_lu_extras_f64/f32 add lu_solve_transpose rows in both types; band transposes and rcond have no fresh rows (F4). |
| D2.24 | yes | Approved disposition (Contract dispositions): "at most" read as the reciprocal of an inverse-norm lower bound. Test: `tests/lu_rcond.rs::oracle_rows`. The original row text stays in dod.md. |
| D2.25 | yes | sverif::d2_25_work_lengths_accept_exact_and_reject_one_short passes n=1,2,5 formulas, four band shapes and exact/short work on all 14 time APIs. |
| D2.26 | SKIPPED | fresh f32 rows now cover error_norm, hermite, lu_solve, lu_det, lu_solve_transpose, step, solve, solve_fixed with type-specific eps bounds; dense, event, Rosenbrock, band and Richardson f32 references remain absent (F4). |
| D3.1 | yes | sverif::d3_1_d3_2_all_time_apis_reject_nonfinite_times checks all 14 time APIs, both types and each time argument; passes. |
| D3.2 | SKIPPED | Time arguments, finite-only Options fields (d3_1_d3_2_option_apis_reject_nonfinite_finite_only_options) and the state y of eight drivers (d3_2_d3_3_nonfinite_state_rejected_by_drivers_in_both_precisions) reject +/-infinity in both types. Matrix and other scalar inputs of step, hermite and linalg are not covered (F4). |
| D3.3 | SKIPPED | d3_2_d3_3_nonfinite_state_rejected_by_drivers_in_both_precisions covers NaN/+inf/-inf y for solve, solve_fixed, solve_event, rosenbrock23 (and four more drivers); d3_3_empty_state_is_rejected_or_trivial_without_panic covers empty y for solve only. solve_dense and step, and empty y for the other five, are not covered (F4). |
| D3.4 | SKIPPED | sverif first_bad_argument, dense input_validation and event_dir validation precedence pass; no five-function independent two-bad-input matrix (F4). |
| D3.5 | yes | Approved disposition (Contract dispositions): zero rtol with positive atol is valid. Test: `tests/mutants_2_dense_options.rs::tolerance_boundaries`. The original row text stays in dod.md. |
| D3.6 | yes | test `d3_6_solve_with_equal_times_keeps_y`: y unchanged, steps = 0 |
| D3.7 | SKIPPED | solve_eff rows run backward spans (t1 < 0) in both precisions for four methods, and fixed rows run backward; dense, event and Rosenbrock backward oracle problems remain absent (F4). |
| D3.8 | yes | test `d3_8_too_many_steps_reports_t_inside_span`: `TooManySteps` with t inside (0, 50) |
| D3.9 | SKIPPED | Driver fixture/error tests exercise StepSizeTooSmall; no fresh y prime = y squared blow-up with the stated h threshold was run (F4). |
| D3.10 | SKIPPED | solve::tests::input_errors_and_stops covers nonfinite callbacks; no new assertion covers both NaN and infinity and first-stage t on every applicable driver (F4). |
| D3.11 | yes | F6 closed: d3_11_dense_solve_zero_diagonal_finding, d3_11_band_solve_zero_diagonal_finding, d3_11_dense_and_band_solve_report_zero_pivot, d3_11_singular_matrix_names_zero_pivot_column and d3_11_rosenbrock_drivers_report_singular_w pass. |
| D3.12 | SKIPPED | error::tests::errors_display and error replay pass; no single independent public-call matrix plus Display assertion for all five variants (F4). |
| D3.13 | SKIPPED | partly checked: `hermite` with t0 = t1 gives NaN (test `d3_13_...`); extrapolation checked by `fresh_hermite_*` at -0.5 and 1.5 steps (F4; prior partial evidence retained, remaining checks outside this follow-up) |
| D3.14 | yes | tests/dense.rs::input_validation and samples_and_endpoints pass empty/nonfinite/nonmonotone/wrong-direction t_out and valid start/end times. |
| D3.15 | SKIPPED | event zero_at_start_is_not_an_event and no_sign_change_returns_the_end_state pass; exact-step-end counted once not independently established for solve_event (F4). |
| D3.16 | yes | tests/event_dir.rs::invalid_direction_is_checked_before_inputs_and_callbacks passes directions 2/-2 with other invalid inputs. |
| D3.17 | SKIPPED | sverif::d3_17_richardson_steps_overflow_boundary passes steps = u32::MAX/2+1 and 0 (InvalidInput steps, y untouched). Remaining scope stays F4. |
| D3.18 | SKIPPED | sverif exact/short work tests pass; full per-function pivots, k, y_new, err and output-slice inventory remains incomplete (F4). |
| D3.19 | SKIPPED | No all-public-function catch_unwind matrix for n=1, huge spans, subnormals and largest finite states exists in the focused checks (F4). |
| D3.20 | yes | Approved disposition (Contract dispositions): the growth case demands a finite result. Test: `tests/sverif.rs::d3_20_growth_case_is_finite_in_both_precisions`. The original row text stays in dod.md. |
| D3.21 | SKIPPED | Fresh norm rows reach scale 1e-8, not subnormal states. No independent subnormal solve/norm reference comparison (F4). |
| D3.22 | SKIPPED | d1_15_d3_22_linalg_both_precisions_and_anorm_boundaries: negative, NaN and infinite anorm give InvalidInput anorm and zero anorm gives 0 in both types. The zero-estimate branch is not reached by a test (F4). |
| D3.23 | yes | lu_extras::validation_and_trailing_storage checks zero determinant for singular factors; sverif::d3_11_dense_and_band_solve_report_zero_pivot checks transpose SingularMatrix. |
| D3.24 | SKIPPED | fd_jacobian replay and time/work regressions pass; independent short f0/jy/jt and empty-state matrix remains incomplete (F4). |
| D3.25 | SKIPPED | solve_integral::cubic_integral_and_stats checks zeroing and extra sentinels; accepted contributions after an error are not independently asserted (F4). |
| D3.26 | SKIPPED | Stiff fixture replay and stiff_efficiency_and_reuse pass; a drawn DOPRI5 stiff case with bounded max_steps is absent (F4). |
| D3.27 | SKIPPED | solve::observer_sees_every_step verifies adjacency and count; independent stop plus FSAL evaluation-count trace is missing (F4). |
| D4.1 | yes | solve/explicit/Rosenbrock replay asserts steps=accepted+rejected and passes across methods and both precisions. |
| D4.2 | SKIPPED | sverif::d4_2_tightening_tolerance_does_not_increase_error passes for DOPRI5 decay in both types (partial: one pair). Remaining scope stays F4. |
| D4.3 | SKIPPED | sverif::d4_3_linear_problem_scales_with_initial_state passes for DOPRI5 (partial: one pair). Remaining scope stays F4. |
| D4.4 | SKIPPED | sverif::d4_4_forward_then_backward_returns_to_start passes for DOPRI5 (partial: one pair). Remaining scope stays F4. |
| D4.5 | SKIPPED | sverif::d4_5_oscillator_invariant_for_drawn_states passes for three drawn states (Kepler not run). Remaining scope stays F4. |
| D4.6 | SKIPPED | sverif::d4_6_logistic_stays_in_unit_interval passes for five initial states. Remaining scope stays F4. |
| D4.7 | SKIPPED | Existing replay is not the requested property run: degree/order polynomial exactness for all 11 tableaus remains unproved independently (F4). |
| D4.8 | SKIPPED | sverif::d4_8_hermite_endpoints_reproduce_values passes: endpoint values and endpoint derivatives. Remaining scope stays F4. |
| D4.9 | SKIPPED | Existing replay is not the requested property run: fresh step counts against an independent mirror remains unproved independently (F4). |
| D4.10 | SKIPPED | Existing replay is not the requested property run: interior dense output matched to the actual observer step Hermite form remains unproved independently (F4). |
| D4.11 | yes | linalg::identity_both_types, lu_extras validation and lu_rcond::oracle_rows pass identity solve/determinant/reciprocal checks. |
| D4.12 | SKIPPED | sverif::d4_12_dense_and_transpose_residuals_within_bound passes for a drawn 4x4 system (dense and transpose). Remaining scope stays F4. |
| D4.13 | yes | test `d4_13_lu_det_changes_sign_with_row_swap` |
| D4.14 | yes | test `d4_14_error_norm_zero_scale_and_symmetry`: zero for zero err, symmetric, linear |
| D4.15 | SKIPPED | Existing replay is not the requested property run: event-time monotonicity under root shift remains unproved independently (F4). |
| D4.16 | SKIPPED | sverif::d4_16_time_rescaling_matches passes for DOPRI5 (partial: one pair). Remaining scope stays F4. |
| D4.17 | yes | test `d4_17_solve_is_deterministic`: equal bits and equal `Stats` |
| D4.18 | SKIPPED | Existing replay is not the requested property run: fresh Richardson extrapolation arithmetic comparison remains unproved independently (F4). |
| D5.1 | yes | Generated C header check and capi replay helpers exercise both precision APIs, all 11 method stages, work lengths, options, error kinds/names and version; workspace replay passes. |
| D5.2 | yes | Generated C header check and capi replay helpers exercise both precision APIs, all 11 method stages, work lengths, options, error kinds/names and version; workspace replay passes. |
| D5.3 | yes | Generated C header check and capi replay helpers exercise both precision APIs, all 11 method stages, work lengths, options, error kinds/names and version; workspace replay passes. |
| D5.4 | yes | Generated C header check and capi replay helpers exercise both precision APIs, all 11 method stages, work lengths, options, error kinds/names and version; workspace replay passes. |
| D5.5 | SKIPPED | d5_5_d5_6_every_c_export_is_named_in_a_c_or_wasm_test proves every C export is named in a C or wasm test; a null-pointer-per-function and D3 no-abort matrix is still not asserted (F4). |
| D5.6 | SKIPPED | d5_5_d5_6_every_c_export_is_named_in_a_c_or_wasm_test names every export in a test; a functionNames versus C list and .d.ts type comparison is not run (F4). |
| D5.7 | SKIPPED | Gate wasm type/replay/status checks pass; they do not independently inventory every declaration and reach every error variant (F4). |
| D5.8 | yes | Go pure exports the named numerical functions and helpers; gate Go builds/tests exercise both precisions. |
| D5.9 | yes | F1 closed: sverif::d5_9_go_cgo_has_every_c_function passes; Go generic float wrappers provide f64/f32 and the gate builds cgo. |
| D5.10 | SKIPPED | go/errors.go declares typed variants and Go tests exercise errors; no independent five-variant/detail table was run (F4). |
| D5.11 | SKIPPED | Python replay tests both precisions; no exhaustive name-and-stub inventory against every C function was independently asserted (F4). |
| D5.12 | SKIPPED | d5_12_every_data_file_is_replayed_by_the_rust_suite, d5_12_every_data_and_fixture_file_has_a_c_replay and d5_12_generated_files_are_loaded_by_this_suite pass. Data-file coverage of wasm, Go and Python replays is not inventoried (F4). |
| D5.13 | SKIPPED | F4 added inventory tests in tests/sverif.rs (d5_5/d5_6 C export names, d5_12 data and fixture replay coverage with the declared fixed_tableaus C gap, d5_13 five rows per fresh function). Fresh generator still has four functions only; no five-input/function/type cross-binding harness exists. Re-running fixture suites cannot establish fresh-input equivalence (F4). |
| D5.14 | SKIPPED | C replay compares status/detail with native and binding suites cover selected errors; full cross-binding D3 detail-field matrix remains absent (F4). |
| D5.15 | SKIPPED | wasm gate exercises f/g/jac throws; Python/Go have callback failure tests. C void callbacks must not unwind, so an arbitrary C callback failure cannot be recovered as specified; no full binding matrix (F4). |
| D5.16 | yes | `cargo test --offline --locked -j 2 -p ricemath-ode-capi --test threads`: threads_f64 and threads_f32 pass; four threads, private storage, three rounds, compare serial bits/status/detail for solve, events, Rosenbrock and LU fixtures. |
| D5.17 | yes | PLAN.md Rows explicitly includes C, wasm and Python and status says release rows are done; stale Later wording is documented under D1.21, not treated as missing implementation. |
| D6.1 | yes | Cargo.toml `[lints]` sets `missing_docs = "deny"` (not an attribute in src/lib.rs); `cargo test` and the gate compile with it |
| D6.2 | yes | F7 closed: d6_2_lu_factor_documents_units_and_citation passes. |
| D6.3 | yes | F7 closed: d6_3_richardson_documents_f32_computation passes. |
| D6.4 | yes | F7 closed: d6_4_integral_has_runnable_example passes. |
| D6.5 | yes | Inventory closed: PROVENANCE.md now names Kutta, Golub and Van Loan, Hager and cubic Hermite; tests/sverif.rs::d6_5_spec_citations_are_in_provenance checks every spec source. Original gap: spec/lu_rcond.yaml cites Hager (1984), absent from PROVENANCE.md. All spec citations inspected use read:none and locator:missing; no unread source text was accessed. |
| D6.6 | yes | F7 closed: docs/python.md names solve_integral, solve_event_dir and solve_fixed_richardson (literal name scan) and gives the OdeError mapping of the C error kinds. |
| D6.7 | yes | `grep -rn "/home/\ |
| D6.8 | yes | Cargo.toml version is 0.1.0, VERSION derives from it, CHANGELOG has 0.1.0 and PLAN status says all release rows done. |
| D6.9 | yes | Extensions are covered by the Extension coverage table and tests/validation_report.rs::extension_functions_have_measured_tests. Original gap: tests/validation_report.rs reproduces 44 lines for the original 22 method/function pairs; it omits extension functions such as solve_integral, band_lu_det and lu_rcond1. |
| D6.10 | SKIPPED | Provenance declaration retained; current oracle imports approved packages and no denied sources were read in this recheck. Historical absence of copied text cannot be proved by a name grep; citation inventory gap is D6.5 (F4). |
| D7.1 | no | Recheck 3: all ten generators rerun into a scratch folder; 17 of 21 files byte-equal, lu_rcond and rosenbrock23_fd pairs differ in the last digits (see Fixture regeneration). Test: `tests/sverif.rs::d7_1_regenerated_fixtures_match_the_audit_table` (F4). |
| D7.2 | yes | python3 -I tools/check_fixtures.py: 5 files match tests/fixtures/MANIFEST. |
| D7.3 | yes | Recheck 3 writer audit: test `tests/sverif.rs::d7_3_no_writer_of_fixtures_calls_the_crate`. |
| D7.4 | no | Recheck 3: every k read; 4 file pairs have k that is not a power of two (see Fixture k inventory). Test: `tests/sverif.rs::d7_4_d7_5_fixture_k_inventory` (F4). |
| D7.5 | yes | Approved disposition (Contract dispositions): the bound of each row is in the row. Test: `tests/sverif.rs::d7_4_d7_5_fixture_k_inventory`. The original row text stays in dod.md. |
| D7.6 | yes | All five ignored sverif tests name open F6/F7; replay_guard should_panic tests have expected text; recheck_report_matches_regression_findings enforces the ignored-finding linkage. |
| D7.7 | yes | Standard-library scan of every spec validation test path finds no missing file; check_specs and workspace test compilation pass. |
| D7.8 | no | Recheck 3 inventory: test files without an InvalidInput check are listed under Route P inventory. Test: `tests/sverif.rs::d7_8_route_p_inventory` (F4). |
| D7.9 | yes | tests/replay_guard.rs rejects wrong values, counts, error names and missing checks in both precisions; all seven tests pass. |
| D7.10 | yes | Recheck 3: three hand mutations built in a scratch copy, each killed by a named test; docs/mutants/5-hand-spot-checks.md. Test: `tests/sverif.rs::d7_10_hand_mutations_are_recorded`. |
| D7.11 | yes | F8 resolved: recheck 2 gate run with run-local TMPDIR and XDG_CACHE_HOME (command below) exits 0; the Octave package test, Excel and XLL stages run; last line GATE GREEN. |

SVERIF: B 2026-12-07 d9cdcb1f389fd5eefbb605f062e8e1361f3f1e99
