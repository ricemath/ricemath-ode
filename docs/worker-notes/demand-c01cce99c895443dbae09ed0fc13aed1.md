# Worker notes: ODE-SVERIF-FIX-R3-4-BINDING-EVIDENCE

Plan: read AGENTS.md and docs/sverif/report.md rows D5.5-D5.15, then add the binding tests
(C null-pointer per function, wasm/Go/Python export inventories, error variants, replay and
cross-binding agreement) under the allowed test folders only, update report rows, and keep
tools/gate.sh green. Tests only; no library code changes.

- start: reading AGENTS.md, report.md, existing binding tests.
