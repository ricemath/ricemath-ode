# Language coverage

Each language folder of this library should offer the same functions as the C header. A function that a language does not have is on one of two lists. The list in `tools/language_gaps.txt` holds the functions that are not written yet. The table below holds the functions that a language cannot have, or has under another name, each with its reason. The check `tools/check_language_functions.py` compares the header with each language folder and fails when a function is on neither list.

| language | function | reason |
| --- | --- | --- |
