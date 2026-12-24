# Worker notes ODE-RADAU-IIA-RS
- Plan: new module src/radau5.rs (Radau IIA 3 stages, order 5). Coefficients derived at run time from the collocation definition (nodes from sqrt(6)), A from Lagrange integrals, no typed fitted constants.
- Linear algebra: real similarity T of B = A^-1 gives one real n*n solve and one 2n*2n real-embedded solve (the complex one), using the present dense LU. Banded: left out (note in expansion doc).
- Error estimate derived: e = g0 (f0 - sum L_i(0) F_i), filtered by (gamma/h M - J)^-1. Newton failure: halve h, bounded by max_steps / StepSizeTooSmall.
- Tests: tests/radau5.rs, generator tools/oracle/gen_radau5.py (mpmath).
- 2026-12-24T13:58:52Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-39962ed32ba941caa1ead87f8bdfe635.md.
- 2026-12-24T14:05:56Z launcher: no commit for 60 s; 605 s elapsed. Files changed so far: docs/worker-notes/demand-39962ed32ba941caa1ead87f8bdfe635.md, spec/radau5.yaml, src/lib.rs, src/radau5.rs, src/radau5_coef.rs, tests/data/radau5.tsv, tests/radau5.rs, tests/sverif.rs, tools/oracle/gen_radau5.py.
- 2026-12-24T14:07:36Z radau5 module, tests (10 pass), spec, docs, oracle done; fixing gate lint steps, then final gate run.
- 2026-12-24T14:08:58Z launcher: no commit for 60 s; 787 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, docs/expansion/radau-iia-rs.md, docs/pages/functions.md, docs/worker-notes/demand-39962ed32ba941caa1ead87f8bdfe635.md, spec/radau5.yaml, src/lib.rs, src/radau5.rs, src/radau5_coef.rs, tests/data/radau5.tsv, tests/radau5.rs, tests/sverif.rs.
