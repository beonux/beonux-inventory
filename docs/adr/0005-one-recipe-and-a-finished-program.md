<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# 5. One recipe, and a finished program for the rest

Status: accepted
Written down: 2026-12-31

## Context

A repository can carry recipes for many systems: Debian, Fedora, Homebrew, Nix. Each one is a promise that somebody tries it. Beonux is built from Arch Linux packages, and it is the only system with the list that this program reads.

## Decision

We carry one recipe, `pkg/arch/PKGBUILD`, because CI builds, installs and removes it on every push. For every other Linux, a release has the finished program with its pages. It is linked with musl and needs nothing else.

We add no recipe that no check runs. A person who makes a package for another system finds what they need in [Packaging](../PACKAGING.md).

## Consequences

Nobody meets a recipe of ours that stopped working unseen. Outside of Arch Linux a person unpacks an archive, or builds with Make. A recipe for another system can join when it comes with a check that installs it.
