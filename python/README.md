# pyrmathode

Python bindings of the `ricemath-ode` Rust crate: explicit Runge-Kutta, Rosenbrock and fixed-step ODE
solvers in `f64` and `f32`, bit-identical on every platform. The wheel holds the C library of the crate and
calls it through the standard-library `ctypes`; it has no runtime dependency.

```sh
pip install pyrmathode
```

```python
import pyrmathode

print(pyrmathode.OdeError)
```

See `docs/python.md` of the repository for the API.
