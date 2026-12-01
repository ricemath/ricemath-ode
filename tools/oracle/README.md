# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the owner-approved oracle
environment `ricemath-oracles`; no other virtual environment). The gate does not run them; it checks
their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The tableaux as exact fractions and the check of their order conditions (rooted trees up to order 5); the test problems, their exact solutions and event times; route O (the methods in mpmath at 70 digits) and route S (the stage vector as a fixed point, `mpmath.odefun`, Cramer's rule, the Newton form of the Hermite cubic, `mpmath.findroot` of the events, the inverse matrix for the Rosenbrock step); route X (scipy `solve_ivp`). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the methods of the crate and of the stub module docs. It sets the tolerance factor `k` of each fixture row. It is not code under test. |
| `gen_fixtures.py` | The cases, the input error rows, the scales and the tolerance factors. Writes `cases.tsv`, `cases_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when a tableau fails an order condition, or when the mirror gives no finite value. |

Run from the repository root (about 30 seconds):

```
nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
