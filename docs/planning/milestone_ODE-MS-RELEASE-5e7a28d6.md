# Milestone ODE-MS-RELEASE-5e7a28d6: Release: the next version

- ODE-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW | Owner fix: crates.io package of ricemath-ode: include list in Cargo.toml, gate step for the package file list and size, release workflow with trusted publishing | ccb1f010aba1ac0d842aab8ff88e1ebd060d62ab
- ODE-PYTHON-PYO3-PYRMATHODE | Python pyrmathode by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - ODE-PYTHON-PYO3-PYRMATHODE-1 | pyrmathode pyo3 (a): Cargo package python/pyo3 and the typed exception classes | 4493d7bd24fa8ca6280badd6f54ae6a8962185fe
    - ODE-PYTHON-WHEEL-PYRMATHODE | Python wheel pyrmathode: the Rust C library inside a platform wheel, import package pyrmathode, gate step, wheel workflow | bddedffc510c0017e857876042e752f46d03f052
  - ODE-PYTHON-PYO3-PYRMATHODE-2 | pyrmathode pyo3 (b): every public ctypes function in the pyo3 module, import switch, parity test and stubs | 4a8e0b3398061469ec0a2a580ccbc8c92d428461
  - ODE-PYTHON-PYO3-PYRMATHODE-3 | pyrmathode pyo3 (c): replay through pyo3, maturin wheel, wheels workflow, gate wheel step and docs | da2b7674ec2fbd6786dad7ee6bd7c420ec216952
- ODE-README-PROGRESS-20261207-1903 | Update factory progress in README | 127a56f08bb0abe1a94ca94534604b4ab43eb9ed
