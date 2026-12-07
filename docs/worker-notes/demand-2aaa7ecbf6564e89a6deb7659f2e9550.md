Added zero-U-diagonal checks to lu_solve and band_lu_solve (after input validation, before b changes).
Un-ignored two sverif tests; added f32/f64 tests in tests/linalg.rs and tests/band_lu.rs.
Focused tests pass. Running tools/gate.sh next.
