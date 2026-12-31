<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# What comes from other people

Nothing on this list reaches a reader, or a computer that runs Beonux. It helps us to check the work.

## Packages

The lock files hold 23 packages: the library has none, the fuzzer 10, and thirteen check our Python and our licences. `dependency-baseline.json` keeps that number and `make check` holds it. It may only get smaller, and a new package needs the owner's yes by name.

| Package | Where it is fixed | Why it is here |
| --- | --- | --- |
| `libfuzzer-sys` | `fuzz/Cargo.lock` | Sends made-up files and questions to the library. It brings the other nine, and none reaches the library or the program. |
| `ruff` | `.github/ruff.txt` | Checks our Python code in CI. Approved by the owner on 28 December 2026. |
| `reuse` | `.github/reuse.txt` | Checks in CI that every file names its licence. Approved by the owner by name; the list with its checksums on 31 December 2026. |
| `chardet` | `.github/reuse.txt` | Tells `reuse` in which letters a file is written. Approved by the owner by name. |
| `attrs` | `.github/reuse.txt` | Holds the settings of `reuse`. |
| `boolean.py` | `.github/reuse.txt` | Reads “and” and “or” in the name of a licence, for `license-expression`. |
| `charset-normalizer` | `.github/reuse.txt` | `reuse` can use it in place of `chardet`; fixed so that no other version comes in. |
| `click` | `.github/reuse.txt` | Reads the options of `reuse`. |
| `jinja2` | `.github/reuse.txt` | Writes the reports of `reuse`. |
| `license-expression` | `.github/reuse.txt` | Reads names such as `MIT OR Apache-2.0`. |
| `markupsafe` | `.github/reuse.txt` | Needed by `jinja2`. |
| `python-debian` | `.github/reuse.txt` | Reads the older form of a licence list. |
| `python-magic` | `.github/reuse.txt` | Tells text from pictures. |
| `tomlkit` | `.github/reuse.txt` | Reads `REUSE.toml`. |

## Programs

| Program | Why it is here |
| --- | --- |
| Rust | Builds the library and the program. Only its standard library. |
| `cargo-llvm-cov` | Shows in CI that every line of the library is reached by a test, as in our other Rust repositories. |
| `cargo-deny` | Stops CI at a crate with a known fault, another licence or another source. Approved by the owner on 31 December 2026. |
| `cargo-fuzz` | Runs the fuzz targets on a developer's computer. |
| Python | Makes the list for the website and runs the checks. Only its standard library. |
| Node.js | Runs the search for the website outside a browser, for the tests. Only its standard library. |
| Arch Linux | A container in CI, held by its checksum, builds and installs the package. Our other repositories use the same one. |
| `rust-code-analysis-cli` | Measures in CI how hard a Rust function is to read, as in our other Rust repositories. |

## GitHub Actions

Each one is fixed to a commit, and Dependabot proposes newer ones.

| Action | Why it is here |
| --- | --- |
| `actions/attest-build-provenance` | Signs who built the files of a release. |
| `actions/checkout` | Brings the code of the commit into the job. |
| `actions/download-artifact` | Hands the files of a release to the next job. |
| `actions/upload-artifact` | Keeps the files of a rehearsal for a week. |
| `github/codeql-action/analyze` | Ends the search for faults in the code and reports. |
| `github/codeql-action/init` | Starts that search. |
| `github/codeql-action/upload-sarif` | Shows the findings of Scorecard on GitHub. |
| `google/clusterfuzzlite/actions/build_fuzzers` | Builds the fuzz targets in the image that `.clusterfuzzlite/Dockerfile` fixes by digest. |
| `google/clusterfuzzlite/actions/run_fuzzers` | Runs them for each pull request and every night. |
| `ossf/scorecard-action` | Measures how the repository is kept, from outside. |

## For the container only

`.devcontainer/` starts from the official image `ubuntu:26.04`, held by its checksum. The owner approved it on 30 December 2026. It adds `build-essential`, `ca-certificates`, `git`, `make`, `nodejs`, `python3`, `rustup` from Ubuntu. Nothing of it is in a release.
