# demand-73f99b394b49445aab47b88aadadff26 (fix round 2)
- The sverif.rs:1082 unused-qualification error is already fixed at head (plain `solve_fixed`).
- The factory gate now reports "gate timed out" after the perl syntax step.
- Plan: find the gate step after perl syntax checks, run it, find what is slow or hangs, fix it in code/tests.
- 00:16:44 sverif.rs:1082 already fixed; running full gate with timestamps to find the slow step (factory said timed out in Perl prove step).
