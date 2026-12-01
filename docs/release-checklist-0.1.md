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
  Fixtures are generated, about 0.7 MiB here; verify their actual size before publication.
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
```
