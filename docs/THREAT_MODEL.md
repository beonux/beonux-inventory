<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# What could go wrong, and what stops it

The search reads a list and a question, and prints an answer. It opens no network connection, and writes no file. So the dangers are a list that lies, and a list or a question that stops the program.

| What could happen | What stops it | Where to see it |
| :--- | :--- | :--- |
| A list is damaged or of another format | It is refused as a whole, with the reason. There is never half an answer | `src/inventory.rs`, `docs/FORMAT.md` |
| A list names a licence text outside of its folder | Such a list is refused | `src/inventory.rs` |
| A list or a question stops the program | Fuzzers send made-up ones, and the kept ones run in every test | `fuzz/` |
| A question takes very long | The speed is measured with ten times as many parts, and CI has a limit | `make speed`, `make bench` |
| The program reads or writes memory that is not its own | Rust refuses to build unsafe code here | `Cargo.toml`, `unsafe_code = "forbid"` |
| A tool of the build is replaced | Each action and each package is fixed to a commit or a checksum | `docs/DEPENDENCIES.md` |
| Someone changes our work under our name | The owner signs what enters a release branch, and the public keys are in the repository | [Check who signed it](VERIFYING.md) |
| The files of a release are not those of the source | They are made twice and compared, and GitHub signs who built them | `scripts/release.py` |

## What this does not cover

The search repeats what the list says. Whether a licence in it is right is up to the build of the system that writes it. The website and Settings show the answers, and have to treat them as text. We have not asked anybody from outside to test this repository.

Something wrong? [SECURITY.md](../SECURITY.md) says how to tell us in private.
