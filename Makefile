# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
.PHONY: help check search library compare test answers speed bench fuzz coverage build install uninstall verify-install complexity

export PYTHONDONTWRITEBYTECODE := 1
PREFIX ?= /usr/local
DESTDIR ?=
# A release names x86_64-unknown-linux-musl or its sister here, so that its program runs on every Linux.
TARGET ?=
PROGRAM = target/$(if $(TARGET),$(TARGET)/)release/beonux-inventory
MEASURED = --experimental-test-coverage --test-coverage-include=web/search.js --test-coverage-lines=100 --test-coverage-branches=100

help: ## List the tasks
	@grep -hE '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-10s %s\n", $$1, $$2}'

check: ## The pages, the links, the versions and what comes from others
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check_names.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_form.py
	@python3 -I scripts/check_snippets.py "beonux-inventory=cargo run -q --release -- --help"
	@python3 -I scripts/check_spelling.py
	@python3 -I scripts/check_complexity.py
	@python3 -I scripts/check_js.py
	@python3 -I scripts/check_versions.py
	@python3 -I scripts/check_dependencies.py
	@python3 scripts/check-diagrams.py
	@python3 -I scripts/make_letters.py --check
	@echo "check: passed"

search: ## Ask every question, and a thousand random ones; every line of the search runs
	@node --test $(MEASURED) tests/ask.mjs tests/always.mjs

library: ## The Rust library and its program: style, lint, text and tests
	@cargo fmt --all --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check
	@cargo clippy --locked --all-targets -- -D warnings
	@RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps
	@cargo test --locked

compare: build ## Ask the website and the library ten thousand random questions
	@node tests/compare.mjs

test: check search library compare verify-install ## The checks, both searches and a trial installation. DEVELOPMENT.md says what CI adds
	@python3 scripts/coverage.py

answers: ## Print what the search finds, to be read before it goes into tests/questions.json
	@node tests/ask.mjs --answers

speed: ## Measure the search with ten times as many parts as Beonux has
	@node tests/speed.mjs

coverage: ## Every line, function and region of the library is reached by a test. Needs cargo-llvm-cov
	@cargo llvm-cov --locked --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100

bench: ## Measure the library with ten times as many parts as Beonux has
	@cargo bench --locked

fuzz: ## Send made-up files and questions to the library. Needs cargo-fuzz and nightly Rust
	@for target in read ask; do \
		mkdir -p fuzz/found/$$target; \
		cargo +nightly fuzz run $$target fuzz/found/$$target fuzz/corpus/$$target -- -max_total_time=60 -max_len=4000 || exit 1; \
	done

build: ## Build the program
	@cargo build --release --locked $(if $(TARGET),--target $(TARGET))

install: build ## Put the program, its manual page and what Tab offers under PREFIX
	@install -d "$(DESTDIR)$(PREFIX)/bin" $(addprefix "$(DESTDIR)$(PREFIX)/share"/,man/man1 licenses/beonux-inventory \
		bash-completion/completions fish/vendor_completions.d zsh/site-functions)
	@install -m0755 $(PROGRAM) "$(DESTDIR)$(PREFIX)/bin/beonux-inventory"
	@install -m0644 man/beonux-inventory.1 "$(DESTDIR)$(PREFIX)/share/man/man1/"
	@install -m0644 LICENSES/MIT.txt LICENSES/Apache-2.0.txt "$(DESTDIR)$(PREFIX)/share/licenses/beonux-inventory/"
	@install -m0644 completions/beonux-inventory.bash "$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-inventory"
	@install -m0644 completions/beonux-inventory.fish "$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/"
	@install -m0644 completions/_beonux-inventory "$(DESTDIR)$(PREFIX)/share/zsh/site-functions/"

uninstall: ## Take out again what make install put under PREFIX, each file by its name
	@rm -f -- "$(DESTDIR)$(PREFIX)/bin/beonux-inventory" $(addprefix "$(DESTDIR)$(PREFIX)/share"/,man/man1/beonux-inventory.1 \
		licenses/beonux-inventory/MIT.txt licenses/beonux-inventory/Apache-2.0.txt bash-completion/completions/beonux-inventory \
		fish/vendor_completions.d/beonux-inventory.fish zsh/site-functions/_beonux-inventory)
	@rmdir -- "$(DESTDIR)$(PREFIX)/share/licenses/beonux-inventory" 2>/dev/null || :

verify-install: ## Install into an empty folder and take it out again: the right files, and nothing left
	@python3 -I scripts/check_install.py

complexity: ## No Rust function is too hard to read. Needs rust-code-analysis-cli 0.0.25
	@python3 -I scripts/check_rust_complexity.py

.PHONY: release
release: ## Make every file of a release twice, and compare. It sends nothing
	@python3 scripts/release.py try

.PHONY: crates
crates: ## No crate has a known fault. Needs cargo-deny
	@cargo deny --all-features check
	@# The fuzzer has a licence of its own, and reaches no program.
	@cargo deny --manifest-path fuzz/Cargo.toml --all-features --config deny.toml check advisories sources

.PHONY: licences
licences: ## Every file names its licence. Needs reuse
	@reuse lint --quiet
