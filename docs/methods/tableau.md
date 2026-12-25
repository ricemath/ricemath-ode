# Methods: `tableau`

Generated sections are written by hand from the code of `src/tableau.rs`; the form is in `docs/bibliography/README.md`.

## Tableau::new

**What it calculates.** A `Tableau<S>` from its name, `a`, `b`, `e`, `c`, `order`, `error_order` and `fsal`.

**Definition.** `Tableau::new(name, a, b, e, c, order, error_order, fsal)` is the value whose fields are these arguments, in this order. Nothing is derived from them.

**Steps in the code.** A `const` struct build. It checks nothing: the order conditions are checked by the fixture generator for the tableaux of the crate, not here.

**Range and errors.** No error. A wrong tableau gives a wrong method.

## Tableau::stages

**What it calculates.** The number of stages.

**Definition.** `stages() = S`, the const generic parameter of the type.

**Steps in the code.** Returns `S`.

**Range and errors.** No error.

## Tableau::step_order

**What it calculates.** The order `q` that the step size rule uses.

**Definition.** `q = min(order, error_order)`. `error_order = 0` (no error estimate) gives `q = 0`.

**Steps in the code.** If `error_order < order` it returns `error_order`, else `order`.

**Range and errors.** No error.
