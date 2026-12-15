I will inspect the Ada event and fixed-step port and the repository rules.
I will reduce the reported 784-line change to the 400-line budget by sharing existing helpers.
I will preserve the public API and fixture coverage, and run the focused tests and project gate.
Baseline AUnit passed all eight groups. I am sharing solver input checks and merging fixture replay paths to reduce duplicated logic.
Shared validation compiled except for a redundant context clause, now removed. Extra fixtures now feed the existing result checker instead of duplicating O/X/error checks.
The common replay now covers standard, directional, Richardson, and tableau rows. I retained row counts, callback counters, error names, and oracle bounds.
