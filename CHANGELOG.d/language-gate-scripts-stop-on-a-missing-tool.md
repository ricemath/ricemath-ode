# Language gate scripts stop on a missing tool

- The Kotlin, PHP, Swift and Visual Basic gate scripts now exit with status 1 and print `MISSING TOOL: <tool>` when their tool is not installed. They no longer print SKIPPED and exit 0.
- New gate step `tools/gate.d/64-language-gate-tools.sh` checks this for all four scripts.
