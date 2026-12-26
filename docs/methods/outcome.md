# Methods: `outcome`

Generated sections are written by hand from the code of `src/outcome.rs`; the form is in `docs/bibliography/README.md`.

## Event::new

**What it calculates.** An `Event<T>` result from its parts.

**Definition.** `Event::new(found, t, stats) = { found, t, stats }`.

**Steps in the code.** A `const` struct build; it checks nothing.

**Range and errors.** No error. The solvers set `t` to the event time when `found`, else to `t1`.
