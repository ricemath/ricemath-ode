# Methods: `hermite`

Generated sections are written by hand from the code of `src/hermite.rs`; the form is in `docs/bibliography/README.md`.

## hermite

**What it calculates.** The cubic Hermite value of the state inside one accepted step.

**Equation** (`a = y0`, `b = y1`, `fa = f0`, `fb = f1`, `h = t1 - t0`, `theta = (t - t0) / h`).
```text
inner = (1 - 2 theta)(b - a) + (theta - 1) h fa + theta h fb
y(t)  = (1 - theta) a + theta b + theta (theta - 1) inner
```

**Steps in the code.** `h` and `theta` are formed once; then for each component the two lines above, from `out` and the four slices in step (the shortest length wins). `h = 0` or a value outside the step is not checked; `theta` outside [0, 1] extrapolates the cubic.

**Derivation.** Let `p(theta)` be the cubic with `p(0) = a`, `p(1) = b`, `p'(0) = h fa`, `p'(1) = h fb`, where `'` is the derivative by `theta` (so `dy/dt = p'/h` and `dy/dtheta = h f`). Four conditions fix a cubic: the difference of two such cubics is a cubic with a double zero at 0 and at 1, so it is `c theta^2 (theta - 1)^2`, of degree 4, thus 0. The formula is a cubic in `theta`: `inner` has degree 1 and is multiplied by a quadratic. At `theta = 0` it gives `a`; at `theta = 1` it gives `b`. Its derivative is `-a + b + (2 theta - 1) inner + theta (theta - 1) inner'`. At 0 this is `(b - a) - inner(0) = (b - a) - ((b - a) - h fa) = h fa`. At 1 it is `(b - a) + inner(1) = (b - a) + (-(b - a) + h fb) = h fb`. So the formula is the cubic that meets the four conditions.

**Range and errors.** No error value; the caller gives finite values and `t0 != t1`.
