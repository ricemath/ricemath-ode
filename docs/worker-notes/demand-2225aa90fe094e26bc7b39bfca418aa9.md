I will migrate the language gap list to one file per language and preserve every existing pair.
I will add temporary-tree regression coverage for strict checks, isolated writes, and independent merges.
I will update the conflict guidance and run focused checks; the factory owns the full gate run.
Added temporary-tree regression tests first; the existing writer fails because it cannot create per-language files. Next I will replace the reader/writer and compare the migrated pairs to the supplied base.
Migrated all 715 language/function pairs into 11 files with exact set equality. Reader/writer and merge regressions pass; I am resolving one strict Python lint before final focused validation.
Focused parity/self-tests, Python lint, parts checks, lint-standard checks, and page checks now pass. The full gate remains reserved for the factory; I am checking the final diff and empty-list behavior.
Final verification: pinned-base comparison preserves exactly 715 pairs in 11 files; no-op --write preserves every byte and modification time. Parity/self-tests (including Git merge), Ruff check/format, parts, lint-standard checks, page checks, and diff whitespace checks pass. All requested code and documentation are complete; the factory must run the full gate.
