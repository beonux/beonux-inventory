<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Changelog

## [0.0.1] - not released

### Added

- The format of the inventory, the rules of the search, and questions with the answers that every program must give.
- The search for the website, with everyday words in English and French.
- The same search as a Rust library without packages from elsewhere, and the program `beonux-inventory`, which answers questions as JSON.

### Fixed

- A question with “kiwi fish” kept neither word, because the letters “wi fi” in it became one word.
- Equal answers of the website could change places, because shares such as 0.7 were added with a rest. Both programs count in whole tenths now.
