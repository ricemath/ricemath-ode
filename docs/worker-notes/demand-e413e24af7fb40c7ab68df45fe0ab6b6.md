Task: repair the reported XLL harness include-cleaner failure.
Plan: inspect project rules and harness, then add the direct standard header.
Validate with the focused XLL check and declared full project gate.
Keep source changes within the XLL task scope; do not change fixtures or git metadata.
Inspection: harness already includes stddef.h after Windows headers; reproduce include-cleaner before choosing the minimal fix.
Reproduced include-cleaner failures for size_t in both XLL C files; testing stddef.h before Windows headers.
Header reordering did not fix the warning. Preprocessing shows MinGW declares size_t in corecrt.h; added that direct include to both C files.
