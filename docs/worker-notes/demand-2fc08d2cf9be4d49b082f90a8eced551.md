I will check the planned API exports and C replay coverage against the repository rules.
I will add root import coverage first, then export the missing public API items.
I will extend C replay tests using existing fixture/data rows and run focused tests and the gate.
Confirmed the extended module APIs lack root exports; added the failing root import test and located generated C replay inputs for both precisions.
