Continue the retained Perl binding implementation and resolve the 400-line budget finding.
Read repository rules and inspect the current diff before changing behavior.
Trim redundant lines while preserving the binding API and acceptance tests.
Run focused Perl checks and tools/gate.sh, then record the outcome.
Focused baseline: perl/t/02-part2.t passes all 106 assertions with installed Perl modules; reduce redundant setup without dropping coverage.
Shared expected results now cover observer/direction twins without duplicate constants; lazy record setup is inline and all 106 assertions still pass.
Perl lint passes; the full project gate is running after the budget reduction, with no API or numeric result changes.
Full gate passed Rust/C checks but staticcheck could not write its default cache; rerun with XDG_CACHE_HOME under /tmp.
Final focused rerun passes 106 assertions; Perl changes now add 390 net lines against the merged source head, preserving all function coverage.
Gate reached Perl formatting and required a blank line restored by perltidy; normalized all changed Perl files and will rerun the gate.
