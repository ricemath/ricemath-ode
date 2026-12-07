KEY_TAIL: SVERIF-FIX-R2-1-SINGULAR-LU-SOLVES
TITLE: Return singular errors from dense and band factor solves
SIZE: m
DEPENDS_ON: none
TEXT: F6, D3.11. Reject zero U diagonals in supplied dense and band factors with the first zero pivot column. Turn on tests/sverif.rs::d3_11_dense_solve_zero_diagonal_finding and d3_11_band_solve_zero_diagonal_finding. Preserve validation precedence and successful-solve arithmetic; add f32 coverage.
Files it may change: src/linalg.rs, tests/linalg.rs, tests/band_lu.rs, tests/sverif.rs, spec/linalg.yaml, spec/band_lu.yaml.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given singular supplied factors, when the two named tests/sverif.rs regressions run without ignore, then both return SingularMatrix with column 1.
2. Given f32/f64 factors with a zero first or last diagonal, when tests/linalg.rs and tests/band_lu.rs solve, then they name the first zero column and preserve invalid-input precedence.
3. Given valid factorizations, when dense and band replay tests run, then existing oracle bounds still pass and each new test finishes in under one minute.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN; no Petri change or whole-board read occurs.

KEY_TAIL: SVERIF-FIX-R2-2-DOCUMENTATION-CONTRACTS
TITLE: Complete numerical and binding documentation contracts
SIZE: m
DEPENDS_ON: none
TEXT: F7, D6.2-D6.4 and D6.6. Add the missing LU units/citation read state, Richardson caller-type f32 rule and runnable integral example; inventory other public docs too. Turn on d6_2_lu_factor_documents_units_and_citation, d6_3_richardson_documents_f32_computation and d6_4_integral_has_runnable_example in tests/sverif.rs. Document Python extension names and error mapping. Never invent a read citation locator or change numerical behavior.
Files it may change: src/linalg.rs, src/fixed.rs, src/dense.rs, docs/python.md, docs/c-api.md, docs/wasm.md, docs/go.md, tests/sverif.rs, tests/doc_examples.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the three F7 ignored regressions, when tests/sverif.rs runs them without ignore, then all pass with accurate function-local documentation.
2. Given each public numerical function, when tests/doc_examples.rs and Rust doctests check its runnable example, then the result agrees with an independently generated oracle at the documented bound.
3. Given binding export inventories, when tests/doc_examples.rs checks binding docs, then every function and error mapping is named, including Python solve_integral, solve_event_dir and solve_fixed_richardson.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN; new tests finish in under one minute, with no Petri change or whole-board read.

KEY_TAIL: SVERIF-FIX-R2-3-FRESH-CORE-ORACLES
TITLE: Extend fresh numerical evidence to remaining core methods
SIZE: m
DEPENDS_ON: none
TEXT: F4 oracle gaps: D2.1-D2.3, D2.5-D2.7, D2.9-D2.11, D2.13, D2.15, D2.17, D2.19, D2.21-D2.23, D2.26 and D3.7. Add reproducible fresh core rows with O/X/S as requested, including new closed-form problems, all tableaus, dense/events, stiff and matrix extensions. Match actual f32 tolerances in upstream runs. No ignored regression to turn on; add active tests. Keep fixtures and production unchanged; never type reference digits.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given generated fresh inputs, when tests/sverif.rs compares core outputs and errors against independent oracle routes, then every listed missing numerical case has named passing evidence in docs/sverif/report.md.
2. Given each f32 solve tolerance, when the generator calls SciPy, then it uses that same effective tolerance and tests/sverif.rs checks the precision-specific bound.
3. Given all 11 tableaus, when the generator checks exact rational order conditions and tests/sverif.rs replays fresh steps, then the declared orders, solution and error vectors agree.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN; new tests finish in under one minute, with no Petri change or whole-board read.

