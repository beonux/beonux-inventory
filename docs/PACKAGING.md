<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Packaging beonux-inventory

For people who make a package for a distribution. Nothing is released yet. The names below are those that a release will have.

## What a release has

| File | What it is |
| :--- | :--- |
| `beonux-inventory-VERSION.tar.gz` | The source of the search, for the website and as a Rust library with its program, as Git has it at the tag |
| `beonux-inventory-VERSION-linux-x86_64.tar.gz`, `-linux-aarch64.tar.gz` | The finished program with its pages, in the folders below. It is linked with musl and needs nothing else, so it runs on any Linux |
| `PKGBUILD` | The recipe for Arch Linux, with the checksum of this release |
| `beonux-inventory-VERSION.spdx.json`, `.cdx.json` | The list of parts, in the two usual forms |
| `SHA256SUMS` | The checksums of the files above |

[Check who signed it](VERIFYING.md) says how to compare the files with the tag and the signature.

## Licence

`MIT OR Apache-2.0`. Both texts are in `LICENSES/`, and `make install` puts them in place.

## Build it

You need Rust 1.85 or newer, and Make. There is no package to fetch, so the build works without a network:

```sh
CARGO_NET_OFFLINE=true make build
make install PREFIX=/usr DESTDIR=/the/folder/of/your/package
```

`cargo test --frozen` runs the tests of the library and the program. It needs no network either.

The program reads `/usr/share/beonux/inventory.json`, which the image of Beonux has. Elsewhere a person names a list with `--file`.

## What is installed

| File | Why it is there |
| :--- | :--- |
| `/usr/bin/beonux-inventory` | The program |
| `/usr/share/man/man1/beonux-inventory.1` | Its manual page |
| `/usr/share/bash-completion/completions/beonux-inventory` | What bash offers on Tab |
| `/usr/share/fish/vendor_completions.d/beonux-inventory.fish` | The same for fish |
| `/usr/share/zsh/site-functions/_beonux-inventory` | The same for zsh |
| `/usr/share/licenses/beonux-inventory/MIT.txt` | One licence |
| `/usr/share/licenses/beonux-inventory/Apache-2.0.txt` | The other one |

`make verify-install` installs into an empty folder, compares it with this table, and takes it out again. It also compares the manual page and the completions with the help of the program.

`make uninstall` takes these seven files out again, each by its name, and leaves every other file. Give it the same `PREFIX` and `DESTDIR` as `make install`.

## On Arch Linux

[`pkg/arch/PKGBUILD`](../pkg/arch/PKGBUILD) builds the package from the source. CI does that for every push in a clean Arch Linux, installs it, asks the program for its version, and takes the package away again. [Decision 5](adr/0005-one-recipe-and-a-finished-program.md) says why there is no recipe for another distribution.

## How a release is made

`make release` rehearses the whole way on your computer, and sends nothing. It packs the last commit, unpacks it in an empty folder, runs `make library` there and installs the program into a folder. It does this twice, and stops when one byte differs. So the source is complete, and the same commit gives the same files. On a Mac the program in it is one for the Mac: use it to rehearse only.

A signed tag starts the same program on GitHub, for both kinds of processor. It makes a draft, and the owner publishes it. Two steps run only then, so a rehearsal cannot show them: the signature that says who built the files, and the draft itself.
