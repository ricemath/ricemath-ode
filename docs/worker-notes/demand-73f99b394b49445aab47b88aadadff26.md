# Worker notes: ODE-SVERIF-FIX-R2-3-FRESH-CORE-ORACLES fix
Gate failed on lint `unused_qualifications` at tests/sverif.rs:1082: `ricemath_ode::fixed::solve_fixed` while
`solve_fixed` is already imported from the crate root. Plan: drop the path prefix, run gate.
