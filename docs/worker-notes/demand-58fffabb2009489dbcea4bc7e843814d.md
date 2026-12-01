Implement the RKF45 row using the repository plan, stub coefficients, and spec.
Write Rust replay and property tests first and confirm the missing constant fails.
Add the tableau, mark its spec implemented, and run focused tests and the project gate.
Keep changes within the row files plus this required worker record; do not change fixtures.
Read the plan, provenance, stub, spec, and seed test forms; new tests fail with E0432 because RKF45 is absent. Next add the exact fractional tableau and run replay tests.
