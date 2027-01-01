<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Changelog

## [0.0.1] - Unreleased

### Highlights

* **Find any part of Beonux**: type a word of everyday life, a licence or an author. A slip in a word does no harm.
* **The same answers everywhere**: the website and the program follow one set of rules, and ten thousand random questions compare them.
* **No package from elsewhere**: the search has no network code, and the library needs nothing but Rust.

### Added

- `make uninstall`, which takes out what `make install` put in, and nothing else.
- Refuse a release whose tag is on a commit that is not on `main`.
- Refuse to release a version whose heading still says that it is not released.
- Refuse a form for reports that GitHub cannot read. The one for faults was such a form.
- Scan the Rust code with CodeQL, and stop CI at a crate with a known fault.
- Run the tests on a Mac in CI too.
- Measure the complexity of the JavaScript in `make check`, with the limits of the Python code.
- A manual, completions for bash, fish and zsh, and a package recipe that CI builds, installs and takes away in a clean Arch Linux.
- The finished program in a release, for two kinds of processor, linked so that it runs on any Linux.
- Hold every Rust function to the limits of the standard in CI, compare an installation with its documentation, and run the example of the README.
- Read every command on every page of the documentation in `make check`, not only on four pages, and hold the licence of every file in CI.
- The format of the inventory, the rules of the search, and questions with the answers that every program must give.
- The search for the website, with everyday words in English and French.
- The same search as a Rust library without packages from elsewhere, and the program `beonux-inventory`, which answers questions as JSON.

### Fixed

- A word or a line with damaged letters no longer stops the program. A line gets its answer, and a word is refused with the reason.
- `--help` works behind other words, and `--language` refuses a language that the list does not have.
- A question with “kiwi fish” kept neither word, because the letters “wi fi” in it became one word.
- Equal answers of the website could change places, because shares such as 0.7 were added with a rest. Both programs count in whole tenths now.
