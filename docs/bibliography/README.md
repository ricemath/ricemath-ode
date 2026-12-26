# Sources and methods of the public functions

This folder says, for each public function, where its method comes from and where the method is written out.
The statement is true or the gap is listed: a gap stays visible until it is closed.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` is where the data were checked
  and the date, or "no". A register check proves the publication data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`;
  `refs` = list of `{work, locator, read, via, role}`; `note`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. A work that
    nobody read has `read = "none"` and `locator = "missing"`.
  - `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published, textbook, derived, definition, algorithm, constants or same-as (a bulk, `_u`,
    `_into` or typed form; `of` is the plain function; no refs).
- `first-gaps.txt`: the names that had a gap at the start. It only gets shorter.
- `../missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `../methods/<module>.md`: one section for each function that is not same-as.

## When a function is complete

- `definition` or `derived`: its section holds a `**Definition**` or a `**Derivation**` from stated
  starting equations. Fitted coefficients cannot be derived.
- another kind: one ref with a locator, `read` direct or via, and a role of formula or algorithm
  (constants for the kind constants).
- `same-as`: the plain function is complete.

A function with no entry is "next part" in the gap list. A function whose only named source is a paid
standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of
2026-12-25". Part 1 has no such function.

## Commands

- `python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the
  `# References` part of each rustdoc, the Sources lines of `docs/pages/functions.md` and one README line.
- `python3 -I tools/bibliography.py --check` fails, with the name and what to write, for a missing entry, a
  complete function in the gap list, a gap name not in `first-gaps.txt`, a name not in `src/`, a ref with no
  work, a missing `via` or heading, a direct or via ref with no locator, a spec citation that claims more
  than the register, and a generated file that differs from `--write`.
- `python3 -I tests/bibliography/run.py` proves each failure on a small sample.

A spec citation of a publication has `work: <key>`; its `read` may not say more than the register.
