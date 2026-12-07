# Owner release checklist: 0.1.0

This dry run publishes nothing. `publish = false` remains set. The owner performs the first publish.

## First publish (owner only)

1. Remove `publish = false` from `Cargo.toml` after reviewing the contents and open points below.
2. Run `nice -n 10 tools/gate.sh`; require exit 0 and final line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` on the clean release tree and review the file list.
4. Run `cargo publish --dry-run` and review the result. This release-preparation task does not run it.
5. Run `cargo publish` for the first publish. This is an owner action, not a factory action.
6. Tag the published release `v0.1.0`.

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
  The two generated fixture tables are about 0.2 MB each; `tests/fixtures/` totals
  487,617 bytes (0.47 MiB) here. Verify their actual size before publication.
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

## Open points from PLAN.md

The seed-only implementation check is now supplemented by committed module replay tests and the
validation-report test for both float types. The following seed limitations still apply:

- The float mirror uses host C math; the crate uses `libm`. The fixture factor 4 covers differences.
- Route X for adaptive solves is coarse because scipy uses its own step control. Single-step and
  fixed-step sums have no route X values.
- Route S `mpmath.odefun` runs only for `0 < t1 <= 10` on small problems.
- No comparison with the tables of Hairer, Norsett and Wanner; those sources have not been read.
- MSRV 1.85 is declared and checked through clippy, but a 1.85 toolchain build is not established.
- No CI workflow is provided. Adding one remains an owner step.
- Speed is not measured.

## Owner scope decisions

- DOP853 is deferred until an approved coefficient source is read; the generic driver can accept it.
- Dense output uses cubic Hermite (order 3), including with DOPRI5; the Dormand-Prince continuous
  extension is deferred.
- The stiff method is Rosenbrock 2(3) instead of Radau IIA 5. The caller supplies its Jacobian.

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

Both `tests/fixtures/` and `tools/` are included in this package list. The owner decides whether to
retain them in the published package; any exclusions require a new package-list review.

## crates.io package

Gate step `crates.io package: file list and size` (output line on this tree):

```
crates.io package: 153 files, archive 455737 bytes
```

Extra paths in the `include` key of `Cargo.toml` (tuple `EXTRA` of the gate step) and the test that
reads each:

| Path | Test that reads it |
| --- | --- |
| `PLAN.md`, `docs/excel.md`, `docs/excel-xll.md`, `docs/matlab.md`, `docs/perl.md` | `tests/doc_examples.rs` `readme_and_guide_links_resolve` (README and guide link targets) |
| `docs/c-api.md`, `docs/go.md`, `docs/python.md`, `docs/wasm.md` | `tests/doc_examples.rs` (`include_str!`) |
| `docs/guide/**` | `tests/doc_examples.rs` (guide pages and their links) |
| `docs/mutants/**` | `tests/sverif.rs` `mutant_reports_name_existing_tests`, `read_repo("docs/mutants/5-hand-spot-checks.md")` |
| `docs/sverif/dod.md`, `docs/sverif/report.md` | `tests/sverif.rs` (`include_str!`), `tests/validation_report.rs` |
| `docs/validation-report.json` | `tests/validation_report.rs` |
| `spec/*.yaml` | `tests/sverif.rs` `d6_5_spec_citations_are_in_provenance` |
| `tools/**/*.py` | `tests/sverif.rs` (walk of `tools` for `.py` files), `tests/fn_docs.rs` (`tools/lint/check_fn_docs.py`) |
| `go/cgo/odecgo.go` | `tests/sverif.rs` `d5_9_go_cgo_has_every_c_function` |

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-ode`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-ode-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: make the environment `crates-io` with required
   reviewers.
3. Later versions: push the tag `v<version>`. `.github/workflows/release.yml` runs the gate, checks
   the tag against `Cargo.toml`, and publishes only a version that is not on crates.io.

Proof (run once, not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  `    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.66s`
- `cargo test --offline --no-fail-fast` in a copy of `package/ricemath-ode-0.1.0/` outside the repository, last
  lines: ``error: 1 target failed:`` / `` `--test sverif` ``. Open point for the owner: three tests
  of `tests/sverif.rs` (`d5_12_every_data_and_fixture_file_has_a_c_replay`,
  `d5_5_d5_6_every_c_export_is_named_in_a_c_or_wasm_test`, `d5_9_go_cgo_has_every_c_function`)
  read `capi/include/ricemath_ode.h`, `capi/tests/*` and `wasm/*`. `capi/` and `wasm/` are
  packages of their own (each has a `Cargo.toml`), and `cargo package` never packs files of a nested
  package, so these files cannot be in the package. Every other test passes in the copy.
