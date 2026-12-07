Implement the missing Go cgo wrappers using the existing C ABI and Go API conventions.
First verify repository rules and reproduce the missing-wrapper verification failure.
Add parity and invalid-input coverage for both precisions, then run focused tests and the configured gate.
Keep fixture data, the task plan, and shared solver implementation unchanged.
Reproduced the missing API check; enabled it before implementing wrappers. Reusing the existing C dispatch and callback panic protection.
Added the 15 C dispatch paths and generic/F32 wrappers; parity tests use generated fresh decay inputs and independently call pure Go.
Updated cgo documentation to describe complete C API coverage. Focused Go tests and the unignored Rust coverage test are running.
Focused parity tests pass in 0.014 s and header coverage passes. Added forced matrix pivoting, short finite-difference buffers and callback panic checks while the gate runs.
