<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Development

You need Python 3.12 or newer, Node.js 22 or newer, Git and Make. `make help` lists the tasks.

- `make test` runs what CI runs, except the Python style check. For that one, run `ruff check .` and `ruff format --check .`.
- `make answers` prints what the search finds for every question. Read it before an answer goes into `tests/questions.json`.
- `make speed` measures the search with ten times as many parts as Beonux has.

## Where things are

| Path | What it holds |
| --- | --- |
| `docs/RULES.md` | What the search does. The programs follow it. |
| `docs/FORMAT.md` | The two files: what the system build writes, and what the website reads. |
| `tests/questions.json` | Questions with the answers that every program must give. |
| `tests/inventory.json` | 68 real parts for those questions. |
| `web/` | The search in a browser, its words, and the program that makes its list. |
