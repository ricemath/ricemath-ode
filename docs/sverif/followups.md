# Open verification work after the independent recheck

Current grade: B. Rechecked 2027-01-01 against requested base
`9de70028e1e59588dac78c3d38c0c85722521426` in the merged checkout.
F4 is the sole open graded finding (B). These are requirements remaining from the
original criteria, not implementation changes authorized by this audit.

| Statement | Remaining work and current evidence |
|---|---|
| D5.11 | open: expose and type the remaining C numerical functions in Python, f64 and f32, or obtain an explicit criterion disposition for C-only items. `python/tests/test_inventory.py` pins the actual name/stub gaps; its passing helper comparisons do not close them. |
| D5.12 | open: cover every original fixture and extension file across bindings, or document an approved exemption per file. `tests/sverif.rs::d5_12_every_data_and_fixture_file_has_a_c_replay` pins four absent C paths. `wasm/examples/fixture_results.rs` loads nine extension pairs; Python and wasm replay those native calls. Complete coverage is still absent. |
| D5.13 | open: add the common five-fresh-inputs-per-function-and-type comparison across Rust, C, wasm, Python and pure Go, including the one-ulp Go bound. `tests/sverif.rs::d5_13_fresh_points_have_five_rows_per_function` verifies only the Rust oracle inventory. |
| D5.14 | open: add one common D3 input table across bindings and compare every variant and detail field. `capi/tests/replay.rs`, `python/tests/test_replay.py` and `wasm/tests/replay.mjs` cover selected cases; this is not an exhaustive common matrix. |
| D6.10 | open: provenance limit, grade B. `tests/sverif.rs::d6_5_spec_citations_are_in_provenance` checks declarations; `d7_3_no_writer_of_fixtures_calls_the_crate` checks writer separation. Neither proves historical absence of copied text. A comparison needing denied source text cannot be performed under AGENTS.md. Retain the limit and grade; do not request prohibited sources. |
| D7.1 | open: make complete scratch regeneration reproducible and account for every generator output. `python3 -I tools/sverif/fresh_points.py --regen-audit target/sverif-recheck-regen` exits 1 importing gen_radau5 from isolated gen_bdf.py. The historical hash table is not proof of current reproducibility. Current scratch-only rerun results are in report.md. |
| D7.4 | open: reconcile the remaining 351 non-power-of-two numerical k factors with D12 through an authorized fixture-generator repair or an explicit approved criterion disposition. `tests/sverif.rs::d7_4_d7_5_fixture_k_inventory` verifies the four-file inventory and spec bound policies; documenting a policy alone does not close the power-of-two requirement. |
| D7.8 | open: demonstrate an error test for each argument of every function. `tests/sverif.rs::d7_8_route_p_inventory` plus the seven validation-before-callback regressions close the zero-check gap only. A positive InvalidInput count is insufficient to prove exhaustive argument coverage. |
| D7.11 | open: current full-gate validation is reserved for the factory by the session instruction. Run `tools/gate.sh` there, require exit 0 and final line GATE GREEN. Earlier successful gate evidence remains historical; the current recheck claims focused results only. |

The full gate is a validation pending item, not a new implementation finding.
No follow-up requests a production repair as part of this independent audit.
