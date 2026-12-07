# Expansion after release 0.1

This is a scope proposal, not a change to PLAN.md or an implementation commitment.
The shortlist uses PLAN.md, PROVENANCE.md, all 22 spec headers/signatures, the root
exports in src/lib.rs and docs/sverif/dod.md, especially D1.20–24 and D5–D7.
Drafts are deliberately outside spec/: they are not implemented public APIs.

SKIPPED: pinned upstream documentation, neighbouring module docstrings and fresh
licence downloads. The session prohibits network access; no download was attempted.
Only repository evidence was used. Upstream names below are leads from these inputs,
not a verified inventory of scipy 1.18.1. No upstream implementation was read.

## Coverage and source terms

PLAN.md's Later list is older than spec/. Finite differences already exist as
`fd_jacobian` and `rosenbrock23_fd`; band storage already has `band_len`,
`band_lu_factor` and `band_lu_solve`. Their original exclusions (caller-supplied
Jacobian and no band solve) no longer hold. Directional events, solution integrals,
Richardson extrapolation and six further fixed tableaus also have implemented specs.
They are baseline coverage, not expansion candidates. Root re-exports alone omit
some of these public module items; a later API audit must include module paths.

Source keys used in every table row:

- **L**: local mathematics/API in the named spec or PLAN.md; new code would retain
  MIT OR Apache-2.0. No external text, algorithm code or data is copied.
- **H**: Hairer, Norsett and Wanner, *Solving Ordinary Differential Equations I*,
  as published, listed in PROVENANCE.md; locator missing, read none. Paper/book
  copyright is not a code licence. Read and cite an approved coefficient source
  before implementation; Hairer code licence remains open and no code reuse is approved.
- **DP**: Dormand and Prince (1980), as published, PROVENANCE.md; locator missing,
  read none. Coefficient/extension source and its terms need verification, not inference
  from the paper title; no permission to copy text or code is claimed.
- **X**: scipy 1.18.1 `scipy.integrate.solve_ivp`, BSD-3-Clause as recorded in
  PROVENANCE.md, documentation/oracle values only. No source-code port. Related
  names outside this approved entry need a provenance addition before reading.
- **O**: mpmath 1.4.1, BSD-3-Clause, documentation/oracle only, 70 digits.
  Float mirrors may use numpy 2.5.5, BSD-3-Clause, as recorded in PROVENANCE.md.

There is no imported dataset. Future generated fixtures must record generator,
versions, precision, source terms and bounds; any external coefficient dataset or
benchmark data needs its own terms and owner check. SUNDIALS' catalogue BSD-3 claim
is an unchecked lead here: no pinned version/licence or approved provenance row.
Never substitute an unapproved upstream code source to remove a research blocker.

## Candidates

Signatures are sketches: `T: Float`, `Tab = &Tableau<S>`, `Opt = &Options<T>`,
`W = &mut [T]`, `R = Result<Stats, Error<T>>`; `F`, `J`, `G` denote callbacks.
Except where named otherwise, ownership is this crate, catalogue NUM-4.
Every row assumes f32/f64, no_std, caller work, libm only and no new dependency.

Sizes count **medium rows**, including specs, independent oracle generation and
fixtures: one ordinary function costs 1–2 core rows. Larger totals must be split
into functions/subsystems of at most 40 minutes writing per task plus test work.
**B** is the additional done-bar surface budget per candidate: C 1–2, wasm 1–2,
Go pure 1–2, Go cgo 1, ctypes 1–2 medium rows (total 5–9); pyo3 1–2 more *if*
the owner adds it, plus a separate foundation task because it is absent from D5.
These are estimates, not measured timings. Constants need method-code dispatch and
workspace checks across the same surfaces. Other present bindings require an owner
scope check; these estimates do not silently promise a full release across them.

