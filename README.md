<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-inventory</h1>

<p align="center">
  Look up any part of Beonux: why it is there, its licence, and the project it comes from.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-inventory/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-inventory/ci.yml?event=pull_request&amp;style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-inventory"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-393D8F?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-inventory"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-inventory?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg?style=for-the-badge" alt="License: MIT or Apache-2.0" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/JavaScript-93450a.svg?style=for-the-badge&amp;logo=javascript" alt="JavaScript" height="28" /></a>
</p>

---

## Contents

**Getting started**

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)

**The beonux-inventory ecosystem**

- [The beonux-inventory ecosystem](#the-beonux-inventory-ecosystem)

**Search reference**

- [Capabilities at a glance](#capabilities-at-a-glance)
- [Ecosystem comparison](#ecosystem-comparison)
- [Benchmarks](#benchmarks)
- [Features](#features)
- [Configuration](#configuration)
- [Examples](#examples)

**Operational**

- [When not to use beonux-inventory](#when-not-to-use-beonux-inventory)
- [Development](#development)
- [Security](#security)
- [Documentation](#documentation)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

Nothing is released yet. The website takes `web/` at a fixed commit. The library and the program for Beonux are built from the source:

```sh
make build
sudo make install
```

`sudo make uninstall` takes it all out again.

---

## Requirements

The search runs in any current browser, or in Node.js 22 or newer. The library and the program need Rust 1.85 or newer. CI tests that version and the current one. A newer Rust is asked for only with a new version of ours, and the changelog says so. Making the list for the website needs Python 3.12 or newer. Neither needs a package from anyone else.

---

## Quick Start

```sh
git clone https://github.com/beonux/beonux-inventory.git
cd beonux-inventory
make build
target/release/beonux-inventory --file tests/inventory.json wifi
```

---

## The beonux-inventory ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| You type | You get |
| :--- | :--- |
| `wifi` or `wi-fi` | `iwd`, the program that connects to Wi-Fi, and the firmware for it |
| `passwrod` | What keeps and checks passwords, in spite of the slip |
| `AGPL` | The parts under that licence |
| `david tolnay` | The libraries of that author |
| `gitlab.gnome.org` | The projects that live there |
| `imprimante` | What prints, on the French page |

---

## Ecosystem comparison

| Repository | What it does with the parts |
| :--- | :--- |
| beonux-inventory | Finds them |
| [beonux-core](https://github.com/beonux/beonux-core) | Writes the list while it builds the system |
| [beonux-settings](https://github.com/beonux/beonux-settings) | Shows them under About, without the internet |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | Shows them on the page What Beonux is made of |

---

## Benchmarks

`make speed` asks eight questions of a list with 10,220 parts, about ten times what Beonux has. The slowest took 1.6 milliseconds on a MacBook Air with an M1 chip. CI fails above 50 milliseconds.

---

## Features

### Everyday words

Few people know that `cups` prints. So each part that we chose carries the words that people use, in English and in French.

### A narrow question stays narrow

Every word you add must fit. `libheif photo` leaves one part, not two lists.

### One set of answers

[The rules](docs/RULES.md) are written down, and [a list of questions](tests/questions.json) comes with the answers that every program must give.

### Nothing leaves the computer

The search has no network code. A newer list is fetched only when a person asks for it.

---

## Configuration

None. The words that mean the same stand in [web/words.toml](web/words.toml).

---

## Examples

```js
const search = beonuxSearch(list.parts, list.same, (field, value) => value);
const [place] = search('wi-fi')[0];
console.log(list.parts[place].name); // iwd
```

### From another program

Start `beonux-inventory` once without a word. Write one question on each line of its input, and read one line of JSON for each. It ends when the input is closed, so the list is read only once.

```sh
printf 'wifi\nfonts\n' | beonux-inventory --most 8
```

The answer holds the question, how many parts were found, and the best of them. The language is that of the person, or the one given with `--language`. The list is `/usr/share/beonux/inventory.json`, or the one given with `--file`. `make install` puts the program, its manual page, the completions of three shells and the licences in place.

---

## When not to use beonux-inventory

It holds no parts of its own beyond a small sample for the tests. It is written for about a thousand entries in a list that is already in memory. For a large collection of documents, use a search engine.

---

## Development

`make test` runs the checks, asks every question and measures how much of the code ran. See [DEVELOPMENT.md](DEVELOPMENT.md).

---

## Security

The list comes from the system image or from a release, both of which are signed. A list in an unknown format, or with a part that lacks a licence, is refused.

Two fuzz targets send made-up lists and questions to the library on each pull request, with ClusterFuzzLite. Whatever once went wrong is kept in `fuzz/corpus/`, and `make library` plays it again.

Report a problem through the [security policy](SECURITY.md), not in a public issue.

---

## Documentation

- [The manual](docs/USER-MANUAL.md)
- [What the search does](docs/RULES.md)
- [The two files](docs/FORMAT.md)
- [How the pieces fit](docs/ARCHITECTURE.md)
- [Decisions](docs/adr/README.md)
- [What a release has](docs/PACKAGING.md)
- [What could go wrong](docs/THREAT_MODEL.md)
- [When something needs doing](docs/RUNBOOK.md)
- [What comes from other people](docs/DEPENDENCIES.md)
- [Check who signed it](docs/VERIFYING.md)

---

## Stability guarantees

None before 0.1.0. Pin an exact commit.

---

## License

Dual-licensed under [MIT](LICENSES/MIT.txt) or [Apache 2.0](LICENSES/Apache-2.0.txt), at your option. Each part of Beonux keeps the licence of its own project.
