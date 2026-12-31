<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# The rules of the search

Two programs follow these rules: `web/search.js` on the website and the Rust library in Beonux. `tests/questions.json` holds questions with the answers both must give.

## What goes in

The parts stand in this order before a search: ours first, then those that we chose, then those that others need. Inside each group they stand by name in small letters, then by `id`.

## From text to words

1. Write everything in small letters and take the accents off (Unicode NFD, then drop every mark). The Turkish `İ` becomes `i`. The German `ß` is no letter of a word, so it divides words.
2. The word `wi` with a blank or a hyphen and the word `fi` behind it become `wifi`. Nothing else changes: `kiwi fish` stays two words.
3. A word is a run of `a` to `z`, `0` to `9` and `+`. Everything else divides words.
4. A word of more than three letters loses one `s` at its end, but not when it ends in `ss`.

## How much a word says

A part has each word once, with the highest weight that it earns.

| Where the word stands | Weight |
| :--- | ---: |
| Name | 10 |
| Everyday words | 6 |
| What it does | 4 |
| Kind, licence, language, maker | 3 |
| Address of the original project, author, why it is here | 2 |
| What needs it, what it is inside of | 1 |

## What a question finds

For each word of the question, a part gets the best of these:

| Match | Share of the weight, in tenths |
| :--- | ---: |
| The word itself | 10 |
| A word that begins with it | 7 |
| A word that means the same (`web/words.toml`) | 5 |
| Nothing of the above exists in any part of the whole list, and the word has more than three letters: the known word most like it | 4 |

"Most like it" compares pairs of letters. Each word gives the set of its pairs, the last letter paired with a space. Twice the number of shared pairs, divided by the number of pairs in both sets, must be more than 0.6. The lengths differ by two letters at most. On a tie the first word in the alphabet wins.

A part is an answer only if it has something for every word. A word that is found nowhere, not even nearly, therefore leaves no answer. The score is the sum over the words, and a word that is asked twice counts twice. A part that we chose gets 10 more, once for the whole question. All scores are whole numbers, so equal answers stay equal. The highest score comes first; on a tie the order from above decides. A question without words finds every part.

## Filters

Kind, family of licences, place of the original project, maker, and "written in Rust" narrow the answers. They never change the order. Beside each choice stands the number of parts it would leave, counted with all other filters on.

## What the search never does

It sends nothing, keeps nothing and changes no fact. The offline assistant of Beonux may choose among the answers of this search. It cannot add a part or a sentence.
