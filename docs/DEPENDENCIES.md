<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# What comes from other people

Nothing on this list reaches a reader, or a computer that runs Beonux. It helps us to check the work.

## Packages

The lock files hold 1 package, which checks our Python. The library has none. `dependency-baseline.json` keeps that number and `make check` holds it. It may only get smaller, and a new package needs the owner's yes by name.

| Package | Where it is fixed | Why it is here |
| --- | --- | --- |
| `ruff` | `.github/ruff.txt` | Checks our Python code in CI. Approved by the owner on 28 December 2026. |

## Programs

| Program | Why it is here |
| --- | --- |
| Rust | Builds the library and the program. Only its standard library. |
| Python | Makes the list for the website and runs the checks. Only its standard library. |
| Node.js | Runs the search for the website outside a browser, for the tests. Only its standard library. |

## GitHub Actions

Each one is fixed to a commit, and Dependabot proposes newer ones.

| Action | Why it is here |
| --- | --- |
| `actions/checkout` | Brings the code of the commit into the job. |
| `github/codeql-action/analyze` | Ends the search for faults in the code and reports. |
| `github/codeql-action/init` | Starts that search. |
| `github/codeql-action/upload-sarif` | Shows the findings of Scorecard on GitHub. |
| `ossf/scorecard-action` | Measures how the repository is kept, from outside. |
