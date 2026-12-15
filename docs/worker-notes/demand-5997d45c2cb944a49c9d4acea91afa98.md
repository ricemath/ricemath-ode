Implement the Ada Rosenbrock23 row within the 400-line budget.
Read the repository plan and existing Rust, Go, and Ada interfaces first.
Write focused tests before the port, then run Ada tests and the declared gate.
Keep changes in ada/ plus this required progress record; do not alter fixtures.
The module now has six public functions; full drivers and all tests exceed 400 lines. Use the packet continuation provision: port the shared step and workspace sizes first, leaving fd_jacobian and both adaptive drivers to a continuation.
Added tests first: 64 step fixtures per precision, local order, singular W, input order and saturating workspace sizes. The initial direct test build needs the gate's AUnit project wrapper; retrying through that wrapper before implementation.
The test-first AUnit build failed on the missing Rosenbrock package as intended. Added workspace sizing and the step kernel; corrected Ada slice indexing to preserve arbitrary caller bounds. Building and running the focused AUnit suite now.
All step fixture rows and local-order checks passed before the singular-W assertion failed for Float. The Rust singular test uses f64 only; restrict that construction to Long_Float and add an exactly representable Float singular construction. Next split the kernel to keep subprograms under 80 lines.
Split the estimator and test helpers so each new subprogram stays within 80 lines. The Float singular case now uses an exact quarter scaling; rerunning AUnit before the complete gate.
The singular Float construction rounded W to epsilon/2. Adjusted its step to the adjacent representable value; the f64 construction remains the Rust test. Preserved the Rust order by forming the first-stage RHS after factorization. Checking the 400-line budget before gate.
The 400-line count is now 399 including this record before final notes. A replay-index refactor exposed a duplicate offset; correct it before finishing the gate. The continuation must add finite differences, adaptive drivers, their replays and the stiffness/reuse property tests.
Corrected the replay offset after the index refactor. The full gate has passed fixture integrity, specs, formatting and Rust clippy; C lint is running. No fixtures or protected implementation files changed.
A compact problem-enum rename initially missed the formatted declaration; corrected it and rebuilt. The gate is now running Rust tests. The partial deliverable retains all 64 step fixtures per precision and the existing Ada suite.
Both singular cases now pass. The validation test hit Ada's checked conversion of f64 infinity to Float before calling the function; use NaN for the nonfinite h case. Removed duplicate internal forward declarations to leave room for required progress notes within 400 added lines.
Restored the forward declarations required by GNAT style and shortened test calls instead. The full gate passed Rust std/no_std tests and is checking ARM64 SIMD. Continue with Ada replay and the remaining language checks.
