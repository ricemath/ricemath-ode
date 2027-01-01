Task: account for the 25 remaining Excel XLL C API functions.
Read the plan and XLL contract before selecting implementations or technical exclusions.
Add coverage evidence in the language tests and regenerate only affected generated files.
Run focused gate checks; the factory runs the full gate after this session.
Confirmed 18 callback exclusions and seven worksheet-compatible APIs; existing harness excuses for those seven will be removed so missing exports fail.
Added failing harness checks for all seven exports, generated tableau/length replay and invalid inputs. mw-test cannot select the C test (passes unsupported --collect-only to cargo); using the declared XLL gate commands directly.
Red test confirmed: harness reported seven missing exports and failed. Implemented seven UDFs, documented eighteen callback exclusions, updated registrations/docs, and regenerated the XLL gap list.
Language coverage and page checks pass. Cross-compiling the updated XLL/harness with the full strict warning flags; checking all page/source generators and preparing fixture replay.
Strict GCC cross-build passed. Generator checks for C, number forms, keep, MATLAB, Kotlin, PHP and Swift passed; notebook check needs the native C shared library, now building. Running Wine replay and clang-tidy/cppcheck.
Wine replay matches all four generated rows and registers 35 UDFs; two assertion failures remain in new edge-case checks. Checking core option/method semantics before correcting test expectations.
Corrected test assumptions using core semantics: all eleven explicit method IDs are valid, and tolerances need a positive sum. Split replay and registration checks to meet cognitive-complexity limits, updated the guide, and reran strict builds/lints.
All documentation, generator, language self-test/export and gap-delta checks pass; exactly the requested 25 lines disappeared. Added the missing folder README pointing to the checked guide and listing the seven APIs. Final Wine and lint results pending.
Wine harness passed: 35 registrations, zero failures; 2493 fixture rows considered, 349 replayed with zero differences. Generated replay covered all four new data rows; cppcheck passed. Clang-tidy is finishing.
Complete: seven worksheet UDFs, eighteen documented callback exclusions, folder README, checked guide and replay/edge tests. Strict GCC, clang-tidy, cppcheck, Wine replay, language checks, page checks and all requested generator checks pass. Full tools/gate.sh intentionally not run under the session rule; factory verification remains.
