# Worked examples

These examples use small systems that appear in engineering and data work.

## Balance two unknowns

A balance model gives two equations with unknown amounts `x`. The matrix is unitless, and the right-hand side is in kilograms.

```rust
use ricemath_ode::{lu_factor, lu_solve};
let mut a = [0.0_f64, 1.0, 2.0, 3.0];
let mut pivots = [0; 2];
let mut b = [1.0, 5.0];
lu_factor(&mut a, 2, &mut pivots).unwrap();
lu_solve(&a, 2, &pivots, &mut b).unwrap();
println!("x = {:.1} kg, {:.1} kg", b[0], b[1]);
```

```python
import pyrmathode as ode

a = [0.0, 1.0, 2.0, 3.0]
pivots = [0, 0]
b = [1.0, 5.0]
ode.lu_factor(a, 2, pivots)
ode.lu_solve(a, 2, pivots, b)
print(f"x = {b[0]:.1f} kg, {b[1]:.1f} kg")
```

```text
x = 1.0 kg, 1.0 kg
```

The two amounts satisfy both measured balances.

## Solve a tridiagonal load model

A three point load model couples each point to its neighbors. Each matrix entry is unitless, and each load is in newtons.

```rust
use ricemath_ode::{band_len, band_lu_factor, band_lu_solve};
let mut ab = [
    0.0_f64, 0.0, 2.0, 1.0, 0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 2.0, 0.0,
];
let mut pivots = [0; 3];
let mut b = [4.0, 8.0, 8.0];
assert_eq!(ab.len(), band_len(3, 1, 1));
band_lu_factor(&mut ab, 3, 1, 1, &mut pivots).unwrap();
band_lu_solve(&ab, 3, 1, 1, &pivots, &mut b).unwrap();
println!("loads = {:.1}, {:.1}, {:.1} N", b[0], b[1], b[2]);
```

```python
import pyrmathode as ode

ab = [0.0, 0.0, 2.0, 1.0, 0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 2.0, 0.0]
pivots = [0, 0, 0]
b = [4.0, 8.0, 8.0]
assert len(ab) == ode.band_len(3, 1, 1)
ode.band_lu_factor(ab, 3, 1, 1, pivots)
ode.band_lu_solve(ab, 3, 1, 1, pivots, b)
print(f"loads = {b[0]:.1f}, {b[1]:.1f}, {b[2]:.1f} N")
```

```text
loads = 1.0, 2.0, 3.0 N
```

The model assigns the center point twice the load of either end point.

## Check the largest column total

A sensor calibration matrix has unitless coefficients. Its 1-norm is the largest absolute column sum.

```rust
use ricemath_ode::matrix_norm1;
let a = [1.0_f64, -2.0, 3.0, 4.0];
let norm = matrix_norm1(&a, 2).unwrap();
println!("largest column total = {:.1}", norm);
```

```python
import pyrmathode as ode

a = [1.0, -2.0, 3.0, 4.0]
norm = ode.matrix_norm1(a, 2)
print(f"largest column total = {norm:.1f}")
```

```text
largest column total = 6.0
```

This value helps you compare the overall scale of calibration matrices.
