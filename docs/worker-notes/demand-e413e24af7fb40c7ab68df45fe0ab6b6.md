Task: repair the reported XLL harness include-cleaner failure.
Plan: inspect project rules and harness, then add the direct standard header.
Validate with the focused XLL check and declared full project gate.
Keep source changes within the XLL task scope; do not change fixtures or git metadata.
Inspection: harness already includes stddef.h after Windows headers; reproduce include-cleaner before choosing the minimal fix.
Reproduced include-cleaner failures for size_t in both XLL C files; testing stddef.h before Windows headers.
Header reordering did not fix the warning. Preprocessing shows MinGW declares size_t in corecrt.h; added that direct include to both C files.
Full gate has passed prerequisites, release metadata, fixture/spec checks and initial lint; Rust tests are running.
Focused XLL clang-tidy now passes for both C files with the unchanged warning-as-error configuration. Awaiting full gate.
- 2026-12-05T00:04:15Z launcher: no commit for 60 s; 214 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-e413e24af7fb40c7ab68df45fe0ab6b6.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, python/tests/test_threads.py, wasm/js/ode.js.
Focused include-cleaner regression is resolved; workspace tests passed and full gate continues through no_std and binding checks.
Gate stopped at staticcheck because its default cache is read-only; rerunning with writable checkout-local tool caches.
Gate rerun uses checkout-local Go and XDG caches; no repository configuration changed.
- 2026-12-05T00:06:47Z launcher: no commit for 60 s; 366 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-e413e24af7fb40c7ab68df45fe0ab6b6.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, python/tests/test_threads.py, wasm/js/ode.js.
Writable-cache rerun passed Go static analysis; continuing race tests, cross builds and binding validation.
Go race tests and cross builds passed; full gate continues through WebAssembly and other language bindings.
- 2026-12-05T00:09:19Z launcher: no commit for 60 s; 517 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-e413e24af7fb40c7ab68df45fe0ab6b6.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, python/tests/test_threads.py, wasm/js/ode.js.
- 2026-12-05T00:10:19Z launcher: no commit for 60 s; 578 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-e413e24af7fb40c7ab68df45fe0ab6b6.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, python/tests/test_threads.py, wasm/js/ode.js.
- 2026-12-05T00:11:20Z launcher: no commit for 60 s; 639 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-e413e24af7fb40c7ab68df45fe0ab6b6.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, python/tests/test_threads.py, wasm/js/ode.js.
- 2026-12-05T00:12:20Z launcher: no commit for 60 s; 699 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-e413e24af7fb40c7ab68df45fe0ab6b6.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, python/tests/test_threads.py, wasm/js/ode.js.
- 2026-12-05T00:13:21Z launcher: no commit for 60 s; 760 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-e413e24af7fb40c7ab68df45fe0ab6b6.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, python/tests/test_threads.py, wasm/js/ode.js.
WebAssembly fixture replay, Python 118 tests, Perl 384 checks and MATLAB style/lint passed; awaiting remaining gate steps.
Gate reached XLL: cross build and lint passed; Wine cannot write its default runtime directory. Retrying with checkout-local XDG_RUNTIME_DIR.
Final gate rerun retains the same source fix and uses writable cache/runtime directories; waiting for XLL Wine execution.
- 2026-12-05T00:16:23Z launcher: no commit for 60 s; 942 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-e413e24af7fb40c7ab68df45fe0ab6b6.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, python/tests/test_threads.py, wasm/js/ode.js.
Gate rerun again passed Rust, C, Go and WebAssembly checks; binding and Wine checks continue with writable runtime.
Python and Perl rerun passed; MATLAB execution is completing before Excel and XLL validation.
Gate again passed XLL cross build and lint, but Wine still selects read-only /run/user despite XDG_RUNTIME_DIR. Checking Wine launcher environment before final validation.
Final: added direct corecrt.h includes in excel-xll/src/xll.c and excel-xll/tests/harness.c; original focused lint failed and now passes.
Validation: full gate passes through XLL cross compilation, clang-tidy and cppcheck, plus Rust/std/no_std, C, Go, WebAssembly, Python, Perl, MATLAB and Excel checks.
Validation limit: Wine harness cannot start because wineserver chooses read-only /run/user/1001; writable XDG_RUNTIME_DIR did not change that. No GATE GREEN claimed; factory must rerun runtime validation.
Stopped with source fix complete; fixtures, gate configuration and git metadata unchanged by this worker.
