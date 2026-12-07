# demand-7af5048f notes (ODE-REFACTORY-5 round 2)
- 8 of 12 sites fixed in round 1 (e1e05b4d). Left: 4 gocritic dupImport in go/cgo/odecgo.go and callbacks.go.
- Owner chose option 1: add go/cgo/unsafe.go (no import "C") with unsafe helpers; odecgo.go/callbacks.go stop importing unsafe.
- Plan: move all unsafe.* uses into helpers, keep C ABI unchanged, run go tests + C tests + gate.
- typed C pointers in //export signatures (internal preamble glue only; ricemath_ode.h unchanged) since cgo rejects alias ptr; go tests pass. Next: gate.
