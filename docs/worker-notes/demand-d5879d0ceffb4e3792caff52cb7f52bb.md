Implement ODE-LU-SOLVE in the assigned module, test, and spec files.
Read the plan and stub, then write replay and property tests and confirm they fail.
Implement allocation-free partial-pivot LU in the documented operation order.
Run focused tests in both feature modes and the configured gate; record results here.
Wrote replay and route P tests first; focused test fails with E0432 for the two missing LU items as required. Next implement the documented operation order.
Implemented both functions; f64/f32 fixture replays pass (17 value rows and 2 error rows each). Route P pivot expectation conflicts with first-largest ties: actual [1,1,2], packet asks [1,2,2]. Asked owner; preserving algorithm while checking gate.
