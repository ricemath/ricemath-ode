Implement the Ada Rosenbrock23 row within the 400-line budget.
Read the repository plan and existing Rust, Go, and Ada interfaces first.
Write focused tests before the port, then run Ada tests and the declared gate.
Keep changes in ada/ plus this required progress record; do not alter fixtures.
The module now has six public functions; full drivers and all tests exceed 400 lines. Use the packet continuation provision: port the shared step and workspace sizes first, leaving fd_jacobian and both adaptive drivers to a continuation.
Added tests first: 64 step fixtures per precision, local order, singular W, input order and saturating workspace sizes. The initial direct test build needs the gate's AUnit project wrapper; retrying through that wrapper before implementation.
