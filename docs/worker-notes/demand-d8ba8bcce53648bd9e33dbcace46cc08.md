Plan: add C exports for dae* in capi (f64/f32), then languages in order; commit per language. Starting with capi after reading how bdf is exported.
capi exports + capi/tests/dae.rs done and passing; next python ctypes, then others
python: bdf not offered in python (PYTHON_GAP) so dae joins the gap; checking other inventory tests tied to header
capi null matrix + python gap done; running python tests; then docs/functions.md + CHANGELOG, other langs likely incomplete
docs note + CHANGELOG done; other language folders (csharp java perl matlab r fortran cobol excel) NOT done: out of time
