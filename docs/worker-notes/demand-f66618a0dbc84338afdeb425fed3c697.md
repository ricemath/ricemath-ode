Implement the assigned root release files and CI workflow without changing the task plan.
Read repository rules and current gate prerequisites before editing.
Add release metadata validation with passing and rejected DOI cases.
Run focused Node tests and the declared tools/gate.sh gate; record results here.
Added failing release tests, seed metadata, pinned CI actions, runner provisioning, and the isolated standard-library gate check.
Focused prerequisite/release suite passes all 63 tests; bash syntax checks pass. Started the complete offline gate.
All 64 focused tests pass, including the actual CI workflow contract and action-pin check. Full gate has passed release validation, fixture/spec checks, Rust lint, and C/JavaScript/Python/shell lint; Rust tests are running.
First full gate passed workspace tests but stopped after an in-place edit shifted Bash’s read offset in the running script. Diff and syntax are correct; rerunning the full gate with all source files held unchanged.
