# Language coverage

Each language folder of this library should offer the same functions as the C header. A function that a language does not have is on one of two lists. The files in `tools/language_gaps/` list the functions that are not written yet, one sorted function name per line in each language file. A language with no gap has no file. The table below holds the functions that a language cannot have, or has under another name, each with its reason. The check `tools/check_language_functions.py` compares the header with each language folder and fails when a function is on neither list.

| language | function | reason |
| --- | --- | --- |
| excel-xll | bdf_band | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | bdf_fd | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | bdf_fixed | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | bdf_observe | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dae | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dae_band | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dae_consistent_start | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dae_consistent_start_fd | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dae_differential | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dae_fd | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dae_observe | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | default_options | Returns an options record whose default max_step is infinity; Excel numeric cells cannot represent infinity. |
| excel-xll | dop853_dense_prepare | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dop853_solve | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dop853_solve_dense | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dop853_solve_event | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | dop853_step | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | fd_jacobian | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | initial_step | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | radau5 | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | radau5_fd | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | radau5_mass | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | radau5_mass_fd | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | radau5_observe | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | rosenbrock23 | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | rosenbrock23_fd | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | rosenbrock23_step | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | solve_dense | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | solve_event | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | solve_event_dir | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | solve_fixed | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | solve_fixed_richardson | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | solve_integral | Requires a native callback function pointer; a worksheet cell cannot supply one. |
| excel-xll | solve_with | Requires a native callback function pointer; a worksheet cell cannot supply one. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the
base does not have the file, `git rm` it), then run the same command. Never join
both sides: this brings back lines of finished functions.
