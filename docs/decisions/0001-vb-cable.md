---
status: accepted
date: 2026-12-29
---

# ADR 0001: VB-CABLE as the virtual microphone

## Context

Other programs see a microphone only when a driver brings it, and Windows loads only drivers that Microsoft has signed.

## Decision

- RUSTY-MIC plays into the input of VB-CABLE. Its output is the virtual microphone.
- The user installs it from the page of VB-Audio, which the program opens. VB-Audio allows shipping it with other programs, but a link needs no agreement to keep up to date.
- The program can name the output "Rusty - " and the name of the microphone, as the sound settings of Windows can. Windows keeps "(VB-Audio Virtual Cable)" behind it, so that the user still sees whose it is. The terms of VB-Audio say nothing about renaming.

## Consequences

- One more thing to install, with a restart of Windows.
- The name takes the rights of an administrator, for each new microphone. The program starts itself again for that only, and refuses any device but the cable.
- Somebody who uses the cable for something else hears both.

## Not taken

- Virtual-Audio-Driver, open source: its README asks for the test mode of Windows, and an open issue tells of a silent microphone.
- A driver of our own: a certificate for companies and an account at Microsoft.