| Id / kind | Name and Rust signature sketch | Why users want it; reason source | Source and licence | Oracle routes | Size | Needs / exclusion still holds |
|---|---|---|---|---|---|---|
| C1 Convenience | `solve_scalar(Tab, F: FnMut(T,T)->T, t0:T, t1:T, y:&mut T, Opt, W) -> R` | Scalar initial data need no slice callback adapter; frequent scalar use represented by decay/logistic in PLAN.md. | L: spec/solve.yaml; O; X BSD-3 | O exact scalar solutions; X RK23/RK45; P slice equivalence/errors | 1–2 core + B | No research or new checker; choose public module and scalar callback binding ABI. |
| C2 Convenience | `hermite_derivative(step:&Accepted<T>, t:T, out:W) -> Result<(),Error<T>>` | Read a trajectory's slope without another RHS call; cubic interpolation topic in spec/hermite.yaml. | L: derivative of the local Hermite polynomial; O | O differentiated Newton polynomial; X independent float64 polynomial; P endpoints/cubics | 1–2 core + B | No new tools; define checked shape policy and units (state/time). |
| C3 Convenience | `solve_batch(Tab, F: FnMut(usize,T,&[T],W), t0:T, t1:T, n:usize, y:W, stats:&mut[Stats], Opt, W) -> Result<(),Error<T>>` | Parameter sweeps supply many initial states; frequent use derived from repeated solves in spec/solve.yaml. | L: serial composition of solve; O; X BSD-3 | O closed-form ensembles; X independent solve_ivp per member; P order/failure prefix | 2 core + B | Serial only; reuse one workspace; freeze layout and first-error behavior; no threads/SIMD dependency. |
| C4 Convenience | `solve_events(Tab, F, G: FnMut(T,&[T],W), t0:T, t1:T, y:W, directions:&[i8], event:&mut usize, Opt, W) -> Result<Event<T>,Error<T>>` | Several guards can stop one trajectory; first-crossing topic in spec/event.yaml and event_dir.yaml. | L: shared Hermite bisection; O; X BSD-3 | O analytic crossings; X solve_ivp events after documentation check; P tie/no-root/backward | 3–4 core + B | Define simultaneous-root tie and direction convention; zero crossings within a step remain limited by endpoint detection. |
| S1 Sibling | `pub const DOP853: Tableau<12>` | High accuracy can reduce non-stiff work; PLAN.md Later / adjustment 2. | H coefficients unread; X BSD-3, DOP853 name from PLAN.md | O rational order conditions/steps; X DOP853 after pinned docs check; P local/global order | 2–3 core + B | Exclusion still holds: approved coefficients missing; verify whether current error estimator/controller can express this method before promising a constant alone. |
| S2 Sibling | `solve_dop853_dense(F,t0:T,y:W,t_out:&[T],y_out:W,Opt,W) -> R` | High-order samples should match a high-order solve; PLAN.md Later names DOP853 dense output. | H unread extension terms; X BSD-3 | O analytic trajectories/interpolant; X DOP853 samples after check; P endpoints/order | 3–4 core + B | Exclusion still holds: coefficients/source absent; depends on S1 and extra dense stages/work helper. |
| S3 Sibling | `solve_dopri5_dense(F,t0:T,y:W,t_out:&[T],y_out:W,Opt,W) -> R` | Improve samples beyond cubic Hermite; PLAN.md adjustment 3 explicitly defers the continuous extension. | DP/H extension source unverified; X BSD-3 | O exact solutions and independently derived extension; X RK45 samples; P endpoints/dense order | 2–3 core + B | Exclusion still holds: extension coefficients unread; choose separate API to preserve D6 behavior. |
| S4 Sibling | `pub const VERNER: Tableau<S>` (S undecided) | Another high-order non-stiff accuracy/cost choice; PLAN.md adjustment 5 / Later. | L: scope lead only; mathematical paper/version/licence not selected | O exact order conditions; X independent high-accuracy solve; P convergence | 3–5 core + B | Exclusion still holds: pair, coefficients and source not chosen; research/provenance row first. |
| S5 Sibling | `radau5(F,J,t0:T,t1:T,y:W,Opt,W,pivots:&mut[usize]) -> R` | Stiff trajectories need stronger accuracy/stability; PLAN.md adjustment 5. | L: Radau IIA topic; X BSD-3 Radau; approved mathematical source still needed | O exact stiff solutions; X Radau; P order/Newton failures | 6–10 core + B | Exclusion still holds: Newton/block solves/control too large; separate nonlinear, linear, controller and driver rows; no complex dependency assumed. |
| S6 Sibling | `bdf(F,J,t0:T,t1:T,y:W,Opt,W,pivots:&mut[usize]) -> R` | Long stiff runs may reuse history economically; PLAN.md Later BDF/NDF. | L topic; X BSD-3 BDF; SUNDIALS unchecked, not approved | O stiff exact solutions; X BDF; P startup/order/restarts | 8–12 core + B | Exclusion still holds: multistep history/order control absent; choose BDF versus NDF and caller-owned history API first. |
| S7 Sibling | `solve_dae1(residual:F,jac:J,t0:T,t1:T,y:W,ydot:W,Opt,W) -> R` | Algebraic constraints cannot be expressed by the explicit-IVP API; PLAN.md Later index-1 DAE. | L topic only; SUNDIALS version/terms unchecked; no approved DAE reference yet | O manufactured index-1 solutions; X independent residual solver pending approval; P constraints/consistency | 10–16 core + B | Exclusion still holds: consistent initialization, residual norm and solver absent; research and owner design before function rows. |
| S8 Sibling | `sparse_solve(n:usize,row_ptr:&[usize],cols:&[usize],values:&[T],b:W,W) -> Result<(),Error<T>>` | Large Jacobians need less than dense storage; PLAN.md Later sparse-or-banded topic, sparse part remains. | L topic only; external sparse source/licence unselected | O small dense equivalents; X numpy dense solve; P residual/permutations | 6–10 core + B | Sparse exclusion still holds, banded exclusion does not; proposed owner ricemath linear-algebra crate (catalogue id unavailable), not NUM-4; owner assignment and no cross-crate dependency approval yet. |
| A1 Adjacent | `solve_sensitivity(Tab,F,dfdy:J,dfdp:J,t0:T,t1:T,y:W,sensitivity:W,Opt,W) -> R` | Parameter fitting needs derivatives of trajectories; variational-equation topic derived from y'=f in PLAN.md. | L: chain rule, no external text read; O; X BSD-3 | O analytic parameter derivatives; X independent perturbed trajectories; P zero coupling/initial sensitivity | 3–4 core + B | NUM-4 proposed owner; decide parameter layout and sensitivity tolerances; confirm variational formula/spec before implementation. |
| A2 Adjacent | `solve_bvp(F,boundary:G,mesh:&[T],y:W,Opt,W) -> R` | Two-endpoint conditions require a different problem contract; solve_bvp lead in dod.md D1.22. | L: repository lead; scipy solve_bvp version/terms not verified or approved for reading | O manufactured boundary problems; X solve_bvp only after provenance approval; P residual/boundaries | 8–12 core + B | Proposed owner ricemath boundary-value crate (catalogue id unavailable), not NUM-4; choose collocation/shooting and mesh storage; research first. |

