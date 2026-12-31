# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
.PHONY: help check search test answers speed

export PYTHONDONTWRITEBYTECODE := 1
MEASURED = --experimental-test-coverage --test-coverage-include=web/search.js --test-coverage-lines=100 --test-coverage-branches=100

help: ## List the tasks
	@grep -hE '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-10s %s\n", $$1, $$2}'

check: ## The pages, the links, the versions and what comes from others
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check_names.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_versions.py
	@python3 -I scripts/check_dependencies.py
	@python3 scripts/check-diagrams.py
	@echo "check: passed"

search: ## Ask every question, and a thousand random ones; every line of the search runs
	@node --test $(MEASURED) tests/ask.mjs tests/always.mjs

test: check search ## Everything CI runs except ruff
	@python3 scripts/coverage.py

answers: ## Print what the search finds, to be read before it goes into tests/questions.json
	@node tests/ask.mjs --answers

speed: ## Measure the search with ten times as many parts as Beonux has
	@node tests/speed.mjs
