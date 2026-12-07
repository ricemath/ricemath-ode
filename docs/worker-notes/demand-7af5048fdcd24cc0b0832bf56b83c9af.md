# demand-7af5048f notes (ODE-REFACTORY-5 round 2)
- 8 of 12 sites fixed in round 1 (e1e05b4d). Left: 4 gocritic dupImport in go/cgo/odecgo.go and callbacks.go.
- Owner chose option 1: add go/cgo/unsafe.go (no import "C") with unsafe helpers; odecgo.go/callbacks.go stop importing unsafe.
- Plan: move all unsafe.* uses into helpers, keep C ABI unchanged, run go tests + C tests + gate.
- typed C pointers in //export signatures (internal preamble glue only; ricemath_ode.h unchanged) since cgo rejects alias ptr; go tests pass. Next: gate.
- 2026-12-07T16:14:54Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-7af5048fdcd24cc0b0832bf56b83c9af.md, go/cgo/callbacks.go, go/cgo/odecgo.go, go/cgo/unsafe.go.
- 2026-12-07T16:15:55Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-7af5048fdcd24cc0b0832bf56b83c9af.md, go/cgo/callbacks.go, go/cgo/odecgo.go, go/cgo/unsafe.go.
- 2026-12-07T16:17:55Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/worker-notes/demand-7af5048fdcd24cc0b0832bf56b83c9af.md, go/cgo/callbacks.go, go/cgo/odecgo.go, go/cgo/unsafe.go.
- 2026-12-07T16:18:56Z launcher: no commit for 60 s; 421 s elapsed. Files changed so far: docs/worker-notes/demand-7af5048fdcd24cc0b0832bf56b83c9af.md, go/cgo/callbacks.go, go/cgo/odecgo.go, go/cgo/unsafe.go.
- 2026-12-07T16:19:56Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: docs/worker-notes/demand-7af5048fdcd24cc0b0832bf56b83c9af.md, go/cgo/callbacks.go, go/cgo/odecgo.go, go/cgo/unsafe.go.
