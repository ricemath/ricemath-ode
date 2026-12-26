Plan: port src/dae.rs to Go first (go/dae.go + test), then Ada, wasm, excel as time allows; commit after each. Docs/CHANGELOG last.
go dae.go + dae_test.go done, tests pass; next: ada
ada done (work lens only; solvers named on page). lib compiles; AUnit absent offline. next: wasm
wasm rust side done (fn 53-63); next JS members, d.ts, tests, docs, changelog
wasm JS done+tested; next: excel, docs/pages/functions.md, go.md, wasm.md, README, CHANGELOG, note in expansion doc
excel done; next docs/pages/functions.md, go.md, wasm.md README, CHANGELOG, expansion note
docs done; running wasm cargo tests; then finish
