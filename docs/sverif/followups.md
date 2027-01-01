KEY_TAIL: SVERIF-FIX-R4-1-PYTHON-NAMES-AND-STUBS
TITLE: Give the 18 missing C functions a Python name and stub
SIZE: m
DEPENDS_ON: none
TEXT: F4, D5.11. python/tests/test_inventory.py pins 18 C functions with no Python name or stub in f64 and f32 (default_options, error_norm, hermite, initial_step, method_stages, richardson_work_len, solve, solve_dense, solve_event, solve_event_dir, solve_fixed, solve_fixed_richardson, solve_integral, solve_with, step, validate_options, version, work_len). Add each name or record it as C-only with the reason, and tighten the inventory test so that the gap list is empty. No ignored test to turn on.
Files it may change: python/ricemath_ode/, python/tests/, docs/python.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each C function, when python/tests/test_inventory.py runs, then each has a Python name and a stub in f64 and f32, or is in the C-only list with a reason.
2. Given each new Python name, when its replay or smoke test runs, then it agrees in bits with the C result.
3. Given docs/sverif/report.md, when row D5.11 is read, then it is yes with its passing test.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN and each new test runs in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R4-2-BINDING-REPLAY-AND-CROSS-CHECK
TITLE: Replay data files and fresh inputs across the bindings
SIZE: m
DEPENDS_ON: none
TEXT: F4, D5.12, D5.13 and D5.14. wasm and Python replay only fixture_results.tsv; no tests/data file has a wasm or Python replay. No harness compares five fresh inputs per function and type across C, wasm, Go and Python, and no matrix compares the D3 error details across the bindings. Add the data-file replays, the fresh-input comparison and the error-detail matrix. No ignored test to turn on. Do not widen the Go tolerance above one ulp.
Files it may change: wasm/tests/, python/tests/, go/*_test.go, go/cgo/*_test.go, capi/tests/, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each tests/data file, when the wasm and Python suites run, then each file is replayed and agrees in bits with Rust.
2. Given five fresh inputs per function and type, when each binding suite compares with Rust, then C, wasm and Python agree in bits and Go within one ulp.
3. Given each D3 error case, when each binding calls it, then the error variant and its detail fields agree with Rust.
4. Given docs/sverif/report.md, when rows D5.12 to D5.14 are read, then each is yes with its passing test.
5. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN and each new test runs in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R4-3-FIXTURE-AUDIT-GAPS
TITLE: Close the fixture regeneration, k and route P gaps
SIZE: m
DEPENDS_ON: none
TEXT: F4, D6.10, D7.1, D7.4 and D7.8. The generators of lu_rcond and rosenbrock23_fd are not bit-reproducible (D7.1); four extension file pairs write k that is not a power of two (D7.4); seven test files have no InvalidInput check and tableau has no test file (D7.8); D6.10 has no tool proof of the provenance declaration. Make the two generators reproducible or record an owner-approved tolerance for the compare, add the per-argument InvalidInput tests, record the k rule of each extension spec, and record D6.10 against an approved provenance procedure. No ignored test to turn on. Do not change numerical code.
Files it may change: tools/oracle/, tests/data/, tests/, docs/sverif/report.md, docs/sverif/dod.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a scratch output folder, when every fixture generator runs into it, then tests/sverif.rs finds each regenerated file equal to the committed file.
2. Given every fixture and data file, when tests/sverif.rs reads each k, then each k is a power of two or matches the recorded rule of its spec.
3. Given each spec test file, when tests/sverif.rs counts InvalidInput checks, then no file has zero.
4. Given docs/sverif/report.md, when rows D6.10, D7.1, D7.4 and D7.8 are read, then each is yes with its passing test.
5. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN and each new test runs in under 5 seconds.

## Repair ledger (2027-01-01)

The work definitions above are retained. This ledger records the current evidence without
assigning a new grade. `tests/sverif.rs::open_findings_have_current_dispositions` requires
an entry for every statement that recheck 3 left open.

| Statement | Disposition and proof or remaining work |
|---|---|
| D5.11 | repaired helper gap: `python/tests/test_inventory.py::test_public_numeric_helpers_match_c_bits` compares seven newly public helper families with C, using five fresh norm inputs in both precisions and both backends. `default_options`, `validate_options`, `error_norm`, `method_stages`, `work_len`, `richardson_work_len` and `version` now have public names and stubs. `python/tests/test_pyo3_parity.py` checks signatures and error details. Full solver and interpolation adapters remain open in `PYTHON_GAP`: these require public Python APIs and both backend implementations, not raw ctypes declarations. |
| D5.12 | repaired in part: `wasm/examples/fixture_results.rs` now loads the nine extension file pairs, and `python/tests/test_replay.py::test_fixture_rows_replay` consumes those native calls, as does `wasm/tests/replay.mjs`. The old claim that these suites replay no tests/data file is false. Full closure remains open: Python has no DOP853 or Radau data adapter, and newly added methods must be included rather than excluded by a blanket name prefix. |
| D5.13 | open: `tests/sverif.rs::d5_13_fresh_points_have_five_rows_per_function` checks fresh Rust oracle coverage, not cross-binding equivalence. A shared five-input-per-function-and-type harness across Rust, C, wasm, Python and pure Go is still required. Existing fixture replay must not be relabeled as fresh-input evidence. |
| D5.14 | open: `capi/tests/replay.rs` and the Python/wasm replay suites check selected errors. A common D3 table with every requested case and every detail field, including reason, index and found value, is still required across bindings. Matching a status code and field alone is insufficient. |
| D6.10 | open: `tests/sverif.rs::d6_5_spec_citations_are_in_provenance` checks the source register. No prohibited source was read for these repairs. Historical absence of copied text cannot be proved from the current tree or a name search; it needs a provenance review of the original source material. No external page is fetched in this task. |
| D7.1 | open: `tests/sverif.rs::d7_1_regenerated_fixtures_match_the_audit_table` preserves the recorded byte audit. The four platform-dependent outputs in the report are not silently replaced. Reproduction needs the generator headers' Python, mpmath, numpy and scipy versions and floating-point backend; a matching package version alone does not fix BLAS differences. A portable route-X tolerance comparison is useful numerical evidence but cannot establish byte equality. |
| D7.4 | repaired audit interpretation in part: `tests/sverif.rs::d7_4_d7_5_fixture_k_inventory` now excludes error-row sentinels from numerical bounds. The finite-difference Jacobian and Richardson pairs have no non-power-of-two numerical bound. The other two pairs remain open under PLAN.md D12: their exact measured-factor rules and reasons are recorded in the corresponding specs, without widening any bound or changing a fixture. Replacing them with larger powers of two would weaken checks and is not done. |
| D7.8 | repaired zero-check gaps: `invalid_storage_precedes_callback` in tests/cash_karp.rs, tests/dopri5.rs, tests/rkf45.rs, tests/solve.rs and tests/step.rs, `tests/rosenbrock23.rs::invalid_storage_precedes_callbacks`, and `tests/fixed_tableaus.rs::invalid_steps_precede_callback` exercise invalid calls in both precisions before callbacks. The inventory now requires every existing per-spec test file to contain a direct InvalidInput check. Exhaustive per-argument coverage remains open: a name count is a lower bound, not proof of every argument; shared checks are in tests/sverif.rs. |

No ignored test remains in tests/sverif.rs. Historical `SKIPPED` text in dod.md describes
source downloads; it is retained because downloads and mutation runs are excluded here.
The full gate is reserved for the factory in this session; focused checks are recorded in
the worker notes. These repairs do not claim `GATE GREEN` without running the gate.
