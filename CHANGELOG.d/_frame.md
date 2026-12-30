# Release notes

This file lists what is new in each release of `ricemath-ode`, newest first.

## Unreleased

- A review with `SKYBUILD_REVIEW_BASE` runs only the gate steps of the languages that changed (`tools/gate_scope.py`); the whole gate runs when a shorter step fails, and the merge gate runs every step as before.
<!-- parts -->
- The GitHub gate check runs with corrected tool versions in the shared image.
- New first-steps notebook `notebooks/first_steps.ipynb` for `pyrmathode` 0.1.2: a stiff initial-value problem, tolerance control and linear algebra, with stored outputs that the gate checks (`tools/gen_notebook.py`, `tools/check_notebook.py`).

- With `simd`, the batch functions no longer use the AVX2 and NEON arithmetic kernels: they were 5 to 15 times slower than the scalar loop. Both batch functions use the scalar kernel, with the same bits. The public functions and the feature stay. See `docs/benchmarks.md`.

- New pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation. The Languages line of every page links to them, and the gate has a step for each language.

- The C shared library now carries its own name (`libricemath_ode_capi.so` on Linux, `@rpath/libricemath_ode_capi.dylib` on macOS), not a folder of the build machine, so a program that links with it starts on another computer. The C archive check runs the library from a folder with no build folder.

- Every wheel job of `wheels.yml` stages LICENSE-MIT, LICENSE-APACHE and NOTICE into
  `python/licenses/` before `maturin build` (`tools/python/stage_licences.sh`), and checks its
  wheels for the licence files before the upload (`tools/python/check_wheel_licences.py`). The
  gate runs both on its wheel. A node test in `gate-prerequisites.mjs` refuses a workflow without them.

- NOTICE now holds the licence texts of the crates that the compiled packages contain
  (`tools/third_party_notices.py`, checked by the gate). libm is listed as MIT only. The
  Python wheel carries NOTICE with its licence files.

- The gate and the platform run (`release-ci.yml`) test the unpacked crate package, as a user gets it; tests of the repository (ada_coverage, benchmarks_doc, project_progress, readme_for_users, validation_report_coverage, sverif, bibliography) are left out of the package and still run in the gate.

- The gate now puts `$HOME/.local/opt/gnatcheck/gate-bin` first on PATH when it exists, so the Ada `gnatcheck` step runs. A non-zero exit is red and prints `gnatcheck.out`. `ada/gnatcheck.rules` has the four valid rules. `Lu_Rcond1` is split into helpers (same calculations) to meet complexity 20.

