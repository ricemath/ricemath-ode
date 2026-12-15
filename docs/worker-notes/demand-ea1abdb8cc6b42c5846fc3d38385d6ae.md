Review the current Ada event and fixed port against the project plan.
Reduce the existing implementation and tests to the requested 400-line change budget.
Preserve fixture replay and public function coverage, then run the declared gate.
Started reduction by using a container aggregate for fixture normalization and shorter local names for calls.
The fixture aggregate is unsupported by this container; reused its existing Split helper instead. Focused build is running; reducing duplicate schema handling next.
All fixture and property tests compile after reusing Split; the full gate reached the Ada format check while edits were active. Continuing with shared generic context and coefficient declarations.
