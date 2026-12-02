Plan: write tools/gen_capi.py (parses capi/src/lib.rs macros), generate header, write capi/tests/smoke.c, add gate steps.
lib.rs exports are macro-generated, so the generator reads solver_export!/macro templates.
tried gen, header, smoke (84 checks); now ruff+gate
- 2026-12-02T10:51:49Z launcher: no commit for 62 s; 314 s elapsed. Files changed so far: capi/include/ricemath_ode.h, capi/tests/smoke.c, docs/worker-notes/demand-1f9a7f2c1bd240f5b4198a5c0a3bb2b0.md, tools/gate.sh, tools/gen_capi.py.
- 2026-12-02T10:52:51Z launcher: no commit for 60 s; 376 s elapsed. Files changed so far: capi/include/ricemath_ode.h, capi/tests/smoke.c, docs/worker-notes/demand-1f9a7f2c1bd240f5b4198a5c0a3bb2b0.md, tools/gate.sh, tools/gen_capi.py.
- 2026-12-02T10:53:54Z launcher: no commit for 60 s; 439 s elapsed. Files changed so far: capi/include/ricemath_ode.h, capi/tests/smoke.c, docs/worker-notes/demand-1f9a7f2c1bd240f5b4198a5c0a3bb2b0.md, tools/gate.sh, tools/gen_capi.py.
gate green, committing
