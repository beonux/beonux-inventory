<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Contributing to beonux-inventory

1. Branch from the latest `feat/v<next-version>`. Where there is none yet, branch from the newest `night/` branch, and never from `main`.
2. A change to a rule starts in `docs/RULES.md` and `tests/questions.json`. Then the programs follow, all of them in the same change.
3. Run `make test`, `ruff check .` and `ruff format --check .`.
4. Add no dependency.
5. Sign your commits, and sign them off with `git commit -s`.

You found a search that should give a better answer? Open an issue with the words you typed and the part you expected.
