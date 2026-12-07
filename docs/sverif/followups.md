KEY_TAIL: SVERIF-FIX-R3-1-FRESH-CORE-ORACLES
TITLE: Draw fresh oracle rows for the remaining core methods
SIZE: m
DEPENDS_ON: none
TEXT: F4, D2.7, D2.9-D2.11, D2.13, D2.15, D2.17, D2.19, D2.21-D2.23, D2.26 and D3.7. Add generated fresh rows with route O (mpmath) and route X or S for: step-factor clamp after rejection, initial_step, solve_fixed_richardson, dense output grids, three event functions with findroot times, Rosenbrock stiff steps, fd_jacobian on a smooth nonlinear map, band LU factor/solve/transpose/det and lu_rcond1, f32 references for dense, event, Rosenbrock, band and Richardson, and backward spans for dense, event and Rosenbrock. No ignored test to turn on; add active tests. Never type a reference digit.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator run with the approved oracle interpreter, when tests/sverif.rs reads tests/sverif/generated/fresh_points.tsv, then it holds at least five rows per listed function and type.
2. Given the fresh rows, when tests/sverif.rs compares Rust outputs in f64 and f32, then each agrees with route O within the row bound of its spec.
3. Given docs/sverif/report.md, when the rows D2.7 to D3.7 of this TEXT are read, then each is yes with the name of its passing test.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN and each new test runs in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R3-2-CORE-INPUT-BOUNDARIES
TITLE: Complete the core input and boundary inventories
SIZE: m
DEPENDS_ON: none
TEXT: F4, D1.10, D1.15, D3.2-D3.4, D3.9, D3.10, D3.12, D3.13, D3.15, D3.17-D3.19, D3.21, D3.22 and D3.24-D3.27. Add the missing cases named in the report rows: a per-public-function f32/f64 inventory, +/-infinity in matrix and scalar inputs, NaN/infinity/empty y for solve_dense and step and empty y for all six drivers, two-bad-input precedence for five functions, the y' = y^2 blow-up, nonfinite callbacks per driver, the five error variants with Display, exact step-end events, catch_unwind for extreme inputs, subnormal states, the lu_rcond1 zero estimate, short fd_jacobian slices, integral contributions after an error, a bounded DOPRI5 stiff case and the observer stop with FSAL counts. No ignored test to turn on.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every listed edge input in f32 and f64, when tests/sverif.rs runs, then each call returns its specified value or named error without a panic.
2. Given the public function list, when tests/sverif.rs instantiates each function in both types, then every function is called at least once per type.
3. Given docs/sverif/report.md, when the rows of this TEXT are read, then each is yes with its passing test, or no with a new finding if the code is wrong.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN and each new test runs in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R3-3-CORE-PROPERTIES
TITLE: Prove the remaining core property statements in full
SIZE: m
DEPENDS_ON: none
TEXT: F4, D4.2-D4.10, D4.12, D4.15, D4.16 and D4.18. The current tests prove one pair or one problem each. Extend them to the full scope of each statement: all adaptive methods for tolerance, scaling, reversibility and time rescaling; the Kepler invariant; polynomial exactness for all 11 tableaus; step counts against an independent mirror; interior dense output against the observer step Hermite form; event-time monotonicity under root shift; Richardson arithmetic. No ignored test to turn on.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given drawn smooth problems for every applicable method, when tests/sverif.rs checks each listed property, then each passes at its specified bound in f64 and f32.
2. Given the 11 tableaus, when tests/sverif.rs integrates polynomials of degree up to the order, then each result is exact within the row bound.
3. Given docs/sverif/report.md, when the rows D4.2 to D4.18 of this TEXT are read, then each is yes with its passing test.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN and each new test runs in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R3-4-BINDING-EVIDENCE
TITLE: Complete binding error, export and replay inventories
SIZE: m
DEPENDS_ON: none
TEXT: F4, D5.5-D5.7 and D5.10-D5.15. Add a null-pointer-per-function C test, compare wasm functionNames and .d.ts types with the C list, reach each wasm and Go error variant with its details, inventory Python names and stubs against the C functions, inventory data-file replay coverage of wasm, Go and Python, compare five fresh inputs per function and type across bindings, and record the callback failure contract per binding. No ignored test to turn on. Do not widen the Go tolerance above one ulp.
Files it may change: capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each C function, when a null required pointer is passed, then the C test gets RM_ODE_NULL_POINTER and no abort.
2. Given the export lists, when the wasm, Go and Python tests compare them with the C list, then no name is missing and each type declaration exists.
3. Given five fresh inputs per function and type, when each binding suite compares with Rust, then C, wasm and Python agree in bits and Go within one ulp, and error variants and details agree.
4. Given docs/sverif/report.md, when the rows D5.5 to D5.15 of this TEXT are read, then each is yes with its passing test.
5. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN and each new test runs in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R3-5-VERIFICATION-AUDIT
TITLE: Close criterion wording and the generation and tolerance audits
SIZE: m
DEPENDS_ON: none
TEXT: F4, D1.21, D1.22, D2.24, D3.5, D3.20, D6.10, D7.1, D7.3-D7.5, D7.8, D7.10 and D7.11. For the five criterion defects (D1.21, D2.24, D3.5, D3.20, D7.5) the owner approves the contract dispositions in docs/sverif/report.md, and the rows record yes against the disposition with its test. Regenerate every fixture into a scratch folder and compare, audit the writer imports of tools and tests, audit each fixture k against its spec, inventory per-argument route-P coverage, rerun three hand mutations in a scratch build, inventory upstream features from approved sources only, and record D7.11 from the gate run of this row. No ignored test to turn on. Do not change numerical code or PLAN.md.
Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs, tools/sverif/fresh_points.py, docs/mutants/.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the five criterion defects, when tests/sverif.rs reads docs/sverif/dod.md and docs/sverif/report.md, then the original text stays and each row is yes against its approved disposition.
2. Given a scratch output folder, when the fixture generators run into it, then tests/sverif.rs finds every regenerated file equal to the committed file.
3. Given the mutant reports, when three hand mutations are built in a scratch copy, then each is killed by a named test and the report records it.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN and each new test runs in under 5 seconds.
