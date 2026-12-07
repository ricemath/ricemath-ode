# demand-77f4ba54 notes
Plan: make wasm/js an installable npm package @ricemath/ode: package.json fields, load() without argument
loading ode.wasm next to ode.js, wasm/build-npm.sh, README, .github/workflows/npm.yml (OIDC trusted publish,
pinned actions), test wasm/tests/package.mjs. Why: owner order 2026-12-07. Nothing is published.
- a python heredoc edit was denied; used Edit/Write tools instead.
- all files written; next: run node --test wasm/tests/package.mjs, tsc lint, README example.
- first package.mjs run failed: rows passed as argv were too large; now the child reads the tsv path. Passes in about 5 s.
- README example used maxStep 0 (invalid); now DOPRI5 (m=1), maxStep Infinity, maxSteps 100000; it runs (y close to exp(-1)).
- copied files show as ignored in git status. Direct tsc is blocked by permissions; running tools/gate.sh in background.
- 2026-12-07T23:09:43Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-77f4ba544d3b4e6c8895dcf651bf87ef.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/ode.d.ts, wasm/js/ode.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:10:43Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-77f4ba544d3b4e6c8895dcf651bf87ef.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/ode.d.ts, wasm/js/ode.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:11:44Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-77f4ba544d3b4e6c8895dcf651bf87ef.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/ode.d.ts, wasm/js/ode.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:12:44Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-77f4ba544d3b4e6c8895dcf651bf87ef.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/ode.d.ts, wasm/js/ode.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:13:46Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-77f4ba544d3b4e6c8895dcf651bf87ef.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/ode.d.ts, wasm/js/ode.js, wasm/js/package.json, wasm/tests/package.mjs.
- gate stopped: check-types.mjs required private; changed it to require no private key. Rerunning gate.
- 2026-12-07T23:15:16Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-77f4ba544d3b4e6c8895dcf651bf87ef.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/ode.d.ts, wasm/js/ode.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:16:17Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-77f4ba544d3b4e6c8895dcf651bf87ef.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/ode.d.ts, wasm/js/ode.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:17:18Z launcher: no commit for 60 s; 696 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-77f4ba544d3b4e6c8895dcf651bf87ef.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/ode.d.ts, wasm/js/ode.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
