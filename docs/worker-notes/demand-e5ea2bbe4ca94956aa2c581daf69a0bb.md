Implement ODE-EVENT-DIRECTION within the named event, test, spec and oracle paths.
Read project plan and rules; preserve existing solve_event behavior via a shared implementation.
Generate independent event reference data, prove tests fail first, then check both float types and no_std.
Run the project gate and record results; do not change protected shared files or publish.
Existing event bisection can be shared; CodeGraph index has zero files, so direct checkout reads are needed. New fixtures stay outside protected tests/fixtures.
Fail-first compilation confirms solve_event_dir is absent on the base. Added shared directed event path, independent generator and replay tests; checking generated references and lint requirements next.
All focused tests pass (316 rows per float type plus bitwise compatibility). Required nine-argument API hits the existing eight-argument clippy limit; no lint exception or protected config was changed. Checking no_std and other diagnostics before documenting owner decision.
Focused std and no_std suites pass. Gate run requested; remaining blocker is required API versus lint standard. Preparing the concrete owner question without modifying protected lint files.
Recorded NEEDS_OWNER.json: recommend an explicit narrow API lint exception and baseline authorization; alternative is owner replanning to group arguments. No protected config or fixture was changed. Final verification pending for the complete no_std suite.
Final: full std and no_std tests and doctests pass; new event_dir tests take under 0.3 s per suite. Ruff, formatting, specs and fixture integrity pass. Diagnostic clippy passes with only too_many_arguments disabled on the command line; the unchanged gate fails solely on the required nine-argument API. Work stops pending the owner choice in NEEDS_OWNER.json; no lint waiver was added.
