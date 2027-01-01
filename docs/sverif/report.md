# SVERIF report: recheck 3

Recheck date: 2026-12-07. Base commit `dad441966405e6f3a88cf6b33e1da6e100dff0e5`. All 134 original statement ids retained.
This is an evidence audit; no implementation, spec, original fixture or shared replay helper changed.

## Repair status

The historical recheck below is retained. The current per-statement dispositions are in
`docs/sverif/followups.md`, Repair ledger (2027-01-01). No new grade is assigned.
Seven public Python helper families now have ctypes and pyo3 implementations and stubs:
`default_options`, `validate_options`, `error_norm`, `method_stages`, `work_len`,
`richardson_work_len` and `version`. The helper regression first failed on the missing
`default_options` name; it now compares defaults, lengths and five fresh norm inputs per
precision with C. Invalid options, unknown methods and unequal norm slices have backend
parity checks. `python/tests/test_inventory.py` still pins the exact remaining public API gap.

Seven suites now have direct validation-before-callback tests in both precisions.
The k inventory excludes error-row sentinels; numerical bounds and fixtures are unchanged.
The Python/wasm replay generator already loads nine extension file pairs, so the historical
claim that no tests/data file is replayed is superseded. Complete binding, provenance and
portable regeneration evidence remains open as detailed in the ledger.

## Result

Grade B after recheck 3 (row ODE-SVERIF-4-RECHECK-3). Fix rows R3-1, R3-2, R3-3 and R3-5 closed their
statement rows (yes in the table). F4 stays open at grade B for eight statements: D5.11, D5.12, D7.1, D7.4 and
D7.8 (no) and D5.13, D5.14 and D6.10 (SKIPPED). No other finding is open. Follow-up rows R4 are in followups.md.

Earlier result: grade B after recheck 2. F6 (singular solves) and F7 (documentation) are closed: their former ignored
regressions now run and pass. F4 stays open at grade B: the statements marked SKIPPED or no below still
lack the requested fresh-point, exhaustive-input, binding or audit evidence. No production code was changed.

## Findings

- F1 (closed, formerly C, D5.9): `d5_9_go_cgo_has_every_c_function` passes; the 15 missing generic wrappers are present, covering both precisions.
- F2 (closed, formerly B, D1.14): `tests/root_exports.rs::root_imports_compile` passes all extension imports.
- F3 (closed, formerly B, C part of D5.12): `cargo test --offline --locked -j 2 -p ricemath-ode-capi --test replay` passes all 20 replay tests, including extensions and helpers in both precisions. Wider binding inventory remains F4.
- F4 (open, grade B; recheck 3: still open for D5.11-D5.14, D6.10, D7.1, D7.4 and D7.8 only, every other row is yes; recheck 2: still open, remaining rows itemized in the table and in followups.md; the core input and boundary rows D1.10, D1.15, D3.2-D3.4, D3.9, D3.10, D3.12, D3.13, D3.15, D3.17-D3.19, D3.21, D3.22 and D3.24-D3.27 are now yes with `f4_*` tests in tests/sverif.rs and no new finding): incomplete fresh oracle/property/binding evidence and audit gaps are itemized as SKIPPED or no below. Installed packages remove the old missing-tool reason, but cannot substitute for missing test harnesses.
  Criterion defects (recheck 3: each is yes against its approved disposition): D1.21 stale finite-difference scope; D2.24 reciprocal inequality reversed; D3.5 disallows valid zero rtol; D3.20 requests overflow for a finite result; D7.5 contradicts row-specific bounds. These require clarification of verification text, not numerical changes.
  Concrete audit gaps: D6.5 missing provenance citation inventory; D6.9 validation report omits extension functions. Follow-ups group the remaining evidence by core, bindings and audit.
- F5 (closed, prior gate/cache issue): no new production fix proposed; final gate evidence is recorded below.
- F6 (closed, formerly C, D3.11): `d3_11_dense_solve_zero_diagonal_finding` and `d3_11_band_solve_zero_diagonal_finding` run without ignore and pass (SingularMatrix column 1); `d3_11_dense_and_band_solve_report_zero_pivot` and `d3_11_rosenbrock_drivers_report_singular_w` pass too.
- F7 (closed, formerly B, D6.2-D6.4, D6.6): `d6_2_lu_factor_documents_units_and_citation`, `d6_3_richardson_documents_f32_computation` and `d6_4_integral_has_runnable_example` run without ignore and pass; docs/python.md now names solve_integral, solve_event_dir and solve_fixed_richardson and the error mapping.