KEY_TAIL: SVERIF-FIX-R2-4-CORE-BOUNDARIES-PROPERTIES
TITLE: Prove remaining core boundary and property statements
SIZE: m
DEPENDS_ON: none
TEXT: F4 core gaps: D1.10/D1.15, D3.2-D3.4/D3.9-D3.10/D3.12/D3.15/D3.17-D3.19/D3.21-D3.22/D3.24-D3.27, D4.2-D4.10/D4.12/D4.15-D4.16/D4.18. Add the explicitly missing cases from the report, including complete finite-input/slice inventories and independent properties. No ignored regression to turn on. Respect row bounds and distinguish input-check coverage from numerical properties.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all listed edge inputs and both precisions, when tests/sverif.rs runs, then every applicable call returns its specified value or named error without panic.
2. Given drawn smooth problems and matrices, when tests/sverif.rs checks the listed properties, then each statement has an independent passing assertion at its specified bound.
3. Given default options and public generic APIs, when tests/sverif.rs asserts defaults and instantiates both precisions, then all fields and functions have explicit coverage.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN; new tests finish in under one minute, with no Petri change or whole-board read.

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-EVIDENCE
TITLE: Complete fresh binding agreement and error inventories
SIZE: m
DEPENDS_ON: none
TEXT: F4, D5.5-D5.7/D5.10-D5.15. Compare five fresh inputs per numerical function and type against Rust across C, wasm, Go pure/cgo and Python; audit full fixture/data replay coverage and error detail equivalence. Clarify callback contracts without attempting to unwind across C. No ignored regression to turn on. Do not widen Go tolerance above one ulp or substitute original fixtures for fresh inputs.
Files it may change: capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given five fresh inputs per function and type, when the binding test suites compare with Rust, then C/wasm/Python agree in bits and Go pure within one ulp.
2. Given the report's D3 invalid-input inventory, when binding suites run, then each binding agrees on error variant and every applicable detail field, including null pointers and callback failures under its supported contract.
3. Given export and fixture inventories, when tests/sverif.rs and binding suites check them, then all declared functions and generated fixture/data files have explicit replay coverage.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN; new tests finish in under one minute, with no Petri change or whole-board read.

KEY_TAIL: SVERIF-FIX-R2-6-VERIFICATION-AUDIT
TITLE: Resolve verification wording and complete audits and package checks
SIZE: m
DEPENDS_ON: none
TEXT: F4 and F8, D7.11 and D1.21-D1.22, D2.24, D3.5/D3.20, D6.5/D6.9-D6.10, D7.1/D7.3-D7.5/D7.8/D7.10. Document the five contradictory criteria and reconcile verification wording with approved contracts; preserve original acceptance text. Inventory citations without reading unapproved sources, extend validation-report coverage, regenerate references only in scratch output, audit tolerances/input arguments and spot-check three mutants. No ignored regression to turn on. Resolve the MATLAB package-test directory conflict with the mandated run-local TMPDIR; the existing test_pkg block must pass without suppressing its assertion or skipping checks. Do not change numerical behavior to satisfy erroneous wording or change PLAN.md without owner authorization.
Files it may change: docs/sverif/dod.md, docs/sverif/report.md, docs/validation-report.json, PROVENANCE.md, examples/validation_report.rs, tests/validation_report.rs, tests/sverif.rs, tools/sverif/fresh_points.py, docs/mutants/, matlab/tests/test_pkg.m, tools/matlab/pkg.m.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the five criterion defects, when tests/sverif.rs runs and the verification report is read, then each original statement remains quoted with its contract-based disposition and numerical code remains unchanged.
2. Given every spec citation and public function, when tests/validation_report.rs and the citation audit run, then provenance covers all named sources with truthful read states and measured validation covers extensions.
3. Given generated references, tolerance rules and mutant reports, when the audit tests in tests/sverif.rs run against scratch outputs and three spot mutations, then generation, bounds and mutation outcomes have reproducible evidence without protected fixture edits.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN; new tests finish in under one minute, with no Petri change or whole-board read.
