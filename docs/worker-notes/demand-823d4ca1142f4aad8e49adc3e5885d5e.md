Implement Python linalg and Rosenbrock bindings using the existing ctypes factory.
Check C export coverage and add missing exports through the generator if required.
Add focused tests before implementation; verify callback errors and Rust bit parity.
Run configured Python lint, focused tests, and the project gate; keep changes within the authorized paths.
Baseline tests fail as expected: public binding functions are absent. CodeGraph index has no symbols; reading checkout files directly.
- 2026-12-03T16:11:53Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-823d4ca1142f4aad8e49adc3e5885d5e.md, python/tests/test_part2.py.
Added missing C exports and header generation groups; implementing typed Python API and direct-core bit tests. First build exposed two length-wrapper type errors, now corrected.
Focused baseline now passes (15 tests). Building a standalone Rust runner to record expected bits, then extending Python coverage to every function and callback failure.
All 85 focused Python tests pass, including direct Rust bit parity for both precisions and callback exception identity. Configured ruff checks pass. Added C smoke coverage and API documentation; running the full gate next.
Gate stopped at clippy because new C-export documentation needed backticks around function names; corrected. Trimming repeated bit strings and stub declarations while preserving coverage.
C lint found the expanded smoke function exceeded cognitive complexity; removed redundant result conjunctions from the new smoke checks (Python tests already check every numeric result). Existing C assertions are unchanged.
Full gate has passed clippy and C lint; Rust workspace tests are running. Compacted the binding implementation, stubs and tests to the requested 400-line binding budget.
Workspace Rust tests and C parity tests pass so far. Python still passes all 85 tests after making callback state read-only and limiting copy-back to writable buffers.
All workspace tests, C fixture replay, thread checks and doctests passed. Gate is compiling the no_std test build; waiting for its result before final validation.
Gate passed Rust/std/no_std, microcontroller builds, C header and smoke checks. Go staticcheck then failed writing its default read-only cache; rerunning with XDG_CACHE_HOME in writable temporary storage, without changing project configuration.
The rerun uses writable temporary tool caches; all focused Python checks remain green and no project settings changed. Waiting for the remaining language and binding gate steps.
Writable cache resolved the environment failure. Go lint reports zero issues; race tests and benchmarks pass. Gate is running cross-platform builds before the final binding checks.
Finished: 16 Python functions plus f32 twins, typed stubs, callback exception preservation, missing C exports/header/docs/smoke checks, and 85 passing Python tests. Full gate exited 0 with GATE GREEN using XDG_CACHE_HOME=/tmp/ode-python2-tool-cache. No publish, push, branch change or git write was performed.
