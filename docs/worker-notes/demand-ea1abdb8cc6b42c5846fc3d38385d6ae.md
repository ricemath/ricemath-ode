I will inspect the Ada event and fixed-step port and the repository rules.
I will reduce the reported 784-line change to the 400-line budget by sharing existing helpers.
I will preserve the public API and fixture coverage, and run the focused tests and project gate.
Baseline AUnit passed all eight groups. I am sharing solver input checks and merging fixture replay paths to reduce duplicated logic.
Shared validation compiled except for a redundant context clause, now removed. Extra fixtures now feed the existing result checker instead of duplicating O/X/error checks.
The common replay now covers standard, directional, Richardson, and tableau rows. I retained row counts, callback counters, error names, and oracle bounds.
The shared replay needs its existing option and initial-state setup for the additional schemas; these mappings are now preserved. I am checking the build before more reductions.
Found a replay regression: the Richardson overflow sentinel was also applied to ordinary zero-step rows. Restricted it to Richardson rows; rerunning the suite with a timeout.
Option checks now reuse Control.Validate_Options, and Event uses the solver work validator with extra output space. The new generic formal declarations also reuse boxed math functions.
AUnit passed after the shared-validator changes. The full gate is running; the final replay simplification uses an in-memory normalized row and shorter decoded solver inputs.
The full gate reached Ada but rejected container aggregate syntax in the normalized test row. Replaced it with the existing vector Append API; no fixture or production arithmetic changed.
Final focused build and all eight AUnit groups pass; gnatformat --check passes. The full gate is running again with a caller-owned XDG runtime directory. The cumulative Ada change still exceeds 400 lines.
- 2026-12-15T05:48:50Z launcher: no commit for 60 s; 638 s elapsed. Files changed so far: ada/src/ricemath_ode-control.ads, ada/src/ricemath_ode-event.adb, ada/src/ricemath_ode-event.ads, ada/src/ricemath_ode-fixed.adb, ada/src/ricemath_ode-fixed.ads, ada/src/ricemath_ode-solve.adb, ada/src/ricemath_ode-solve.ads, ada/tests/src/fixture_checks.adb, docs/worker-notes/demand-ea1abdb8cc6b42c5846fc3d38385d6ae.md.
The cumulative Ada diff is 716 net lines, down from 784, so the 400-line post-check remains unresolved. I preserved all current APIs and both-precision fixture/property coverage rather than removing required behavior.
The full gate passed the Ada build, formatting, proof checks, and AUnit stage; gnatcheck is unavailable and was skipped by the declared gate. Later language checks are still running.
No source changes since the passing Ada checks. Waiting for the repository gate to finish its later package checks.
Validation remains in progress through the final integration checks. The size finding requires a continuation: reduce the remaining cumulative Ada diff from 716 to at most 400 lines while preserving APIs and replay coverage.
Final source review: no fixture edits, no public API removal, and no production arithmetic changes. AUnit and formatting pass; the 400-line size requirement is not complete.
Stopped with a partial size fix: 716 cumulative net Ada lines remain against the 400-line cap. All eight AUnit groups and formatting passed. The full gate failed only at the final Wine harness because /run/user/1000 is read-only; it did not print GATE GREEN. gnatcheck was unavailable.
