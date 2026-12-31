<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# When something needs doing

## A search finds the wrong part

1. Write the question and the right answer into `tests/questions.json`. `make search` has to fail now.
2. A missing everyday word goes into `web/words.toml`. A wrong rule is changed in `docs/RULES.md` first, then in both programs.
3. Run `make answers` and read what changed for the other questions. Then run `make test`.

## Both programs differ

`make compare` prints the question and both answers. [The rules](RULES.md) say which one is right. Add the question to `tests/questions.json` before you repair it.

## The format changes

1. Give `format` the next number in `docs/FORMAT.md`.
2. Change both readers. They refuse a number that they do not know, so an old program never shows half of a new list.
3. The build of the system, Settings and the website have to follow in the same release.

## A release

`make release` makes every file twice, tests the packed source and compares. It sends nothing. The owner signs the tag, GitHub makes a draft, and the owner publishes it.
