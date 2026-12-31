# Language coverage

Each language folder of this library should offer the same functions as the C header. A function that a language does not have is on one of two lists. The files in `tools/language_gaps/` list the functions that are not written yet, one sorted function name per line in each language file. A language with no gap has no file. The table below holds the functions that a language cannot have, or has under another name, each with its reason. The check `tools/check_language_functions.py` compares the header with each language folder and fails when a function is on neither list.

| language | function | reason |
| --- | --- | --- |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the
base does not have the file, `git rm` it), then run the same command. Never join
both sides: this brings back lines of finished functions.
