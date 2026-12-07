# Worker notes: ODE-SVERIF-4-RECHECK-3

Plan: read report.md and followups.md, find open findings and ignored tests in tests/sverif.rs.
Un-ignore tests whose fix rows merged, run `cargo test --offline --test sverif`, close passing findings.
Retry SKIPPED statements with mpmath, update the report grade line, rewrite followups.md, run the gate.
- start: notes written, reading report.
