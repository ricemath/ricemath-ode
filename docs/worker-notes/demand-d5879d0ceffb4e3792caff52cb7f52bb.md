Implement ODE-LU-SOLVE in the assigned module, test, and spec files.
Read the plan and stub, then write replay and property tests and confirm they fail.
Implement allocation-free partial-pivot LU in the documented operation order.
Run focused tests in both feature modes and the configured gate; record results here.
Wrote replay and route P tests first; focused test fails with E0432 for the two missing LU items as required. Next implement the documented operation order.
Implemented both functions; f64/f32 fixture replays pass (17 value rows and 2 error rows each). Route P pivot expectation conflicts with first-largest ties: actual [1,1,2], packet asks [1,2,2]. Asked owner; preserving algorithm while checking gate.
Gate passes fixture/spec checks, formatting, clippy and lint checks, then stops at the disputed pivot assertion. Added overflow, invalid pivot, reused factor and trailing-storage coverage; continuing no_std and documentation checks while owner answer is pending.
Final verification: focused tests 7 pass, 1 fails only on the conflicting pivot vector; its residual assertions pass. no_std focused tests excluding that assertion: 7 pass; doctests: 9 pass; clippy clean. Recorded the mathematical specification conflict in NEEDS_OWNER.json, recommending [1,1,2]. Gate cannot reach GATE GREEN until the owner resolves that expectation; no protected source, fixture, tool or dependency was changed.
