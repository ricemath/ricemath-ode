Implement Python linalg and Rosenbrock bindings using the existing ctypes factory.
Check C export coverage and add missing exports through the generator if required.
Add focused tests before implementation; verify callback errors and Rust bit parity.
Run configured Python lint, focused tests, and the project gate; keep changes within the authorized paths.
Baseline tests fail as expected: public binding functions are absent. CodeGraph index has no symbols; reading checkout files directly.
