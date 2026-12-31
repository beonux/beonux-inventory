#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Hold every Rust function, and every Rust file, to a size that a person can still follow.

scripts/check_rust_complexity.py    needs rust-code-analysis-cli 0.0.25

The limits are those of the repository standard. scripts/check_complexity.py does the same for Python.
"""

import json
import subprocess
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LIMITS = {"cyclomatic": 10, "cognitive": 15, "difficulty": 30, "lines": 60}
FILE_LINES = 500


def faults_in(space: dict, path: str) -> Iterator[str]:
    """Each function in this part of a file that is over a limit."""
    for part in space["spaces"]:
        numbers = part["metrics"]
        values = {
            "cyclomatic": numbers["cyclomatic"]["sum"],
            "cognitive": numbers["cognitive"]["sum"],
            "difficulty": numbers["halstead"].get("difficulty") or 0,
            "lines": numbers["loc"]["sloc"],
        }
        if part["kind"] == "function":
            over = (f"{name} {value:g}, at most {LIMITS[name]}" for name, value in values.items() if value > LIMITS[name])
            yield from (f"{path}:{part['start_line']}: {part['name']}: {text}" for text in over)
        yield from faults_in(part, path)


def main() -> int:
    """Measure every Rust file that Git knows. One that was not measured is a fault."""
    said = subprocess.run(["git", "ls-files", "*.rs"], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    files = [name for name in said.splitlines() if (ROOT / name).is_file()]
    chosen = [word for name in files for word in ("-p", name)]
    call = ["rust-code-analysis-cli", "-m", "-O", "json", *chosen]
    lines = subprocess.run(call, cwd=ROOT, capture_output=True, text=True, check=True).stdout.splitlines()
    pages = {page["name"]: page for page in map(json.loads, filter(str.strip, lines))}
    faults = [f"{name}: not measured" for name in files if name not in pages]
    faults += [fault for name, page in pages.items() for fault in faults_in(page, name)]
    for name in files:
        count = len((ROOT / name).read_text(encoding="utf-8").splitlines())
        faults += [f"{name}: {count} lines, at most {FILE_LINES}"] if count > FILE_LINES else []
    print("\n".join(faults) or f"complexity: {len(files)} Rust files, no function over a limit")
    return 1 if faults or not files else 0


if __name__ == "__main__":
    sys.exit(main())
