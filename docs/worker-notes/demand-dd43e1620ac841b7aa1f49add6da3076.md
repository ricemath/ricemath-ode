I will check the Go package documents and the repository rules.
I will preserve the long Go README and update installation and missing package information.
I will add focused documentation checks, then run Go tests and the project gate.
The merged package files are present. I added checks for the complete marked example, changed-output diagnostics, and the package comment; I am checking the expected failure before updating the page.
The new example checks failed as expected. The README now includes the complete marked program, the Go Reference badge, and a table of exported types and constructors. Focused tests and the full gate are running.
The focused checks pass, including changed-output cases. go doc prints the doc.go package comment. The full gate has passed page checks and Rust clippy; I am also testing a copy of the module outside the repository.
The standalone module copy passed go test ./... in 4.8 seconds. I strengthened the checks for the badge and type table, missing doc.go, and extra output lines. The full gate is now running Rust tests.
- 2026-12-14T22:05:54Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, capi/tests/readme.mjs, docs/c-api.md, docs/worker-notes/demand-dd43e1620ac841b7aa1f49add6da3076.md, go/README.md, go/docs_test.go.
The standalone and focused documentation tests are green. The gate is still building and running the required checks; no further source change is needed so far.
The full gate passed the standard Rust tests and is now testing no_std. The page check accepted the preserved long README and the added install example.
The standard Rust tests are green. The no_std gate checks are still in progress; I am waiting for the required full validation.
The full gate is still running. All completed focused checks passed; I have made no further source edits.
The gate passed no_std, C checks, Go formatters, staticcheck, golangci-lint, and race-enabled Go tests. It is now checking cross-platform builds.
Validation continues through the remaining project gate steps. No focused test or completed gate step has failed.
The gate passed the Go cross builds and reached the standalone module and remaining language checks. The Go package changes need no follow-up fix.
All gate Go checks passed, including the module-only copy. The remaining binding checks are still running.
The gate continues through the remaining language bindings. The Python native binding checks passed; no validation failure has required a source change.
The ctypes suite passed 220 tests with one skip, and the wheel built. I am waiting for the gate to finish the remaining checks.
The gate passed Perl tests and MATLAB style, lint, and metric checks. Validation continues through the remaining wrappers.
The gate reached Octave package validation. The Go changes are complete; I am waiting for the final gate result.
Octave tests are still running, and the gate has not returned. I am preserving the completed changes and waiting for the required final validation.
Octave and Excel checks passed. The gate reached the final XLL build and validation steps.
The XLL cross build passed. Its static analysis and harness are the remaining gate checks; no Go changes are pending.
The full gate stopped at the XLL Wine harness because /run/user/1000 is read-only. All earlier steps passed. I will rerun with a writable temporary XDG_RUNTIME_DIR; no project configuration change is needed.
The gate retry uses a temporary writable runtime directory for Wine. The checked source files are unchanged while the gate reruns.
The gate retry passed the Rust tests again and continues with the writable Wine runtime directory in its environment.
The retry passed all Go checks again and reached the Python binding checks. The source and documentation remain unchanged.
The retry passed Python native tests and continues through ctypes and the remaining bindings. I am waiting for the final gate result.
The retry passed Python checks and reached Perl and MATLAB validation. The remaining blocker to confirm is the Wine harness with its writable runtime directory.
The retry passed Perl and the MATLAB static checks. Octave validation is running before the final Excel and XLL steps.
Octave package validation is still running on the retry. No further documentation or test changes are needed.
The retry remains in Octave package tests, with no returned failure. All task-specific tests and all Go gate checks have passed.
Octave passed with zero differences across 2493 replay rows. The gate is now checking Excel and XLL, including the Wine harness retry.
Excel and the XLL cross build passed again. The gate is finishing XLL analysis and the Wine harness.
The retry still failed at Wine: wineserver uses /run/user/1000 despite XDG_RUNTIME_DIR. All other checks passed again. I am checking the gate command for a supported environment-only workaround.
Final: Go package documents and regression checks are complete. Focused tests, standalone-module tests, go doc, and all Go gate steps passed. Two full gate runs passed every earlier step but could not run the final XLL Wine harness because /run/user/1000 is read-only; XDG_RUNTIME_DIR did not redirect Wine. No gate or unrelated source change was made.
