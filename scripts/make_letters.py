#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Write src/letters.rs: which plain letter stands below an accent, and which signs are marks.

    scripts/make_letters.py            write the file
    scripts/make_letters.py --check    fail when it differs from what the file has

Rust's standard library cannot take a letter apart. The tables come from the Unicode data that
Python has, so an older Python with older data cannot check them, and says so.
"""

import re
import sys
import unicodedata
from pathlib import Path

FILE = Path(__file__).resolve().parents[1] / "src" / "letters.rs"
KEPT = set("abcdefghijklmnopqrstuvwxyz0123456789+")
HEAD = """// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Letters with their accents taken off. `scripts/make_letters.py` writes this file.

/// The Unicode data that the tables come from.
#[cfg(test)]
pub const UNICODE: &str = "{version}";

/// Letters with an accent, and the plain letter below it. A table is read in rows.
#[rustfmt::skip]
pub const PLAIN: [(char, u8); {letters}] = [
{plain}];

/// The first and the last of each run of marks. They belong to the letter before them.
#[rustfmt::skip]
pub const MARKS: [(char, char); {runs}] = [
{marks}];
"""


def is_mark(sign: str) -> bool:
    """Whether a sign belongs to the letter before it."""
    return unicodedata.category(sign).startswith("M")


def plain_letters() -> list[tuple[int, str]]:
    """Each sign that is a plain letter once its marks are gone."""
    found = []
    for number in range(128, sys.maxunicode + 1):
        left = [sign for sign in unicodedata.normalize("NFD", chr(number)) if not is_mark(sign)]
        if len(left) == 1 and left[0] in KEPT:
            found.append((number, left[0]))
    return found


def runs_of_marks() -> list[tuple[int, int]]:
    """The marks, as runs of neighbours."""
    runs: list[tuple[int, int]] = []
    for number in range(128, sys.maxunicode + 1):
        if is_mark(chr(number)):
            if runs and runs[-1][1] == number - 1:
                runs[-1] = (runs[-1][0], number)
            else:
                runs.append((number, number))
    return runs


def rows(pairs: list[str]) -> str:
    """The pairs of a table, six in a row."""
    return "".join(f"    {', '.join(pairs[at : at + 6])},\n" for at in range(0, len(pairs), 6))


def rust() -> str:
    """The whole file."""
    letters, runs = plain_letters(), runs_of_marks()
    return HEAD.format(
        version=unicodedata.unidata_version,
        letters=len(letters),
        runs=len(runs),
        plain=rows([f"('\\u{{{number:x}}}', b'{letter}')" for number, letter in letters]),
        marks=rows([f"('\\u{{{first:x}}}', '\\u{{{last:x}}}')" for first, last in runs]),
    )


def older(version: str, text: str) -> bool:
    """Whether the tables in this text come from newer Unicode data than this version."""
    there = re.search(r'UNICODE: &str = "([0-9.]+)"', text)[1]
    return [int(part) for part in version.split(".")] < [int(part) for part in there.split(".")]


def main() -> int:
    """Write the file, or compare it."""
    if "--check" not in sys.argv:
        if FILE.is_file() and older(unicodedata.unidata_version, FILE.read_text(encoding="utf-8")):
            print("letters: this Python has older Unicode data than the file, so nothing was written")
            return 1
        FILE.write_text(rust(), encoding="utf-8")
        return 0
    text = FILE.read_text(encoding="utf-8")
    if f'"{unicodedata.unidata_version}"' not in text:
        print("letters: this Python has other Unicode data, so nobody compared the tables")
        return 0
    same = text == rust()
    print("letters: as Unicode has them" if same else "letters: run scripts/make_letters.py")
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main())
