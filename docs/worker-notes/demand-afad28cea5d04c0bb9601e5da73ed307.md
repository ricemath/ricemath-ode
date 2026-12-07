Review the existing Go cgo implementation and the reported 401-line budget finding.
Reduce the change below the 400-line budget while preserving behavior and test coverage.
Run the focused verification and the declared project gate; record results here.
The enabled C-header coverage test passed; the ignored-only command passed with zero tests because coverage is now enabled. Reused fixtureRows; the full gate and Go race tests are running.
Go race tests passed, including cgo parity and error coverage in under 10 seconds. The fixture-reader reuse removes nine net lines; the gate has passed Rust workspace tests so far.
The gate stopped at staticcheck because its default cache is outside the writable sandbox. Retrying with cache and Wine runtime directories under target, without changing the gate.
Also reused the existing check assertion helper, reducing four more lines without changing assertions. The retry has passed lint and workspace tests and continues through remaining bindings.
The writable-cache retry passed Go lint with zero issues, Go race tests, benchmarks and cross-builds. Remaining binding checks are running.
WebAssembly fixture replay and all 118 Python binding tests passed; the gate has reached Perl checks.
