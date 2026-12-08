# Worker notes: demand-b579d1a8e1d44feaa5dc27d3ae6d0b8f

Task: resolve the merge conflict in README.md from `git merge origin/dev-002`.
Plan: read both sides of each conflict hunk, keep both intents, remove markers, run tools/gate.sh.

- Wrote notes; reading conflict hunks next.
- One hunk (XLL/MATLAB section). Kept HEAD's per-language sections; ported base's package rename to pyrmathode,
  pip install and ctypes wording into the Python section. Perl/XLL/MATLAB already covered by HEAD. Running gate next.
