I will inspect the six reported mutations and the repository test conventions.
I will add focused tests for observable differences and document equivalent mutations.
Production code and fixture inputs will remain unchanged.
I will verify the targeted mutations and run the declared project gate.
Located all six sites; cargo-mutants 27.1.0 is available and the first scan is running after creating its output directory. Tableau equality is equivalent; adding tolerance, statistics, and dense-output boundary checks next.
Focused tests passed tolerance, negative-time sampling, and Richardson counts; the extreme-scale prototype took one step because subtraction rounded away the tiny endpoint. Correcting that construction and the replay short-work case before mutation verification.
All five focused tests now pass (0.18 seconds total). The division-underflow case distinguishes finite current-step sampling from NaN in premature previous-step sampling; documenting five killed mutations and one equivalent comparison.
Clippy passes. The original mutation scan confirms both options survivors; restarting against the completed regression tests so the remaining session measures the final code rather than the initial snapshot.
