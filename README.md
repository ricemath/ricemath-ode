# ricemath-ode

Ordinary differential equation solvers in Rust for `f32` and `f64`: embedded explicit Runge-Kutta pairs
(Bogacki-Shampine 3(2), Dormand-Prince 5(4), Fehlberg 4(5), Cash-Karp 5(4)) with an adaptive step size,
fixed-step RK4, dense output, event location and a Rosenbrock 2(3) method for stiff problems. The caller
gives the right-hand side as a closure and the work memory as slices: no allocation, `no_std`, no unsafe
code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, one step of any tableau, the adaptive driver, the error norm and
start step rule, the cubic Hermite form, the Bogacki-Shampine pair, the oracle fixtures of every planned
item and the gate. The SkyBuild factory writes the other items row by row (`PLAN.md`). Nothing is on
crates.io; the crate has `publish = false`.

Every method is checked against an mpmath oracle at 70 digits: one step and the fixed-step solve in exact
arithmetic (bounds of a few units of rounding), the adaptive solves against the exact solutions of seven
test problems (bounds in units of the tolerance, measured with a float mirror of the method), and scipy
`solve_ivp` values as a coarse check. The step counts must agree with the mirror.

```rust
use ricemath_ode::{BS23, Options, solve, work_len};

let f = |_t: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
let mut y = [1.0];
let mut work = [0.0; work_len(4, 1)];
let stats = solve(&BS23, f, 0.0, 1.0, &mut y, &Options::default(), &mut work).unwrap();
// y[0] is close to exp(-1); stats counts the steps and the calls of f.
```

The crate is unit-neutral: `t` and `y` are in the units of the caller.

## Functions

The release row fills this table (item, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