- Ada: the gate now builds and runs the AUnit tests (it finds `aunit.gpr` in `/usr/share/gpr`) and fails, not skips, when gprbuild or AUnit is missing; the 10 tests pass and no Ada library function changed.
- CI: the GitHub gate runs for pushes to `main`, `dev-*` and `release/**` and for tags and pull requests, not for each `task/...` branch push; a newer run cancels an older one except on tags and release branches.
- Java: `Ode.dae`, `daeFd`, `daeBand`, `daeDifferential`, `daeConsistentStart`, `daeConsistentStartFd` and the work length methods, in both precisions; Perl: the same functions as `dae`, `dae_fd` and so on with `_f32` twins.
- COBOL and Excel XLL: the `rm_ode_dae*` functions are named as not offered, with the reason (they need a function pointer).
- Fortran: `ode_dae`, `ode_dae_fd`, `ode_dae_band`, `ode_dae_differential`, `ode_dae_consistent_start` and `ode_dae_consistent_start_fd`, in double.
- R: `ode_dae`, `ode_dae_fd`, `ode_dae_band`, `ode_dae_differential`, `ode_dae_consistent_start`, `ode_dae_consistent_start_fd` and the work length functions, with `single = TRUE` for float.
- MATLAB and Octave: `ricemath.ode.dae`, `dae_fd`, `dae_band`, `dae_differential`, `dae_consistent_start` and `dae_consistent_start_fd`, in double and single.
- C#: `Ode.Dae`, `DaeFd`, `DaeBand`, `DaeObserve`, `DaeDifferential`, `DaeConsistentStart`, `DaeConsistentStartFd` and the work length methods, in both precisions.
- C library: new exports `rm_ode_dae*` (and `_f32`) for implicit equations F(t, y, y') = 0 of index 1.
- Go, Ada, JavaScript and Excel: the DAE functions of `ricemath_ode::dae` (Go: all, JavaScript and WebAssembly: all but `dae_observe`, Ada and Excel: the work length functions; the pages name the others with the reason).

- Rust: new module `ricemath_ode::dae` for implicit equations `F(t, y, y') = 0` of index 1 with algebraic constraints: `dae`, `dae_fd`, `dae_band`, `dae_observe`, `dae_differential`, `dae_consistent_start`, `dae_consistent_start_fd` and five work length functions. No present function changed.

- Ada: `Bdf_Fixed` in `Ricemath_Ode.Bdf`, with tests of the order and of invalid input.

- Ada: `Dop853_Step`, `Dop853_Dense_Prepare` and `Dop853_Dense_Eval` in `Ricemath_Ode.Dop853`, tested against `tests/data/dop853.tsv`; `radau5_mass` and `radau5_mass_fd` stay open until the Ada stiff solvers exist

- Fortran and Ada: Fortran has `fd_jacobian`, `hermite`, `rosenbrock23_step`, `rosenbrock23_fd`, `solve_event` and `solve_fixed_richardson`; Ada has `band_lu_factor`, `band_lu_solve` and `band_lu_det`. Each has replay tests of the reference data. Ada still lacks `bdf_fixed`, `dop853_step`, `dop853_dense_prepare`, `dop853_dense_eval`, `radau5_mass` and `radau5_mass_fd`.

- Fortran, MATLAB and Excel XLL: the Radau IIA and BDF functions are now in Fortran (`radau5`, `radau5_fd`, `radau5_mass`, `radau5_mass_fd`, `radau5_interp`, `bdf`, `bdf_fd`, `bdf_band`, `bdf_fixed`, `bdf_interp`, `dop853_solve_dense`, `dop853_solve_event`) and in MATLAB (the same, except `dop853_solve_*`). The Excel XLL has `ODE.BDF_INTERP`, `ODE.RADAU5_INTERP` and `ODE.DOP853_DENSE_EVAL`. Each folder has replay tests and a test that reads the C header and names a missing function.

- Tests: `cargo test --workspace` passes with only Rust installed. A test that starts `python3` prints `SKIP` and returns when it is missing; `tools/gate.sh` sets `RICEMATH_REPO_TESTS=1`, so a missing program fails there.

- JavaScript, R, Perl and Java: the Radau IIA and BDF functions are now in the language (`bdf_fixed` in JavaScript; `radau5`, `radau5_fd`, `radau5_mass`, `radau5_mass_fd`, `radau5_interp`, `bdf`, `bdf_fd`, `bdf_band`, `bdf_interp` in R and Perl; the same and `bdf_fixed` in Java), with replay tests of `tests/data/radau5.tsv` and `tests/data/bdf_reference.tab` and a test of each language that reads the C header.
- Python: `wheels.yml` builds a source package that needs no built C library, and wheels for free-threaded Python 3.14t (the artifacts are named `extra-...`; they are not on PyPI).
- C library and C#: the Radau IIA and BDF stiff solvers are now exported in `double` and `float` (`rm_ode_radau5*` and `rm_ode_bdf*`). The Java, Python, Perl, MATLAB and Octave, R and Fortran pages name them as not offered there yet.

- Fortran and COBOL: Fortran has `ode_dop853_solve`, `ode_dop853_step`, `ode_dop853_error_norm`, `ode_dop853_dense_prepare` and `ode_dop853_dense_eval`; COBOL tests cover the seven DOP853 calls against `tests/data/dop853.tsv`.

- Fortran and COBOL: Fortran has `ode_matrix_norm1`, `ode_lu_rcond1`, `ode_lu_solve_transpose`, `ode_band_lu_factor`, `ode_band_lu_solve` and `ode_band_lu_det`, tested against `tests/data/`. `tools/gate.sh` now builds and runs all tests of `cobol/` through `tools/cobol_check.sh`, and fails when `cobc` is missing.

- Ada: `Lu_Solve_Transpose`, `Lu_Rcond1` and `Fd_Jacobian`, tested against the reference files. The `dop853_*` functions and the `band_lu_*` functions are not in Ada yet.
- C: the release has archives for Windows on ARM64 (`aarch64-pc-windows-msvc`) and for x86-64-v3 and x86-64-v4 on Linux and Windows. The normal archives are unchanged.

- Rust: new module `ricemath_ode::bdf` with backward differentiation formulas of variable order 1 to 5 for stiff problems: `bdf`, `bdf_fd`, `bdf_band`, `bdf_observe`, `bdf_interp`, `bdf_fixed`, `bdf_work_len`, `bdf_fd_work_len`, `bdf_band_work_len`. No present function changed.

- Rust: new module `ricemath_ode::radau5` with Radau IIA of order 5 for stiff problems and `M y' = f` (index 1): `radau5`, `radau5_fd`, `radau5_mass`, `radau5_mass_fd`, `radau5_observe`, `radau5_interp`, `radau5_tableau`, `radau5_work_len`, `radau5_fd_work_len`. Existing functions are unchanged.
- Go: the Radau IIA functions (`Radau5`, `Radau5Fd`, `Radau5Mass`, `Radau5MassFd`, `Radau5Observe`, `Radau5Interp`, `Radau5Tableau`, `Radau5WorkLen`, `Radau5FdWorkLen`) and the BDF functions (`Bdf`, `BdfFd`, `BdfBand`, `BdfObserve`, `BdfInterp`, `BdfFixed`, `BdfWorkLen`, `BdfFdWorkLen`, `BdfBandWorkLen`) in pure Go. WebAssembly and JavaScript: the solvers, interpolators and work lengths (not the observer, fixed-order and tableau forms). Excel: the work lengths and `RADAU5_INTERP`, `BDF_INTERP` (the solvers need callbacks). Ada: the work lengths and the interpolation functions (`Radau5_Interp`, `Bdf_Interp`).

- JavaScript and WebAssembly: the eight DOP853 functions (`dop853Solve`, `dop853SolveDense`, `dop853SolveEvent`, `dop853Step`, `dop853ErrorNorm`, `dop853DensePrepare`, `dop853DenseEval`, `dop853WorkLen`). Excel: `DOP853_WORK_LEN`, `DOP853_ERROR_NORM` and `DOP853_DENSE_EVAL`.

- R, Perl, MATLAB and Octave, Java and C#: the DOP853 functions (`dop853_solve`, `dop853_solve_dense`, `dop853_solve_event`, `dop853_step`, `dop853_error_norm`, `dop853_dense_prepare`, `dop853_dense_eval`, and `dop853_work_len` where the language has it), with the same results as Rust.
- Go: the eight DOP853 functions (`Dop853Solve`, `Dop853SolveDense`, `Dop853SolveEvent`, `Dop853Step`, `Dop853ErrorNorm`, `Dop853DensePrepare`, `Dop853DenseEval`, `Dop853WorkLen`) in pure Go, with the same results as Rust.

- Rust: new module `ricemath_ode::dop853` with the method DOP853 (order 8, combined error estimate of order 5 and 3, dense output of order 7): `dop853_step`, `dop853_error_norm`, `dop853_dense_prepare`, `dop853_dense_eval`, `dop853_solve`, `dop853_solve_dense`, `dop853_solve_event`, `dop853_work_len`. Existing functions are unchanged.

- C library: new functions `rm_ode_dop853_work_len`, `rm_ode_dop853_step`, `rm_ode_dop853_error_norm`, `rm_ode_dop853_dense_prepare`, `rm_ode_dop853_dense_eval`, `rm_ode_dop853_solve`, `rm_ode_dop853_solve_dense` and `rm_ode_dop853_solve_event`, each with an `_f32` form except the work length.

- Rust: optional `simd` selects AVX2 batch arithmetic at run time. ARM64 uses NEON with or without std. Other targets use scalar calls without std. A thread-local test hook forces scalar dispatch.
- Rust: `error_norm_batch` and `hermite_batch` preserve scalar bits for each lane. `BatchError` reports outer length errors before writes. `batch_kernel` returns `scalar` by default.

Changes after the last release. You can use them today when you build from a checkout of the repository.

- C library `capi/`: static, shared and no_std static library with a header file `capi/include/ricemath_ode.h`. It gives every solver in `f64` and `f32` with C callbacks, and it gives error details. It is in no package registry. See `docs/c-api.md`.
- Bindings for Go, Perl, MATLAB and Octave, and Excel are in the repository. They are in no package registry. Build them from a checkout. See `docs/go.md`, `docs/perl.md`, `docs/matlab.md` and `docs/excel.md`.

## 0.1.2 for Rust and Python (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-24
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## 0.1.1 for Python and JavaScript (2026-12-11)

First release of these two packages.

- Python: package `pyrmathode` on PyPI. It calls the C library with `ctypes`. It gives the same results as the Rust crate, bit for bit, and it is safe to use from several threads. See `docs/python.md`.
- JavaScript and TypeScript: package `@ricemath/ode` on npm. It is a WebAssembly module with a JavaScript wrapper for `f64` and `f32`. See `docs/wasm.md`.

## 0.1.1 for Rust (2026-12-08)

- The version number of the crate is now 0.1.1, the same number as the Python and JavaScript packages.

## 0.1.0 for Rust (2026-12-08)

First release of the crate `ricemath-ode` on crates.io.

- Solvers for `f32` and `f64` that use no extra memory by themselves. You give the work space. The crate works with `no_std`, uses `libm` as its only dependency, and has no unsafe code.
- Shared items: `Float`, `Error`, `Options`, `Stats`, `Accepted`, `Event`, `Tableau`, `VERSION`, `work_len` and `rosenbrock23_work_len`.
- Adaptive solvers: the method tables `BS23`, `DOPRI5`, `RKF45` and `CASH_KARP`; the functions `step`, `solve`, `solve_with`, `error_norm` and `initial_step`.
- Fixed-step solvers: the classical method `RK4` and the function `solve_fixed`.
- Output between steps and events: `hermite`, `solve_dense` and `solve_event`.
- Stiff problems: `rosenbrock23_step` and `rosenbrock23`, with a Jacobian that you give.
- Linear equations: `lu_factor` and `lu_solve` with row swaps.
- Every solver, method table and linear algebra function is available from the crate root.
- A [validation report](docs/validation-report.json) lists 44 measured groups of functions, methods and types.
- The README has a table of all items and an example of dense output.
