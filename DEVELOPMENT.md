<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Development

You need Rust, Python 3.12 or newer, Node.js 22 or newer, Git and Make. `make help` lists the tasks.

- `make test` runs the checks, both searches, ten thousand comparisons and a trial installation. CI runs more:
  - the Python style check: `ruff check .` and `ruff format --check .`;
  - `cargo +1.85.1 test --locked`, with the oldest Rust that we support;
  - `make coverage bench speed`, `make complexity`, `make licences` and `make crates`;
  - the package in a clean Arch Linux, built and installed with Docker. `.github/workflows/ci.yml` has the command.
- `make answers` prints what the search finds for every question. Read it before an answer goes into `tests/questions.json`.
- `make compare` asks both programs ten thousand random questions, and fails when one answer differs.
- `make release` makes every file of a release twice, tests the packed source and compares.
- `make coverage`, `make bench` and `make fuzz` are for the library.
- `make verify-install` installs into an empty folder and looks at the result.
- CI runs every check on Ubuntu, and the tests on a Mac too.
- `make complexity` measures the Rust code. It needs `rust-code-analysis-cli`, `make licences` needs `reuse`, and `make crates` needs `cargo-deny`. CI runs all three.
- `make speed` measures the search with ten times as many parts as Beonux has.

## Where things are

| Path | What it holds |
| --- | --- |
| `docs/RULES.md` | What the search does. The programs follow it. |
| `docs/FORMAT.md` | The two files: what the system build writes, and what the website reads. |
| `tests/questions.json` | Questions with the answers that every program must give. |
| `tests/inventory.json` | Real parts for those questions. |
| `src/` | The search in Rust, and the program `beonux-inventory`. `src/letters.rs` is written by `scripts/make_letters.py`. |
| `fuzz/` | What must hold for any file and any question. `make library` tries the kept ones again. |
| `web/` | The search in a browser, its words, and the program that makes its list. |

## What the checks cover

CI runs everything on Ubuntu, because `beonux-inventory` is made for Beonux, which is a Linux system. It runs the tests on a Mac too. The search of the websites is JavaScript, and CI runs it with Node.js. No check runs it in Firefox or Safari.

`scripts/check_complexity.py` measures the Python code, and `scripts/check_rust_complexity.py` the Rust code. `scripts/check_js.py` holds the JavaScript to the same limits. It reads the language itself, because Node.js brings no program that does. Code that it cannot read is a fault.

## In a container

An editor that knows dev containers opens this repository with everything that `make test release` needs. The image is Ubuntu 26.04, held by its checksum, and CI builds and uses it.
