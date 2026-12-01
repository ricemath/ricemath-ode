# Owner release checklist: 0.1.0

This dry run publishes nothing. `publish = false` remains set. The owner performs the first publish.

## Review before publishing

- [ ] Confirm the manifest, lockfile, `CITATION.cff` and exported `VERSION` agree on 0.1.0.
- [ ] Review the README item table against `spec/*.yaml` and `docs/validation-report.json`.
- [ ] Run `nice -n 10 tools/gate.sh`; require exit 0 and the final line `GATE GREEN`.
  This includes default and no-default-feature tests, rustdoc, oracle replay, fixture integrity,
  spec checks and lint standard v1. `tests/validation_report.rs::validation_report` compares all
  44 report groups without setting `ODE_WRITE_REPORT`.
- [ ] Run `nice -n 10 cargo package --offline --locked --allow-dirty --list` to inspect contents.
  `--allow-dirty` is for this working-tree dry run; use a clean tree for the owner release.
- [ ] Review licences (`MIT OR Apache-2.0`), `NOTICE`, `PROVENANCE.md` and citation metadata.
  No upstream implementation is ported. No new source text was read for this release row.
- [ ] Review every included file below, including internal project documents and worker notes.
  Fixtures are generated, 487,617 bytes (0.47 MiB) here; verify their actual size before publication.
- [ ] Build with the declared MSRV 1.85 before claiming it is tested. The current gate only checks
  compatibility through clippy; it does not prove a 1.85 toolchain build.
- [ ] Decide whether to add CI before publishing. No CI workflow or speed benchmark is supplied.
- [ ] Review release limitations: dense output is cubic Hermite (order 3); events detect sign changes
  across accepted steps; the stiff solver requires a caller-supplied Jacobian. Route X is coarse for
  adaptive solves and absent for single-step and fixed-step sums. See `PLAN.md` for all limitations.
- [ ] Confirm later work remains outside 0.1: DOP853, Dormand-Prince continuous extension, Verner,
  Radau IIA, BDF/NDF, DAE, finite-difference Jacobians, sparse and banded linear solves.
- [ ] Only the owner enables publication by removing `publish = false`, verifies the final archive,
  and performs the first registry publish. Recheck packaging and the gate after any owner changes.
  This checklist does not authorize automation to publish, push, create a release or change guards.

## Package file list

Captured with `cargo package --offline --locked --allow-dirty --list` for this checkout. Cargo lists
`Cargo.toml.orig` as generated packaging metadata. No archive is uploaded by this command.

```text
.cargo/config.toml
.cargo_vcs_info.json
.gitignore
AGENTS.md
CHANGELOG.md
CITATION.cff
CLAUDE.md
Cargo.lock
Cargo.toml
Cargo.toml.orig
LICENSE-APACHE
LICENSE-MIT
NOTICE
PLAN.md
PROVENANCE.md
README.md
deny.toml
docs/release-checklist-0.1.md
docs/validation-report.json
docs/worker-notes/demand-dc02a061d4be44799671fdeb6b4536a1.md
rust-toolchain.toml
spec/cash_karp.yaml
spec/control.yaml
spec/dense.yaml
spec/dopri5.yaml
spec/event.yaml
spec/fixed.yaml
spec/hermite.yaml
spec/linalg.yaml
spec/rkf45.yaml
spec/rosenbrock23.yaml
spec/solve.yaml
spec/step.yaml
spec/tableau.yaml
src/cash_karp.rs
src/control.rs
src/dense.rs
src/dopri5.rs
src/error.rs
src/event.rs
src/fixed.rs
src/float.rs
src/hermite.rs
src/lib.rs
src/linalg.rs
src/options.rs
src/outcome.rs
src/rkf45.rs
src/rosenbrock23.rs
src/solve.rs
src/step.rs
src/tableau.rs
tests/cash_karp.rs
tests/common/mod.rs
tests/common/problems.rs
tests/control.rs
tests/dense.rs
tests/dopri5.rs
tests/event.rs
tests/fixed.rs
tests/fixtures/MANIFEST
tests/fixtures/cases.tsv
tests/fixtures/cases_f32.tsv
tests/hermite.rs
tests/linalg.rs
tests/replay_guard.rs
tests/rkf45.rs
tests/rosenbrock23.rs
tests/solve.rs
tests/step.rs
tests/validation_report.rs
tools/check_fixtures.py
tools/check_specs.py
tools/gate.sh
tools/lint/baseline.txt
tools/lint/check_lints.py
tools/lint/clang-tidy.yaml
tools/lint/clippy.toml
tools/lint/ruff-baseline.toml
tools/lint/ruff.toml
tools/lint/tsconfig.lint.json
tools/oracle/README.md
tools/oracle/formulas.py
tools/oracle/gen_fixtures.py
tools/oracle/mirror.py
```
