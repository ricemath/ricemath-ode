# demand-77f4ba54 notes
Plan: make wasm/js an installable npm package @ricemath/ode: package.json fields, load() without argument
loading ode.wasm next to ode.js, wasm/build-npm.sh, README, .github/workflows/npm.yml (OIDC trusted publish,
pinned actions), test wasm/tests/package.mjs. Why: owner order 2026-12-07. Nothing is published.
- a python heredoc edit was denied; used Edit/Write tools instead.
- all files written; next: run node --test wasm/tests/package.mjs, tsc lint, README example.
