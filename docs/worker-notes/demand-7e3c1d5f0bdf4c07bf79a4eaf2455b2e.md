Fix: the doc lint on this branch fails for public functions that came in with the dev-001 merge (src/linalg.rs).
Plan: run the checker, add the missing rustdoc sections only (no code change), run fn_docs test and gate.
