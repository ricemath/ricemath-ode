Implement the RKF45 row using the repository plan, stub coefficients, and spec.
Write Rust replay and property tests first and confirm the missing constant fails.
Add the tableau, mark its spec implemented, and run focused tests and the project gate.
Keep changes within the row files plus this required worker record; do not change fixtures.
Read the plan, provenance, stub, spec, and seed test forms; new tests fail with E0432 because RKF45 is absent. Next add the exact fractional tableau and run replay tests.
Implemented RKF45 and marked its spec implemented; all seven focused tests pass with the required fixture counts. Gate found assertions_on_constants for fsal; changed that assertion to a const block and will rerun the gate.
Final validation: tools/gate.sh exits 0 with GATE GREEN; replay and property tests pass in default and no_std modes, doctests and the microcontroller build pass. Base comparison confirms only the three row files and this required worker record changed; no fixture or protected seed file changed. Work complete.
