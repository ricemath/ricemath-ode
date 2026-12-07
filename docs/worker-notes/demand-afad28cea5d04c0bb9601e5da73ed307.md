Implement the missing Go cgo wrappers using the existing C ABI and Go API conventions.
First verify repository rules and reproduce the missing-wrapper verification failure.
Add parity and invalid-input coverage for both precisions, then run focused tests and the configured gate.
Keep fixture data, the task plan, and shared solver implementation unchanged.
Reproduced the missing API check; enabled it before implementing wrappers. Reusing the existing C dispatch and callback panic protection.
