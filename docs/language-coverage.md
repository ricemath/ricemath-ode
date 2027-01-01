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
| java | bdf_observe | per-step callback with native arrays |
| java | dae_observe | per-step callback with native arrays |
| java | radau5_observe | per-step callback with native arrays |
| java | radau5_tableau | constants of the method |
| matlab | bdf_band_work_len | The MEX gateway allocates the solver work memory internally; MATLAB callers do not supply a work buffer. |
| matlab | bdf_fd_work_len | The MEX gateway allocates the solver work memory internally; MATLAB callers do not supply a work buffer. |
| matlab | bdf_observe | The observer receives the method difference table, which the MATLAB callback guard does not pass to callbacks. |
| matlab | bdf_work_len | The MEX gateway allocates the solver work memory internally; MATLAB callers do not supply a work buffer. |
| matlab | dae_band_work_len | The MEX gateway allocates the solver work memory internally; MATLAB callers do not supply a work buffer. |
| matlab | dae_consistent_start_fd_work_len | The MEX gateway allocates the solver work memory internally; MATLAB callers do not supply a work buffer. |
| matlab | dae_consistent_start_work_len | The MEX gateway allocates the solver work memory internally; MATLAB callers do not supply a work buffer. |
| matlab | dae_fd_work_len | The MEX gateway allocates the solver work memory internally; MATLAB callers do not supply a work buffer. |
| matlab | dae_observe | The observer receives the method difference table, which the MATLAB callback guard does not pass to callbacks. |
| matlab | dae_work_len | The MEX gateway allocates the solver work memory internally; MATLAB callers do not supply a work buffer. |
| matlab | radau5_fd_work_len | The MEX gateway allocates the solver work memory internally; MATLAB callers do not supply a work buffer. |
| matlab | radau5_observe | The observer receives the method stage tables, which the MATLAB callback guard does not pass to callbacks. |
| matlab | radau5_tableau | Returns two fixed tables of constants printed on the method page; the MATLAB gateway exposes the solver rather than these constant tables. |
| matlab | radau5_work_len | The MEX gateway allocates the solver work memory internally; MATLAB callers do not supply a work buffer. |
| perl | bdf_observe | The per-step callback receives the native Nordsieck history array d of order+1 rows, a raw C pointer that the FFI layer cannot bound; the record is read only through the C library. |
| perl | default_options | The options record is a C struct whose max_step default is infinity; the Perl options hash fills the same defaults (rtol 1e-3, atol 1e-6, first_step 0, max_step infinity, max_steps 100000) in options_arg, so no separate call exists. |
| perl | method_stages | The Perl API takes the method by name or number and sizes work arrays with work_len, so the stage count is never read from C. |
| perl | radau5_observe | The per-step callback receives the native stage array z, a raw C pointer that the FFI layer cannot bound; the record is read only through the C library. |
| perl | radau5_tableau | The call fills two caller buffers with constants of the method; the constants are fixed by the C library and Perl reads no tableau of its own. |
| perl | validate_options | Every solver call validates its options in the C library and throws Math::RiceMath::Ode::Error with the detail record, so a separate check call has no Perl caller. |
| r | bdf_observe | per-step observer with native history arrays |
| r | dae_observe | per-step observer with native history arrays, as bdf_observe |
| r | dop853_work_len | the R solvers of DOP853 allocate their own work memory |
| r | radau5_observe | per-step observer with native stage values |
| r | radau5_tableau | constants of the method; read them from the C library |

The Java and R rows preserve the exclusions in their language pages and header
coverage tests. These bindings return completed stiff solves without exposing the
native stage or history arrays to per-step callbacks. Their method coefficients
are accessed through the C library. R owns the DOP853 work allocation. These are
binding interface choices, rather than restrictions of the Java or R language.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the
base does not have the file, `git rm` it), then run the same command. Never join
both sides: this brings back lines of finished functions.