## Draft contracts and validation

The best use/size candidates are C1–C3. Their draft specs follow the existing
name/module/status/row/items/signatures/summary/fixture/formula/range_note/
citations/validation/types shape. Signatures there are complete proposals, not
claims that the functions exist. Test paths and fixture names there are future
contracts; this documentation row adds no test or data file.

A later authorized oracle row must generate O and X independently of the crate,
measure mirror errors, freeze D12 bounds in both type fixtures and update the
manifest before a function row begins. A function row cannot edit tools or fixtures.
For C1/C3 use D12 tolerance units; for C2 use eps times a cancellation-aware
absolute polynomial scale. P checks supplement, and never replace, O/X checks.
Independent formulations may share input data but must not call the function under test.
No new lint checker or dependency is needed for the three drafts.

Future tests must include backward/zero spans, invalid inputs, non-finite callback
results, insufficient/extra storage and f32 rounding limits. Keep each new test
under one minute and run all tests importing changed code. Apply D5 binding error,
callback, thread-safety and replay checks; Go pure has its own rounding contract.
No plan or Petri change is authorized here. New owner decisions belong in later
work packets; this proposal does not amend the packet or PLAN.md.

## Ranked list and decisions before work starts

1. **C1 solve_scalar** — [draft](proposed/solve_scalar.yaml); decide module placement and approve the oracle/binding rows.
2. **C2 hermite_derivative** — [draft](proposed/hermite_derivative.yaml); approve checked slices, degenerate-step error and cancellation-scale bounds.
3. **C3 solve_batch** — [draft](proposed/solve_batch.yaml); approve serial member-major layout, first-error prefix and language callback adapters.
4. **C4 solve_events** — decide ties, workspace helper, event count and integration-direction semantics.
5. **S3 solve_dopri5_dense** — read an approved continuous-extension source and freeze coefficients/order.
6. **S1 DOP853** — resolve coefficient rights and compatibility with the existing error-estimator representation.
7. **A1 solve_sensitivity** — decide parameter layout, initial sensitivities and error scaling.
8. **S2 solve_dop853_dense** — finish S1 and approve dense stages/storage.
9. **S5 radau5** — approve a mathematical source and separate Newton/block-solve/controller tasks.
10. **S4 VERNER** — select the particular pair, stage count, source and expected advantage.
11. **S6 bdf** — select BDF/NDF and approve history, startup and restart contracts.
12. **S8 sparse_solve** — confirm catalogue owner and source/licence before choosing sparse storage or dependency.
13. **S7 solve_dae1** — approve residual/consistency contracts, validation reference and decomposition.
14. **A2 solve_bvp** — confirm catalogue owner and independent source before choosing method/storage.
