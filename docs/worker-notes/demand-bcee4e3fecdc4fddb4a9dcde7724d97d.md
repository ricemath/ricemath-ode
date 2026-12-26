Plan: change on: line in .github/workflows/ci.yml to branch-filtered push + concurrency block (point 1).
Find tests/tools that read old on: line (point 2), add CHANGELOG line (point 3).
Run only focused checks, not whole gate (time limit).
- fixed on: assert in gate-prerequisites.mjs:325 to new text; rerunning node test
- committing; focused test passes 111/111
