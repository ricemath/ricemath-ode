# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors); route X values of `lu_solve` and `error_norm` |
| scipy (`scipy.integrate.solve_ivp`) | 1.18.1 | BSD-3-Clause | documentation | route X values (RK23, RK45, Radau); called only, source not read |
| Bogacki and Shampine (1989); Dormand and Prince (1980); Fehlberg (1969); Cash and Karp (1990); Shampine and Reichelt (1997); Hairer, Norsett and Wanner, Solving Ordinary Differential Equations I | as published | papers and book (cite, no text copied) | text | the methods; not read for the seed (`read: none`), not on the machine of the seed session |
| Kutta (1901); Golub and Van Loan, Matrix Computations; Hager (1984); published cubic Hermite interpolation | as published | papers and book (cite, no text copied) | text | cited by spec files for the classical methods, Gaussian elimination, the reciprocal condition estimate and Hermite interpolation; `read: none`, no locator is given |

The Rust code is written new from the mathematics: the Butcher tableaux (exact rational coefficients,
each checked against every order condition in exact arithmetic by the generator), the step size rule and
start step rule of embedded Runge-Kutta codes, cubic Hermite interpolation, Gaussian elimination with
partial pivoting and the Rosenbrock 2(3) formulas (its local error order 3 is checked by the generator).

The oracle Python environment (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1) is the owner-approved oracle
environment of 2026-11-30. Its packages were called for values only; their source was not read to write
the Rust code.

The Hairer codes (`dopri5`, `dop853`, `radau5`; licence check open), SUNDIALS and `scipy.integrate`: no
code of them was read or copied for this repository. DOP853 is not in release 0.1: its coefficients are
not in a source that the seed session could read (`PLAN.md`, adjustment 2).

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of the Hairer codes or of SUNDIALS while writing this repository. Nothing was
downloaded.

## Citations of the methods

Each citation of the specs in `spec/` has a `read` value. The value `none` means that nobody read the source text.
The locator is `missing` for every paper and book, because no locator was read.

| Source | Used for | Read |
|---|---|---|
| Bogacki and Shampine, *A 3(2) pair of Runge-Kutta formulas* (1989) | `BS23` | none |
| Dormand and Prince, *A family of embedded Runge-Kutta formulae* (1980) | `DOPRI5` | none |
| Fehlberg, *Low-order classical Runge-Kutta formulas with stepsize control and their application to some heat transfer problems* (1969) | `RKF45` | none |
| Cash and Karp, *A variable order Runge-Kutta method for initial value problems with rapidly varying right-hand sides* (1990) | `CASH_KARP` | none |
| Kutta, *Beitrag zur naeherungsweisen Integration totaler Differentialgleichungen* (1901) | classical `RK4` | none |
| Shampine and Reichelt, *The MATLAB ODE Suite* (1997) | Rosenbrock 2(3) | none |
| Hairer, Norsett and Wanner, *Solving Ordinary Differential Equations I: Nonstiff Problems* | explicit steps, step control and Hermite interpolation | none |
| Golub and Van Loan, *Matrix Computations* | Gaussian elimination with partial pivoting | none |
| scipy and numpy (spec citations) | reference values; the locator records only the reference-value calls | none |

`NOTICE` records mpmath, numpy and scipy as oracle and reference tools. Nobody read or copied upstream solver code.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
