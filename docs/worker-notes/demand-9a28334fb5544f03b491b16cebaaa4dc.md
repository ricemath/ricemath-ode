I will inspect the repository rules and the existing mutation coverage before changing tests.
I will preserve production code and use exact mathematics or existing fixtures for assertions.
I will verify the listed mutations individually if cargo-mutants is unavailable, then run the project gate.
The existing five regression tests pass in 0.05 s; cargo-mutants 27.1.0 is available and is checking 195 mutations against the current source.
Added step-order equality and neighboring-order boundary checks, including u32::MAX, and exact dense evaluation/rejection counts; all six focused tests pass in 0.03 s.
The gate has passed fixture/spec/rustdoc/format checks and reached clippy; the mutation baseline passed, with no missed or timeout result reported yet. Production files remain unchanged.
