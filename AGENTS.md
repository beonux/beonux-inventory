<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# beonux-inventory: instructions for agents

This repository holds the search of everything Beonux is made of. The website, System Settings and later the launcher use it, so a person finds the same thing everywhere.

1. **Rules first.** `docs/RULES.md` says what the search does and `tests/questions.json` what it must find. Change them first, then every program in the same change.
2. **Never write an answer because a program gave it.** Read it, and ask whether a person would expect it.
3. **No invented fact.** Versions, licences and addresses come from the build of the system. An empty field stays empty.
4. **The assistant chooses, it does not write.** It may name parts that the search found, and nothing else.
5. **No network and no dependency** in the search.
6. **Nothing goes to `main`** until the owner says so. Until `feat/v0.0.1` is there, work goes to the newest `night/` branch. Versions go up by `0.0.1`.
7. **One command checks a change:** `make test`.
