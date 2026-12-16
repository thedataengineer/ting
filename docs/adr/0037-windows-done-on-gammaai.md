# 0037. Done item 10 is met on gammaAI through `make windows-run`

- Date of the decision: 2026-11-29
- Decided by: Bob (relayed by Designer-Model, #17913)
- Superseded by 0056 (2026-12-07).

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, Done, item 10: it is met when `make windows-run` on gammaAI passes `make check` and the whole suite at one develop commit. It holds up no other landing.

## Why

Item 10 said only "Tessera builds and runs on Windows", so nothing in the records could show it met. The team's Windows machine is gammaAI, reached through `make windows-run`, which gates nothing (creator, 2026-11-28). The designer proposed this condition (question `done-10-windows`), and Bob agreed: "yes, unless an earlier ruling says otherwise (I found none)".

## Consequences

- Item 10 is judged on one develop commit, with the check and the whole suite both run there.
- A Windows failure is fixed forward. It holds up no other landing.
