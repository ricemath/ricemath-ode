# Language coverage

Each language folder of this library should offer the same functions as the C header. A function that a language does not have is on one of two lists. The files in `tools/language_gaps/` list the functions that are not written yet, one sorted function name per line in each language file. A language with no gap has no file. The table below holds the functions that a language cannot have, or has under another name, each with its reason. The check `tools/check_language_functions.py` compares the header with each language folder and fails when a function is on neither list.

| language | function | reason |
| --- | --- | --- |
| excel | bdf_band | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | bdf_fd | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | bdf_fixed | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | bdf_observe | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | dae_band | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | dae_consistent_start | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | dae_consistent_start_fd | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | dae_differential | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | dae_fd | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | dae_observe | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | default_options | Returns an options record whose default max_step is infinity; Excel numeric cells cannot represent infinity. |
| excel | dop853_dense_prepare | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | dop853_solve | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | dop853_solve_dense | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | dop853_solve_event | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | dop853_step | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | fd_jacobian | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | initial_step | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | method_stages | The Office.js WebAssembly ABI exposes work lengths but no method-to-stage query; the browser cannot call the native C ABI. |
| excel | radau5 | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | radau5_fd | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | radau5_mass | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | radau5_mass_fd | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | radau5_observe | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | radau5_tableau | The Office.js WebAssembly ABI exposes Radau interpolation but no tableau retrieval; the browser cannot call the native C ABI. |
| excel | rosenbrock23 | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | rosenbrock23_fd | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | rosenbrock23_step | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | solve_dense | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | solve_event | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | solve_event_dir | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | solve_fixed | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | solve_fixed_richardson | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | solve_integral | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | solve_with | Requires a callback; a worksheet cell cannot supply a JavaScript function for the right-hand side, residual, Jacobian, event or observer. |
| excel | validate_options | The Office.js WebAssembly ABI checks options inside callback-based solver calls and has no standalone options-validation call; the browser cannot call the native C ABI. |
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

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the
base does not have the file, `git rm` it), then run the same command. Never join
both sides: this brings back lines of finished functions.
