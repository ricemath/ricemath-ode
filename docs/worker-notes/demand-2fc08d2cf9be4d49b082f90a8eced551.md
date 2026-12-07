I will check the planned API exports and C replay coverage against the repository rules.
I will add root import coverage first, then export the missing public API items.
I will extend C replay tests using existing fixture/data rows and run focused tests and the gate.
Confirmed the extended module APIs lack root exports; added the failing root import test and located generated C replay inputs for both precisions.
The root import test failed on all missing exports, then passed after adding them; extending the existing macro replay harness to compare C results, details, buffers, and statistics against the core.
Added generated matrix-row replay for band LU, determinant, transpose solve, norm and condition APIs; focused C replay compilation is running while solver coverage is added.
Matrix replay passes in both precisions; integral, directional-event and Richardson replay is now written and compiling, with existing generated invalid-input rows included.
All extended bindings compile; matrix, integral, Richardson and FD solver replay pass. Investigating event/Jacobian/helper replay mismatches and running the declared gate.
Corrected replay adapters for generated error rows and matrix fixture dimensions; all requested functions now have replay paths, including metadata and work lengths. Formatting is applied and focused replay/clippy checks are running.
Found the directional-event adapter needs the documented extra n work slots; corrected it. Added explicit C invalid-method checks for the generated custom-tableau error row and safety comments required by clippy.
Focused C replay now passes all 20 tests in both precisions (5.61 s total); the root import regression passed. The full declared gate is running after formatting corrections.
Workspace clippy passes with warnings denied and no lint exceptions. Gate has passed prerequisite, fixture/spec, formatting and lint checks; waiting for the remaining integration and cross-platform checks.
The gate is building and running workspace tests; no further code changes are needed after focused replay and clippy passed.
Gate exposed the existing README-only root index check. Within authorized paths, added a crate-rustdoc index for the new exports and made the documentation test check both indexes and parse multiline exports; confirmed the stronger test failed before documentation was added.
The expanded documentation index test and root imports pass; restarted the full gate with the new rustdoc index and stronger multiline-export coverage.
Gate passed lint checks again and is rebuilding workspace tests after the documentation change; focused root/documentation/C replay tests remain green.
The full workspace tests and all 43 core doctests passed, including all 20 C replay tests; the gate is checking no_std and the remaining bindings/targets.
Gate passed no_std host tests, rustdoc with denied warnings, the microcontroller build and C smoke checks; language binding and cross-platform checks are continuing.
Gate stopped at Go staticcheck because its default cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME under ignored target/ so its tools can write caches.
The unchanged gate is rerunning with a writable local cache; all source and test changes are complete and focused validation is green.
The cache-adjusted gate has passed Rust/C/no_std validation and reached Go lint again; waiting for the remaining checks without changing the gate.
The writable-cache workaround succeeded: Go lint reports zero issues. The gate is running Go race tests and benchmarks before the other binding checks.
Go race tests and benchmarks passed. Gate is running the cross-platform Go builds before WebAssembly and the remaining language bindings.
Go cross-builds and WebAssembly replay passed (2493 matching-bit fixture rows); Python binding tests are now running in the gate.
All 118 Python binding tests passed; Perl lint/tests and the MATLAB/Excel wrapper checks are the remaining gate stages.
Perl passed all 384 checks. MATLAB generation and lint checks passed; runtime tests are running before the Excel checks.
MATLAB runtime checks continue; Octave emitted package/help-cache warnings but the gate remains running. No source edits since the documentation fix.
MATLAB replay passed all 2493 rows with zero differences, and all 20 Excel tests passed. Gate is running the Windows XLL checks.
The gate passed all checks through XLL build/lint, then Wine could not create its runtime directory on read-only /run/user/1000. Rerunning unchanged gate with writable XDG_RUNTIME_DIR as well as XDG_CACHE_HOME, both under ignored target/.
Final full gate run is using writable local cache/runtime directories; no gate changes or source changes were needed for either environment restriction.
Final gate rerun has passed Rust/C/no_std and Go lint again; waiting for the binding tests and Wine with the writable runtime directory.
Final gate rerun passed Go race/cross-build and WebAssembly checks again; Python binding tests are running with no new failure.
Final rerun passed Python and Perl tests again and reached MATLAB. Source changes remain complete; only final gate completion is pending.
MATLAB runtime replay is still running after successful generation/lint checks; final gate run has reported no new failure.
MATLAB replay passed again with zero differences; Excel tests and the final XLL stage are running.
Final validation: all source/test work is complete. Root imports, documentation, 20 C replay tests, workspace/no_std/doctests and all gate stages through XLL build/lint passed. The final XLL UDF harness cannot run here: Wine insists on /run/user/1000/wine despite XDG_RUNTIME_DIR and that filesystem is read-only. Gate exits 1 there, so GATE GREEN was not reached; the gate was not weakened.
