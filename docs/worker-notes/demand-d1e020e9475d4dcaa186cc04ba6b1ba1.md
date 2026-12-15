Continue the existing Ada linear algebra port and preserve its acceptance criteria.
Read the repository plan and rules, then inspect the retained formatting failure.
Fix only the needed Ada files and run the focused Ada checks.
Run tools/gate.sh and record its final result before handing back the work.
Reproduced gnatformat failure and applied its one-line wrap fix. Relocated pre-existing generated ada/obj artifacts to target/ada-retained-build so the gate can enforce a clean source tree. Next run the unchanged Ada gate checks.
