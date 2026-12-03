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
wasm/tests/check-types.mjs: exit 0 in 0.092s; positive check passes.
wasm/tests/replay.mjs: exit 0 in 0.483s; positive check passes.
target/wasm-negative/tests/check-types.mjs: exit 1 in 0.054s; negative check rejected mutation.
target/wasm-negative/tests/replay.mjs: exit 1 in 0.500s; negative check rejected mutation.
Both negative checks reject mutations (2 declaration failures; 42 wasm argument-swap differences). First full gate blocked on read-only staticcheck cache; retry uses target/cache.
Recorded NEEDS_OWNER.json: full fixture coverage needs either protected ABI method extensions or an explicit native-only exception for unrepresentable fixtures. No ABI change made.
- 2026-12-03T14:21:44Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-6fef6d41b6504ababf87242b498faf88.md, wasm/examples/fixture_results.rs, wasm/tests/replay.mjs.
Gate retry continues with writable target caches; positive and negative replay checks already verified.
Full gate retry with writable lint caches: exit 0, 132.718s.
Final: full tools/gate.sh passes with writable XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/: exit 0 in 132.718s, last line GATE GREEN. Types: 3 exports/31 members; replay: 1397 equal-bit R records and 10 native N records.
Stopping for owner scope choice in NEEDS_OWNER.json. Review failure is resolved; all-fixture implementation remains incomplete because six required fixed tableaux lack ABI method codes. Both negative script checks and both prerequisite-skip branches pass.