- F8 (resolved, grade B, D7.11; see the dispositions below; the text after this is the original finding): the required run-local TMPDIR conflicts with MATLAB package testing. `matlab/tests/test_pkg.m` fails with `Package output must be outside the checkout`; the full gate exits 1 before Excel/XLL. The same Octave command repeated with an explicit count reports one failed block. No protected test, packaging helper or gate was modified.

## Recheck commands and evidence

Recheck 3 (2026-12-07): `cargo test --offline --test sverif`: 114 passed, 0 ignored, 0 failed (0.24 s).
No `#[ignore]` is in tests/sverif.rs, so no ignored test was turned on in this row.
Default isolated Python (`python3 -I -c 'import mpmath'`) now imports mpmath. With it,
`python3 -I tools/sverif/fresh_points.py` prints `420 rows, upstream 1.16.3`: the oracle digits (route O, S)
are unchanged, and only the header and the upstream (route X) columns of 137 rows change with the older scipy.
The rewritten TSV was not kept; the committed TSV of the approved environment (scipy 1.18.1) stays.
The run of the approved oracle interpreter was not repeated in this row.
Binding replay inventory (D5.12): a search of wasm/tests, python/tests and go/*_test.go for data file names
finds that wasm (`wasm/tests/replay.mjs`) and Python (`python/tests/test_replay.py`) replay only
`fixture_results.tsv` of tests/fixtures; no tests/data file is replayed by them. Go replays cases.tsv,
cases_f32.tsv and tests/data files in dense, event, linalg and rosenbrock23 tests.
D5.13, D5.14: no cross-binding fresh-input or D3 detail matrix harness was added by the fix rows; still SKIPPED.
D6.10: the absence of copied text in history cannot be proved by a tool; still SKIPPED.
D7.1, D7.4, D7.8: the R3-5 audits ran and record the gaps (see the audit sections); these are no, F4.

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
the regenerated file. Result: 19 of 23 files are byte-equal. Not equal: the `x` column (numpy cond) of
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
| tests/data/dop853.tsv | 1304 | 8fc05d9f9f4d4081 | yes |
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
| tests/data/radau5.tsv | 2390 | df3a3d3e7d0cb7bf | yes |
| tests/data/rosenbrock23_fd.tsv | 5948 | 94be20a2507dcb9c | no |
| tests/data/rosenbrock23_fd_f32.tsv | 7065 | 58e0d7cba155f35e | no |
| tests/data/solve_integral.tsv | 7484 | 64131111191aef57 | yes |
| tests/data/solve_integral_f32.tsv | 8686 | c3fe637534f8d894 | yes |

### Writer audit (D7.3)

No Python file under tools/ imports the crate or a binding (`ricemath`), and no Rust test writes a file
under tests/fixtures or tests/data. Every writer of those folders is a generator of tools/oracle.

### Fixture k inventory (D7.4, D7.5)

Every numerical `k` value of every fixture and data file is read. Error rows have no numerical bound and their placeholder k is excluded. Files with a numerical `k` that is not a power of two:

| File | Values | Not a power of two |
|---|---|---|
| tests/data/event_dir.tsv | 312 | 138 |
| tests/data/event_dir_f32.tsv | 312 | 151 |
| tests/data/rosenbrock23_fd.tsv | 36 | 31 |
| tests/data/rosenbrock23_fd_f32.tsv | 36 | 31 |

Finding (F4): the two remaining extension generator pairs write k as a measured factor, not as the power of two of PLAN.md
D12. The bound of each row is still in the row (the D7.5 disposition); no fixture is changed. The exact formulas and their reasons are recorded as `bound_policy` in spec/event_dir.yaml, spec/fixed_richardson.yaml and spec/rosenbrock23_fd.yaml. Their PLAN.md D12 discrepancy remains open; documenting the formula does not authorize a wider tolerance.

### Route P inventory (D7.8)

Count of `InvalidInput` names in each test file of a spec module. A zero means the file has no direct
route-P error check; for these the input rows come only through the shared replay or other files.

| Test file | InvalidInput |
|---|---|
| tests/band_lu.rs | 3 |
| tests/bdf.rs | 1 |
| tests/cash_karp.rs | 1 |
| tests/control.rs | 1 |
| tests/dae.rs | 4 |
| tests/dense.rs | 2 |
| tests/dop853.rs | 1 |
| tests/dop853_solve.rs | no file |
| tests/dopri5.rs | 1 |
| tests/error_norm_batch.rs | no file |
| tests/event.rs | 2 |
| tests/event_dir.rs | 2 |
| tests/fd_jacobian.rs | 1 |
| tests/fixed.rs | 1 |
| tests/fixed_richardson.rs | 1 |
| tests/fixed_tableaus.rs | 1 |
| tests/hermite.rs | 1 |
| tests/hermite_batch.rs | no file |
| tests/linalg.rs | 8 |
| tests/lu_extras.rs | 2 |
| tests/lu_rcond.rs | 3 |
| tests/radau5.rs | 1 |
| tests/rkf45.rs | 1 |
| tests/rosenbrock23.rs | 1 |
| tests/rosenbrock23_fd.rs | 4 |
| tests/solve.rs | 1 |
| tests/solve_integral.rs | 1 |
| tests/step.rs | 1 |
| tests/tableau.rs | no file |

The two batch specifications use `tests/batch.rs` for their shared bit and length checks.

Repair: every existing file above now has a direct InvalidInput check; the seven new tests run in f32 and f64 and assert that invalid inputs are rejected before callbacks. This closes the zero-check gap. A count still cannot prove every argument, so exhaustive per-argument coverage remains open (F4).

## Extension coverage (D6.9)

`docs/validation-report.json` holds the 44 route-replay lines of the original function pairs. The extension
functions below have no fixture replay. Each has a measured test file that calls it
(`tests/validation_report.rs::extension_functions_have_measured_tests` reads this table).

| Function | Measured by |
|---|---|
| dae | tests/dae.rs |
| dae_band | tests/dae.rs |
| dae_consistent_start | tests/dae.rs |
| dae_consistent_start_fd | tests/dae.rs |
| dae_differential | tests/dae.rs |
| dae_fd | tests/dae.rs |
| dae_observe | tests/dae.rs |
| band_lu_det | tests/lu_extras.rs |
| band_lu_factor | tests/band_lu.rs |
| band_lu_solve | tests/band_lu.rs |
| dop853_dense_eval | tests/dop853.rs |
| dop853_dense_prepare | tests/dop853.rs |
| dop853_error_norm | tests/dop853.rs |
| dop853_solve | tests/dop853.rs |
| dop853_solve_dense | tests/dop853.rs |
| dop853_solve_event | tests/dop853.rs |
| dop853_step | tests/dop853.rs |
| bdf | tests/bdf.rs |
| bdf_band | tests/bdf.rs |
| bdf_band_work_len | tests/bdf.rs |
| bdf_fd | tests/bdf.rs |
| bdf_fd_work_len | tests/bdf.rs |
| bdf_fixed | tests/bdf.rs |
| bdf_interp | tests/bdf.rs |
| bdf_observe | tests/bdf.rs |
| bdf_work_len | tests/bdf.rs |
| fd_jacobian | tests/fd_jacobian.rs |
| lu_det | tests/lu_extras.rs |
| lu_factor | tests/linalg.rs |
| lu_rcond1 | tests/lu_rcond.rs |
| lu_solve_transpose | tests/lu_extras.rs |
| matrix_norm1 | tests/lu_rcond.rs |
| radau5 | tests/radau5.rs |
| radau5_fd | tests/radau5.rs |
| radau5_interp | tests/radau5.rs |
| radau5_mass | tests/radau5.rs |
| radau5_mass_fd | tests/radau5.rs |
| radau5_observe | tests/radau5.rs |
| radau5_tableau | tests/radau5.rs |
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
| D1.10 | yes | sverif::d1_10_default_options_every_field_both_precisions asserts rtol, atol, first_step, max_step, max_steps and validate() in f64 and f32; passes. |
| D1.11 | yes | src/outcome.rs exposes steps, accepted, rejected, evaluations and jacobians; workspace tests compile and compare Stats. |
| D1.12 | yes | src/lib.rs VERSION is env!("CARGO_PKG_VERSION"); capi replay helpers compare the returned version with it. |
| D1.13 | yes | `python3 -I tools/check_specs.py`: 22 implemented specs, 41 items, all consistent; root_exports::root_imports_compile and workspace compilation check the public types/signatures. |
| D1.14 | yes | F2 closed: tests/root_exports.rs::root_imports_compile imports all extensions and fixed tableaus directly from the root and passes. |
| D1.15 | yes | sverif::f4_d1_15_every_public_function_runs_in_both_precisions calls all 31 public functions and length helpers (14 time APIs, 5 length helpers, validate, error_norm, hermite, 6 dense linalg, 3 band linalg) once in f64 and once in f32; passes. |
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
| D2.7 | yes | sverif::d2_7_observed_steps_follow_factor_rule_and_clamp_f64/_f32 pass: solve_with observer traces of BS23 and DOPRI5 (forward and backward, rejected first steps) match a mirror built from step, error_norm and the factor rule, and accepted steps after a rejection reach the clamp to 1; sverif::fresh_step_factor_rule_f64/_f32 pass fresh step-factor rows (route O versus route S), including the 0.2 and 10 clamps and the post-rejection clamp. |
| D2.8 | yes | `fresh_error_norm_f64/_f32`: 12 fresh vectors including n = 1, versus 70-digit mpmath and independent numpy RMS. `replay_error_norm_f64_and_f32` also checks 23 original rows per precision. |
| D2.9 | yes | sverif::fresh_initial_step_f64/_f32 pass 10 fresh rows (5 starts x forward and backward spans, q = 2..5) against route O (formulas.initial_step) and route S (the rule rewritten with mpmath.norm). |
| D2.10 | yes | sverif::fresh_richardson_f64/_f32 pass 18 fresh solve_fixed_richardson rows (6 tableaus, forward and backward spans) for y and err against route O (rk_fixed extrapolation) and route S (fixed-point stage loop); fresh_fixed_f64/f32 keep the 42 fixed rows. |
| D2.11 | yes | sverif::fresh_richardson_f64/_f32 pass 18 fresh solve_fixed_richardson rows in both types against two mpmath routes. |
| D2.12 | yes | fresh_points.py now asserts agreement with formulas.hermite_s (Newton doubled nodes) at 70 digits for all seven fresh rows; fresh_hermite_f64/f32 pass versus O and independent NumPy endpoint constraints. |
| D2.13 | yes | sverif::fresh_dense_grid_f64/_f32 pass 10 fresh solve_dense grids (5 problems x forward and backward, 5 times each) against the exact solution (route O) and mpmath.odefun (route S). |
| D2.14 | yes | tests/solve_integral.rs::cubic_integral_and_stats passes the exact cubic integral at 0.5, 2, -1 and 0, including trailing sentinels; oracle_rows passes both types. |
| D2.15 | yes | sverif::fresh_event_three_functions_f64/_f32 pass 12 fresh solve_event rows for three event functions (level, square, sum), forward and backward, against mpmath.findroot (anderson, route O; secant, route S). |
| D2.16 | yes | event_dir::directed_crossings_at_endpoints_and_in_backward_runs and replay_f64/replay_f32 pass upward/downward filtering, initial zeros and backward crossings. |
| D2.17 | yes | sverif::fresh_rosenbrock_step_f64/_f32 pass 10 fresh rosenbrock23_step rows (stiff_linear, prothero_robinson and three more, h > 0 and h < 0) against LU solves (route O) and the inverse matrix of W (route S). |
| D2.18 | yes | tests/rosenbrock23.rs::stiff_efficiency_and_reuse passes stiff-linear and Prothero-Robinson accuracy/efficiency checks. |
| D2.19 | yes | sverif::fresh_fd_jacobian_smooth_map_f64/_f32 pass 6 fresh rows of a smooth nonlinear map against the exact Jacobian (route O) and mpmath.diff (route S). |
| D2.20 | yes | `fresh_lu_solve_f64/_f32`: n = 1, 2, 3, 4, 6, including a small leading pivot requiring a swap, versus mpmath and numpy.linalg.solve. Generator independently asserts Cramer determinant ratios at 70 digits. |
| D2.21 | yes | sverif::fresh_band_lu_f64/_f32 pass 6 fresh band_lu_factor/band_lu_solve rows (n = 1..7, several kl, ku, a forced row swap) against mpmath.lu_solve and Cramer's rule. |
| D2.22 | yes | sverif::fresh_band_lu_f64/_f32 pass 6 fresh band_lu_det rows against mpmath.det of A and of its transpose; fresh_lu_extras_f64/f32 keep lu_det and lu_solve_transpose. |
| D2.23 | yes | fresh_lu_extras_f64/f32 pass lu_solve_transpose rows; sverif::fresh_lu_rcond1_f64/_f32 pass 6 fresh lu_rcond1 rows between the exact reciprocal condition number (mpmath inverse and Cramer columns) and n times it. The crate has no band transpose solve. |
| D2.24 | yes | Approved disposition (Contract dispositions): "at most" read as the reciprocal of an inverse-norm lower bound. Test: `tests/lu_rcond.rs::oracle_rows`. The original row text stays in dod.md. |
| D2.25 | yes | sverif::d2_25_work_lengths_accept_exact_and_reject_one_short passes n=1,2,5 formulas, four band shapes and exact/short work on all 14 time APIs. |
| D2.26 | yes | fresh f32 rows cover error_norm, hermite, LU, step, solve, fixed, and now dense, event, Rosenbrock, band, lu_rcond1, fd_jacobian, initial_step and Richardson (the *_f32 tests above) with type-specific eps bounds. |
| D3.1 | yes | sverif::d3_1_d3_2_all_time_apis_reject_nonfinite_times checks all 14 time APIs, both types and each time argument; passes. |
| D3.2 | yes | sverif::f4_d3_2_infinite_matrix_and_scalar_inputs_both_precisions: +/-infinity in a matrix propagates by IEEE rules (matrix_norm1 inf, lu_det +/-inf, lu_solve finite, band_lu_det +/-inf); h = +/-inf gives InvalidInput h; y = +/-inf gives InvalidInput y for initial_step and fd_jacobian; error_norm and hermite propagate; both types; passes. Time and option rows stay in d3_1_d3_2_*. |
| D3.3 | yes | sverif::f4_d3_3_nan_infinite_and_empty_state_for_every_driver: empty y gives InvalidInput y for step and all ten drivers; NaN/+inf/-inf y gives InvalidInput y for solve_dense and solve_integral; step (spec: only empty y is invalid) returns Ok with a non-finite y_new; both types; passes. |
| D3.4 | yes | sverif::f4_d3_4_two_bad_inputs_report_the_first_in_five_functions: solve (t0 before y, y before work), step (h before y, k before y_new), solve_dense (y before y_out, t_out before y_out), fd_jacobian (t before jy, f0 before work), lu_solve (n before b, pivots before b) and lu_rcond1 (anorm before work), both types; passes. |
| D3.5 | yes | Approved disposition (Contract dispositions): zero rtol with positive atol is valid. Test: `tests/mutants_2_dense_options.rs::tolerance_boundaries`. The original row text stays in dod.md. |
| D3.6 | yes | test `d3_6_solve_with_equal_times_keeps_y`: y unchanged, steps = 0 |
| D3.7 | yes | backward spans pass in both types: fresh_dense_grid, fresh_event_three_functions and fresh_rosenbrock_step (h < 0) assert backward rows exist and agree with route O; solve_eff and fixed rows keep backward runs. |
| D3.8 | yes | test `d3_8_too_many_steps_reports_t_inside_span`: `TooManySteps` with t inside (0, 50) |
| D3.9 | yes | sverif::f4_d3_9_y_squared_blow_up_is_step_size_too_small: y' = y^2, y(0) = 1 on [0, 2] gives StepSizeTooSmall with 0.99 < t <= 1 and 0 < h <= 16 EPSILON t in f64 and f32; passes. |
| D3.10 | yes | sverif::f4_d3_10_nonfinite_callback_for_every_driver: f = NaN, +inf or -inf gives NonFiniteValue at t = t0 = 0.25 for solve, solve_with, solve_dense, solve_integral, solve_event, solve_event_dir, rosenbrock23 and rosenbrock23_fd; step, solve_fixed and solve_fixed_richardson (no callback check specified) return Ok with a non-finite y; both types; passes. |
| D3.11 | yes | F6 closed: d3_11_dense_solve_zero_diagonal_finding, d3_11_band_solve_zero_diagonal_finding, d3_11_dense_and_band_solve_report_zero_pivot, d3_11_singular_matrix_names_zero_pivot_column and d3_11_rosenbrock_drivers_report_singular_w pass. |
| D3.12 | yes | sverif::f4_d3_12_five_error_variants_from_public_calls_with_display gets InvalidInput, StepSizeTooSmall, TooManySteps, NonFiniteValue and SingularMatrix from public calls and checks each Display text, in f64 and f32; passes. |
| D3.13 | yes | sverif::f4_d3_13_hermite_nodes_midpoint_extrapolation_and_equal_nodes: for the cubic t^3, hermite gives t0, t1, midpoint and extrapolated values (t = 2, t = -1) within 256 eps, and t0 = t1 gives NaN, in f64 and f32; passes. |
| D3.14 | yes | tests/dense.rs::input_validation and samples_and_endpoints pass empty/nonfinite/nonmonotone/wrong-direction t_out and valid start/end times. |
| D3.15 | yes | sverif::f4_d3_15_event_exactly_at_a_step_end_is_found_once: y' = 1 with h = 0.5 puts the zero of y - 0.5 at a step end; solve_event finds it at t = 0.5 (within 4 eps) and a restart from that zero does not find it again; both types; passes. Zero at start and no event stay in the event tests. |
| D3.16 | yes | tests/event_dir.rs::invalid_direction_is_checked_before_inputs_and_callbacks passes directions 2/-2 with other invalid inputs. |
| D3.17 | yes | sverif::d3_17_richardson_steps_overflow_boundary and sverif::f4_d3_17_solve_fixed_zero_steps_both_precisions: steps = 0 for solve_fixed and steps = 0 or u32::MAX/2+1 for solve_fixed_richardson give InvalidInput steps, f64 and f32; pass. |
| D3.18 | yes | sverif::f4_d3_18_short_output_and_pivot_slices_are_invalid_input: one-short k, y_new, err, richardson err, y_out, integral, pivots, out, f0, work, a, b, ab slices of step, the drivers, rosenbrock23(_step), initial_step and all dense and band linalg functions give InvalidInput with the slice name, both types; work lengths stay in d2_25_*; passes. |
| D3.19 | yes | sverif::f4_d3_19_extreme_inputs_never_panic: under catch_unwind, step and the ten drivers with n = 1, t1 = MAX/2, subnormal y, y = +/-MAX (max_steps 2000), and error_norm, lu_factor/solve/det, hermite, fd_jacobian and initial_step with subnormal and +/-MAX values, never panic in f64 and f32; passes. |
| D3.20 | yes | Approved disposition (Contract dispositions): the growth case demands a finite result. Test: `tests/sverif.rs::d3_20_growth_case_is_finite_in_both_precisions`. The original row text stays in dod.md. |
| D3.21 | yes | sverif::f4_d3_21_subnormal_state_and_norm: error_norm of a subnormal error over a subnormal atol is 1, and solve of y' = -y from a subnormal y with that atol matches y0 e^-1 within 1e-2 relative, f64 (1e-310) and f32 (1e-40); passes. |
| D3.22 | yes | sverif::d1_15_d3_22_linalg_both_precisions_and_anorm_boundaries (anorm bounds) and sverif::f4_d3_22_lu_rcond1_zero_estimate_gives_zero: infinite U diagonals make the estimate zero and lu_rcond1 returns 0 (n = 1 and n = 2), both types; pass. |
| D3.23 | yes | lu_extras::validation_and_trailing_storage checks zero determinant for singular factors; sverif::d3_11_dense_and_band_solve_report_zero_pivot checks transpose SingularMatrix. |
| D3.24 | yes | sverif::f4_d3_24_fd_jacobian_short_slices_and_empty_state: exact slices give the Jacobian of a rotation; empty y, short f0, jy, jt and work give InvalidInput with that name, both types; passes. |
| D3.25 | yes | sverif::f4_d3_25_integral_keeps_accepted_contributions_after_an_error: with y' = 0 and max_steps = 3, solve_integral returns TooManySteps at t and integral[0] equals t within 16 eps t (the accepted contributions), the extra entry is untouched; both types; passes. |
| D3.26 | yes | sverif::f4_d3_26_dopri5_stiff_case_stops_at_bounded_max_steps: y' = -1000 (y - 1) on [0, 100] with max_steps = 500 gives TooManySteps for DOPRI5 and solves with rosenbrock23 within 500 steps to 1e-2; both types; passes. |
| D3.27 | yes | sverif::f4_d3_27_observer_stop_and_fsal_evaluation_counts: the observer stops after k = 2..5 steps, sees adjacent steps, y equals the last y1, accepted = k, and each extra step costs S - 1 = 6 evaluations (FSAL); both types; passes. |
| D4.1 | yes | solve/explicit/Rosenbrock replay asserts steps=accepted+rejected and passes across methods and both precisions. |
| D4.2 | yes | test `d4_2_tighter_tolerance_every_adaptive_method_both_precisions`: BS23, DOPRI5, RKF45, Cash-Karp on 15 drawn smooth problems (decay, oscillator, logistic, gaussian, forced) in f64 and f32; error at rtol/100 is at most the error at rtol or 64 eps scale (float floor). |
| D4.3 | yes | test `d4_3_linearity_every_adaptive_method_both_precisions`: y' = a y (a = -1, 0.7, -3), y0 = c (c = 3, -1/4, 1e3, -7.5) with atol = 0; result equals c times the y0 = 1 result within 128 eps for all four adaptive pairs in f64 and f32. |
| D4.4 | yes | test `d4_4_time_reversal_every_adaptive_method_both_precisions`: forward then backward over drawn spans of the five smooth problems returns to the start within 64 (atol + rtol abs(y0)) max(1, span) for all four adaptive pairs in f64 and f32. |
| D4.5 | yes | test `d4_5_oscillator_and_kepler_invariants_every_adaptive_method_both_precisions`: oscillator y1^2 + y2^2 on drawn states and spans (16 tol span), and Kepler e = 1/2 energy and angular momentum on drawn spans up to two periods (64 tol span), for all four adaptive pairs in f64 and f32. |
| D4.6 | yes | test `d4_6_logistic_closure_every_adaptive_method_both_precisions`: y0 = 0, 1, 1e-3, 0.999 and three drawn values stay in [-tol, 1 + tol] over [0, 10] for all four adaptive pairs in f64 and f32. |
| D4.7 | yes | test `d4_7_polynomial_exactness_all_eleven_tableaus_both_precisions`: one `step` of each of the 11 tableaus integrates y' = t^d for every d < order exactly within 16 eps max(1, abs(y)) in f64 and f32. |
| D4.8 | yes | test `d4_8_hermite_exact_for_drawn_cubics_both_precisions`: 20 drawn cubics; `hermite` equals y0 at t0 (bitwise), y1 at t1, and the cubic at 8 more points up to t1 (64 eps scale), in f64 and f32; a cubic equal to p at 8 points is p, so the end slopes f0 and f1 hold too. |
| D4.9 | yes | test `d4_9_step_counts_match_independent_mirror_both_precisions`: the test's own float mirror (own accept/reject loop and step rule: safety 0.9, factor in [0.2, 10], no growth after a rejection) built on public `step` and `error_norm`, with a drawn first_step on 10 drawn problems per pair; `solve` step counts are within max(3, steps/5) for all four adaptive pairs in f64 and f32. The mirror is in Rust, not numpy; first_step is set so the initial-step rule is not mirrored. |
| D4.10 | yes | test `d4_10_dense_output_is_observer_step_hermite_both_precisions`: `solve_dense` end state equals `solve_with` at the last output time, and each interior output equals `hermite` of the observer step that contains it (4 eps scale), for oscillator, forced and gaussian with all four adaptive pairs in f64 and f32. |
| D4.11 | yes | linalg::identity_both_types, lu_extras validation and lu_rcond::oracle_rows pass identity solve/determinant/reciprocal checks. |
| D4.12 | yes | test `d4_12_drawn_round_trip_residuals_n1_to_8_both_precisions`: 32 drawn diagonally dominant matrices (n = 1 to 8); residuals of `lu_solve` and `lu_solve_transpose` are below 4 n eps norm(A) norm(x) in f64 and f32. |
| D4.13 | yes | test `d4_13_lu_det_changes_sign_with_row_swap` |
| D4.14 | yes | test `d4_14_error_norm_zero_scale_and_symmetry`: zero for zero err, symmetric, linear |
| D4.15 | yes | test `d4_15_event_time_monotone_under_root_shift_both_precisions`: g = y - c for 8 drawn levels c on y' = -y; the event time increases as c decreases and is within 64 (rtol + atol / c) of ln(1/c), for all four adaptive pairs in f64 and f32. |
| D4.16 | yes | test `d4_16_time_rescaling_every_adaptive_method_both_precisions`: t -> c t, f -> c f (c = 1/2, 2, 3) on the five drawn smooth problems gives the same state within 64 (atol + rtol abs(y)) span for all four adaptive pairs in f64 and f32. |
| D4.17 | yes | test `d4_17_solve_is_deterministic`: equal bits and equal `Stats` |
| D4.18 | yes | test `d4_18_richardson_arithmetic_all_eleven_tableaus_both_precisions`: for all 11 tableaus, steps 4 and 7, three problems, `solve_fixed_richardson` err equals (y_2n - y_n)/(2^p - 1) and y equals y_2n + err from two `solve_fixed` runs within 4 eps scale, so y lies between y_2n and the extrapolated value, in f64 and f32. |
| D5.1 | yes | Generated C header check and capi replay helpers exercise both precision APIs, all 11 method stages, work lengths, options, error kinds/names and version; workspace replay passes. |
| D5.2 | yes | Generated C header check and capi replay helpers exercise both precision APIs, all 11 method stages, work lengths, options, error kinds/names and version; workspace replay passes. |
| D5.3 | yes | Generated C header check and capi replay helpers exercise both precision APIs, all 11 method stages, work lengths, options, error kinds/names and version; workspace replay passes. |
| D5.4 | yes | Generated C header check and capi replay helpers exercise both precision APIs, all 11 method stages, work lengths, options, error kinds/names and version; workspace replay passes. |
| D5.5 | yes | capi/tests/null_pointer.rs::d5_5_every_c_function_returns_null_pointer_without_abort passes: 63 calls (every header function with a pointer argument, f64 and f32) return kind RM_ODE_NULL_POINTER with an argument position, never RM_ODE_PANIC; the header inventory in the test fails if a function is left out. The D3 no-abort part for non-null inputs stays with the D3 rows. |
| D5.6 | yes | wasm/tests/check-types.mjs (gate step) passes: the 30 functionNames equal the C header list less six declared C-only helpers (options, method_stages, error kind/name, version), and each name has its camel-case declaration in ode.d.ts Functions. |
| D5.7 | yes | wasm/tests/check-types.mjs passes: InvalidInput (input rtol), StepSizeTooSmall, TooManySteps, NonFiniteValue and SingularMatrix are reached in f64 and f32 (10 calls); each gives OdeError with the STATUS value, the kind code name and detail.code. |
| D5.8 | yes | Go pure exports the named numerical functions and helpers; gate Go builds/tests exercise both precisions. |
| D5.9 | yes | F1 closed: sverif::d5_9_go_cgo_has_every_c_function passes; Go generic float wrappers provide f64/f32 and the gate builds cgo. |
| D5.10 | yes | go/variants_test.go::TestD510EveryErrorVariantIsReachedWithDetails passes: InvalidInput (Name rtol), StepSizeTooSmall (T in (0, 2), H finite and nonnegative), TooManySteps (T in [0, 1)), NonFiniteValue (T 0) and SingularMatrix (Column 0) are reached through Solve and LuFactor in float64 and float32; each is matched by errors.As and errors.Is. |
| D5.11 | no | Current inventory: python/tests/test_inventory.py pins the missing names and stubs in python/pyrmathode for both precisions, including new DOP853, Radau, BDF and DAE functions. Passing the inventory records the gap; it does not close it. See the current repair ledger (F4). |
| D5.12 | no | Current native replay generator wasm/examples/fixture_results.rs loads nine extension data pairs; Python and wasm consume these calls. The historical no-tests/data claim is superseded. Full coverage remains open, including Python DOP853/Radau adapters and explicit coverage of new methods. See the repair ledger (F4). |
| D5.13 | SKIPPED | Fresh Rust oracle coverage now has 420 rows across 20 function tags, checked by d5_13_fresh_points_have_five_rows_per_function. This is not a five-input/function/type cross-binding comparison; that harness remains absent (F4). |
| D5.14 | SKIPPED | C replay compares status/detail with native and binding suites cover selected errors; full cross-binding D3 detail-field matrix remains absent (F4). |
| D5.15 | yes | Callback failure contract per binding. wasm: wasm/tests/check-types.mjs rethrows the same JavaScript error from f, g and jac and the instance stays usable. Python: python/tests/test_part2.py::test_callback_exception raises the same exception from the failing callback. Go: go/variants_test.go::TestD515CallbackFailureContract shows a panicking f reaches the caller unchanged and a later Solve succeeds. C: callbacks return void and must not unwind; the C API has no callback failure channel, which is the recorded contract. |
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
| D7.1 | no | Recheck 3: all ten generators rerun into a scratch folder; 18 of 22 files byte-equal, lu_rcond and rosenbrock23_fd pairs differ in the last digits (see Fixture regeneration). Test: `tests/sverif.rs::d7_1_regenerated_fixtures_match_the_audit_table` (F4). |
| D7.2 | yes | python3 -I tools/check_fixtures.py: 5 files match tests/fixtures/MANIFEST. |
| D7.3 | yes | Recheck 3 writer audit: test `tests/sverif.rs::d7_3_no_writer_of_fixtures_calls_the_crate`. |
| D7.4 | no | Current audit excludes error-row sentinels: 2 file pairs have numerical k that is not a power of two; each measured-factor rule and reason is in its spec (see Fixture k inventory). Test: `tests/sverif.rs::d7_4_d7_5_fixture_k_inventory` (F4). |
| D7.5 | yes | Approved disposition (Contract dispositions): the bound of each row is in the row. Test: `tests/sverif.rs::d7_4_d7_5_fixture_k_inventory`. The original row text stays in dod.md. |
| D7.6 | yes | Current tests/sverif.rs has no ignored tests; recheck_report_matches_regression_findings checks the report linkage for any future ignored finding. Historical F6/F7 regressions run and pass. |
| D7.7 | yes | Standard-library scan of every spec validation test path finds no missing file; check_specs and workspace test compilation pass. |
| D7.8 | no | Zero-check gaps repaired in seven suites, both precisions; exhaustive per-argument coverage remains open (see Route P inventory). Test: `tests/sverif.rs::d7_8_route_p_inventory` (F4). |
| D7.9 | yes | tests/replay_guard.rs rejects wrong values, counts, error names and missing checks in both precisions; all seven tests pass. |
| D7.10 | yes | Recheck 3: three hand mutations built in a scratch copy, each killed by a named test; docs/mutants/5-hand-spot-checks.md. Test: `tests/sverif.rs::d7_10_hand_mutations_are_recorded`. |
| D7.11 | yes | F8 resolved: recheck 2 gate run with run-local TMPDIR and XDG_CACHE_HOME (command below) exits 0; the Octave package test, Excel and XLL stages run; last line GATE GREEN. |

SVERIF: B 2026-12-07 dad441966405e6f3a88cf6b33e1da6e100dff0e5
