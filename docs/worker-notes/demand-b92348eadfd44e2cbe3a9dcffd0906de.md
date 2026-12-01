Implement the Rosenbrock 2(3) row using the repository stub and shared helpers.
Write replay and mathematical property tests first and confirm the missing items fail.
Keep changes within the three row files plus this required progress record.
Run focused tests, no_std tests, and the declared project gate; record any fixture mismatch.
- 2026-12-01T11:22:44Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-b92348eadfd44e2cbe3a9dcffd0906de.md, tests/rosenbrock23.rs.
The new replay and property tests fail on the three missing public items; implementing the specified operation order and cached derivative now.
Implemented step and adaptive solver; all five focused tests pass, including both replay types, order, stiffness advantage, and singular W. Checking no_std and the full gate next.
Focused no_std tests also passed. The first gate found a private-helper argument-count lint; grouped time and step size and aligned standalone callback order with the stub, then reran the gate.
The gate passed clippy and every runtime test, then found missing closure type annotations in the step documentation example. Added explicit types and rerunning the complete gate.
Complete: tools/gate.sh exited 0 with GATE GREEN, including all replay/property tests, doctests, no_std host tests, and the microcontroller build; fixtures and protected modules remain unchanged.
