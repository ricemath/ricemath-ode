Implement matrix_norm1 and LU reciprocal condition estimation within the assigned file set.
Start with a failing Rust integration test, then implement the numerical routines.
Generate oracle rows with independent high precision and NumPy checks.
Run focused tests and the declared gate; preserve all protected files.
Read project rules and existing LU tests; CodeGraph index is empty, so used direct source fallback.
Initial focused test fails with unresolved matrix_norm1 and lu_rcond1 imports, proving the base lacks this row.
Implemented row-order matrix norm and bounded Hager iteration using existing LU solves and validation.
Generated 30 numeric and four error rows per precision; running focused oracle and property tests.
Focused tests pass (2 tests, 0.01 s); clippy passes. Fixing five generator lint findings and checking the 400-line limit.
Focused oracle replay and reciprocal inequality pass in both precisions; reducing redundant lines to meet the row limit.
NumPy exact norm assertion needed the specified integer-only restriction; fixed it and regenerated both tables.
Gate has passed std and no_std suites; fixture provenance, bounds, and integer NumPy norm checks are complete.
Final: GATE GREEN, including no_std and microcontroller build; focused tests pass after regenerating with row-order rounded norm; 398 added lines including this note.
