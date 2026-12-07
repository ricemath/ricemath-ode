# Worker notes: ODE-SVERIF-FIX-R3-4-BINDING-EVIDENCE

Plan: read AGENTS.md and docs/sverif/report.md rows D5.5-D5.15, then add the binding tests
(C null-pointer per function, wasm/Go/Python export inventories, error variants, replay and
cross-binding agreement) under the allowed test folders only, update report rows, and keep
tools/gate.sh green. Tests only; no library code changes.

- start: reading AGENTS.md, report.md, existing binding tests.
- capi/tests/null_pointer.rs: 63 null calls, all kind 6, passes (D5.5).
- wasm/tests/check-types.mjs: functionNames vs C list, d.ts names, 5 variants x 2 types, f/g/jac throw rethrown; passes (D5.6, D5.7, wasm part of D5.15).
- python/tests/test_inventory.py written (D5.11), not run: turn budget ran out.
- last: not done: Go variant test (D5.10), Go/Python callback matrix (D5.15), replay inventory (D5.12),
  five-fresh-input cross-binding harness (D5.13), D3 detail matrix (D5.14), full gate run.
