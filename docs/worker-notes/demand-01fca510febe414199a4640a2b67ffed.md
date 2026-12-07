I will fix the reported Python typing errors and reduce the existing verification change to the 400-line budget.
I will preserve the planned scope and the numerical checks already added.
I will run the generator, focused Rust verification tests, and the declared project gate.
Reproduced the array typing errors; added explicit NumPy array types and shortened shared Rust buffer names to reduce formatted lines without dropping checks.
Focused verification passed: 26 active tests, 3 documented ignores, 0.06 s. Pyright passes with approved local reference packages; generator produced 72 upstream rows. Full gate started.
