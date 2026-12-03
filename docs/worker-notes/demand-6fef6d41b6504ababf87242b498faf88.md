Investigate retained WebAssembly fixture replay failure at function 14.
Keep changes within the named replay, gate, and documentation paths.
Reproduce failure, correct argument packing, and verify all fixture routes.
Run focused checks, negative checks, and the project gate; record counts and timing.
- 2026-12-03T14:15:42Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-6fef6d41b6504ababf87242b498faf88.md.
Reproduced function 14 BadCall on short_a; adding native-only storage checks and explicit ABI rejection checks.
Native example now succeeds: 1397 replay calls plus separate malformed-storage records. Full gate started; auditing unsupported tableau coverage before selecting any ABI change.
Both missing-prerequisite gate branches pass: no Node and no wasm target print SKIPPED and end GATE GREEN. Full gate compiling workspace tests.
Focused checks pass: example emits 1397 R records and 10 N storage-error checks; clippy passes. Confirmed six fixture tableaux have no ABI method code, requiring owner choice for full coverage.
Workspace and no_std tests passed; gate has reached C library checks. Preparing negative checks and an owner question on unrepresentable tableau fixtures.
Gate reached Go lint; preparing isolated script copies for missing Functions member and swapped WebAssembly call arguments. No production ABI edit.
