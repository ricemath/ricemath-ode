Implement the initial standard-library Go module and typed errors.
Write failing Go tests first, then the shared fixture reader and lint configuration.
Append the five Go gate steps without changing existing steps.
Run focused tests and the full gate; record added Go gate time for the launcher commit.
Tests first failed because no Go module existed. Added module, errors, reader and lint config; focused race tests and lint are running. Appended gate steps and the requested Go quality rule.
Focused race tests pass, including both fixture row counts and wrapped error identity. Full gate is running; next resolve any lint findings and measure the added Go steps.
Lint found a direct sentinel comparison in the test and flagged the required caller-selected reader path. Replaced the comparison with errors.Is and documented a local gosec exception. Using a writable temporary lint cache for this sandbox.
Added reader coverage for CRLF, comments between rows, trailing empty fields and no final newline. Adjusted scanner capacity to accommodate a final line without a newline. Existing Rust and C tests pass so far.
