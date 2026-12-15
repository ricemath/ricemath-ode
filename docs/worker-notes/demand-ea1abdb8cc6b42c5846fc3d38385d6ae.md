Implement the Ada event and fixed-step packages from the repository definitions.
Read the plan, provenance, existing Ada interfaces and Rust and Go tests.
Write failing Ada tests first, preserve arithmetic and error ordering, then run the gate.
Read the later directional-event, Richardson and fixed-tableau APIs and included them in the port.
The first focused build failed because both Ada packages were absent, as expected.
Implemented both generic packages with formula, units and error comments, and no new library dependency.
Added every main and supplemental fixture row in Float and Long_Float, including error kind and input names.
Added RK4 convergence, equal-time counters, zero-step precedence, starting-zero, decay-root and workspace checks.
Resolved compiler diagnostics for signature, casing, array qualification, callback naming and required local procedure declarations.
An expanded build once continued to an older executable after failure; changed the command to stop on build failure.
GNAT crashed on nested iterated aggregates; restored explicit matrices and retained the private common-metadata constructor.
The freshly built AUnit suite passed all eight groups in 4.479 seconds. No Ada source changed after this pass.
The full gate rerun passed Rust, no_std, C, Go, Ada, WebAssembly, Python, Perl, MATLAB and Excel checks, plus XLL build and lint.
The Ada gate passed build, formatting, SPARK and AUnit; gnatcheck was unavailable and explicitly skipped.
The final Wine harness cannot create its server directory under read-only /run/user/1000. Runtime overrides were ignored; private namespaces are denied.
Stopped with all requested Ada code and tests written and passing. The full gate remains blocked only by the final XLL Wine harness environment; no protected runtime or project gate configuration changed.
