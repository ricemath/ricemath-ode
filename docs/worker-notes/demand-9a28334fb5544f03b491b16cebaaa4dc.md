I will inspect the repository rules and the existing mutation coverage before changing tests.
I will preserve production code and use exact mathematics or existing fixtures for assertions.
I will verify the listed mutations individually if cargo-mutants is unavailable, then run the project gate.
The existing five regression tests pass in 0.05 s; cargo-mutants 27.1.0 is available and is checking 195 mutations against the current source.
Added step-order equality and neighboring-order boundary checks, including u32::MAX, and exact dense evaluation/rejection counts; all six focused tests pass in 0.03 s.
The gate has passed fixture/spec/rustdoc/format checks and reached clippy; the mutation baseline passed, with no missed or timeout result reported yet. Production files remain unchanged.
- 2026-12-04T12:39:52Z launcher: no commit for 60 s; 183 s elapsed. Files changed so far: docs/mutants/2-dense-options.md, docs/worker-notes/demand-9a28334fb5544f03b491b16cebaaa4dc.md, tests/mutants_2_dense_options.rs.
Clippy and lint-standard checks passed; C release build passed and C analysis is running. Mutation testing continues without a reported failure.
Full mutation builds are slow (one observed build took 151 s); I am additionally isolating the six requested mutations with the regression test target while the full run continues.
Focused cargo-mutants verification completed: exactly five caught and the equivalent tableau comparison missed, with zero timeouts. Full mutation and gate runs continue.
- 2026-12-04T12:43:27Z launcher: no commit for 60 s; 397 s elapsed. Files changed so far: docs/mutants/2-dense-options.md, docs/worker-notes/demand-9a28334fb5544f03b491b16cebaaa4dc.md, tests/mutants_2_dense_options.rs.
The six requested mutations are accounted for in the documentation; broader verification is still running with no new reported failure.
The full run reported the expected equivalent tableau survivor. Gate standard Rust tests passed, including the regression target in 0.19 s; bindings and remaining gate checks continue.
- 2026-12-04T12:46:01Z launcher: no commit for 60 s; 552 s elapsed. Files changed so far: docs/mutants/2-dense-options.md, docs/worker-notes/demand-9a28334fb5544f03b491b16cebaaa4dc.md, tests/mutants_2_dense_options.rs.
Workspace tests and doctests passed; no_std tests are building. Full mutation progress was 37 caught and one documented equivalent out of 38 completed cases.
No new mutation failure or gate error has appeared; no_std compilation and the broader mutation check continue.
No_std tests, rustdoc and C smoke checks passed; Go gate checks are running. Mutation progress reached 53 caught plus the equivalent comparison, with no timeouts.
Go build/vet/format passed; static analysis and the full mutation check continue. There are still no additional reported survivors.
Gate stopped at staticcheck because its default cache is read-only. I am rerunning with XDG_CACHE_HOME under target/; no source or gate configuration changes are needed.
Gate retry uses a writable cache in target/. Full mutation verification continues; no new test or production change was needed.
Gate retry has passed clippy and lint checks again with the writable cache; the full mutation run continues without additional reported survivors.
