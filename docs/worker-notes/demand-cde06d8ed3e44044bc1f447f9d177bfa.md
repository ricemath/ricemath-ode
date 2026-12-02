Implement the initial standard-library Go module and typed errors.
Write failing Go tests first, then the shared fixture reader and lint configuration.
Append the five Go gate steps without changing existing steps.
Run focused tests and the full gate; record added Go gate time for the launcher commit.
Tests first failed because no Go module existed. Added module, errors, reader and lint config; focused race tests and lint are running. Appended gate steps and the requested Go quality rule.
