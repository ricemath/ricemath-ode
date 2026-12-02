Plan: write tools/gen_capi.py (parses capi/src/lib.rs macros), generate header, write capi/tests/smoke.c, add gate steps.
lib.rs exports are macro-generated, so the generator reads solver_export!/macro templates.
tried gen, header, smoke (84 checks); now ruff+gate
