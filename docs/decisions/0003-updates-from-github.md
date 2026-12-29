---
status: accepted
date: 2026-12-29
---

# ADR 0003: Updates from GitHub

## Context

A program that stays near the clock for weeks gets old. Windows has no package manager that everybody uses. LUCID-TEXT and RUSTY-RDC already update themselves from their GitHub releases.

## Decision

- The same updater. It asks GitHub for the newest release a few seconds after the start and then every few hours. The menu of the icon near the clock turns that off.
- A new version is installed only with a valid Ed25519 signature that names the version, the architecture and the hash of the program. RUSTY-MIC has a key of its own, never that of another project.
- The new program takes the place of the old one while that still runs. A strip in the window shows the download, then offers to restart. **Later** sends it away until the next version, and the menu of the icon still tells it. The program never restarts by itself: somebody may be speaking.
- The workflow publishes no release without a signature.

## Consequences

- The program is no longer without a network. The sound still never leaves the computer: only the question for a new version and the download do.
- A stolen GitHub account is not enough to install something on the computers of the users: the key is in an environment for version tags only, and the public half is in the source.
- A lost key means that everybody installs the next version by hand.
- GitHub sees the address of the computer that asks, as for any download.
