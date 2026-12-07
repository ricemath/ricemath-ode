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
