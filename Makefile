# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
.PHONY: help check search library compare test answers speed bench fuzz coverage build install

export PYTHONDONTWRITEBYTECODE := 1
PREFIX ?= /usr/local
DESTDIR ?=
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

test: check search library compare ## Everything CI runs except ruff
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
	@cargo build --release --locked

install: build ## Put the program and its page under PREFIX
	@install -Dm0755 target/release/beonux-inventory "$(DESTDIR)$(PREFIX)/bin/beonux-inventory"
	@install -Dm0644 man/beonux-inventory.1 "$(DESTDIR)$(PREFIX)/share/man/man1/beonux-inventory.1"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/licenses/beonux-inventory" LICENSES/MIT.txt LICENSES/Apache-2.0.txt

.PHONY: release
release: ## Make every file of a release twice, and compare. It sends nothing
	@python3 scripts/release.py try
