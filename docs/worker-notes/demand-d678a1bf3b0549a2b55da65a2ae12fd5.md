Fix the reported Python post-check findings without expanding the existing implementation scope.
Inspect error construction and the affected test; reuse existing error symbols.
Run Python typing, lint and focused tests, then the configured project gate.
Preserve the current branch and leave all git writes to the launcher.
Reproduced pyright failures plus a nullable regex match; switched to the existing error table and narrowed to OdeError. Native field assignment now uses its field name, avoiding the unused dynamic attribute finding.
Focused checks pass: pyright reports zero errors; ruff check and format pass; all 11 Python tests pass in 0.30s. Vulture no longer reports rtol; it reports existing ctypes argtypes/restype assignments. Full gate started.
