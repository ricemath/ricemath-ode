Read the plan and repository rules before changing the retained Ada implementation.
Resolve the reported Ada style and aggregate diagnostics within ada/.
Run focused Ada tests, then the declared tools/gate.sh command.
Preserve fixture data, task scope, and the existing acceptance criteria.
Checked the retained review diagnostics: the Ada library now builds cleanly; adding AUnit coverage for the existing reader and bit vectors.
Added AUnit acceptance checks for table counts, Rust exp vectors, malformed rows, special numbers, and replay bounds; compiling them exposes previously unbuilt reader code.
