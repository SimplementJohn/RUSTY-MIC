---
status: accepted
date: 2026-12-29
---

# ADR 0002: Filters of our own, set as in OBS

## Context

People know the filters of OBS and copy its numbers. The code of OBS is under the GPL, and this project is under the MIT license.

## Decision

- The settings have the names, the ends and the first values that users know from OBS. The code is written from the general theory, not from that of OBS.
- Noise suppression is RNNoise, in Rust with `nnnoiseless`.
- The limiter has no attack time: not one sample passes the threshold.
- Everything runs in mono at 48 kHz. Windows converts.

## Consequences

- The same numbers sound alike, not the same bit for bit. That is still to be compared.
- RNNoise adds about 20 ms.
