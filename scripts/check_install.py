#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Install into an empty folder, and compare that with the table in docs/PACKAGING.md: those files, and no others.

The installed program also has to say what its manual page and its completions say.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def differences(stage: Path, page: str) -> list[str]:
    """What is missing in the folder, and what nobody expects there."""
    table = page.partition("## What is installed\n")[2].partition("\n## ")[0]
    wanted = set(re.findall(r"^\| `(/usr/[^`]+)` \|", table, re.MULTILINE))
    found = {f"/{path.relative_to(stage)}" for path in stage.rglob("*") if path.is_file()}
    faults = [f"missing: {name}" for name in sorted(wanted - found)]
    return faults + [f"not in docs/PACKAGING.md: {name}" for name in sorted(found - wanted)]


def main() -> int:
    """Install, compare, and ask the program that was installed."""
    with tempfile.TemporaryDirectory() as stage:
        subprocess.run(["make", "-s", "install", "PREFIX=/usr", f"DESTDIR={stage}"], cwd=ROOT, check=True)
        if faults := differences(Path(stage), (ROOT / "docs/PACKAGING.md").read_text(encoding="utf-8")):
            print("\n".join(faults))
            return 1
        program = f"{stage}/usr/bin/beonux-inventory"
        calls = (["check_manual.py", "man/beonux-inventory.1", program], ["check_completions.py", program])
        ends = [subprocess.run([sys.executable, "-I", f"scripts/{name}", *words], cwd=ROOT).returncode for name, *words in calls]
    print("installation: as docs/PACKAGING.md says")
    return max(ends)


if __name__ == "__main__":
    sys.exit(main())
