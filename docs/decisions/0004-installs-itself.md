---
status: accepted
date: 2026-12-29
---

# ADR 0004: The program installs itself

## Context

The program is one `.exe` that works where it was downloaded. Starting with Windows and updates need a place that stays, and people look for the program in the Start menu. An installer would be a second program to build, sign and explain.

## Decision

- No separate installer: the same program is also published as `...-setup.exe`, and with that name it installs itself instead of opening its window. `--install` does the same. The updates never take that file.
- It goes to `%LOCALAPPDATA%\Programs\Rusty Mic`, for the current user, with an entry in the Start menu and in the installed apps of Windows. A shortcut on the desktop and the start with Windows are the choice of the user.
- A running RUSTY-MIC is asked to quit first. If it does not, nothing is changed.
- "Uninstall" in the settings of Windows runs `rusty-mic.exe --uninstall`, which asks first, gives the virtual microphone its name "CABLE Output" back if it has one of ours, and says how it went.
- `--quiet` does either without a window, for scripts.

## Consequences

- No administrator rights to install. Everything written is in folders of the user and under `HKEY_CURRENT_USER`.
- The name of the cable is the exception, as in [0001](0001-vb-cable.md): Windows asks. When the user says no, and with `--quiet`, the cable keeps its name.
- Uninstalling leaves the settings, the presets and VB-CABLE.
- While an older version is replaced, the virtual microphone is silent for a moment.
- A running program cannot delete itself: it moves to the temporary folder.
