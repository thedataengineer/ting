# 0018. Tessera's command is `ts`

- Date of the decision: 2026-11-16
- Decided by: Bob
- Superseded by 0036 (2026-11-29).

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "Names": the command is `ts`; the product keeps its name; the MCP tool names do not change.
- `SPEC-install-2026-11-18.md`, items 4, 5 and 9 rest on it: the short name is a link, a clash on PATH is checked, and the MCP entry keeps the name `codegraph`.

## Why

The team's tools follow Unix's two-letter commands: `ts`, `tm`, `mr`.

## Consequences

- moreutils ships its own `ts`, so install looks for a clash before it links the short name.
- Not chosen: `tessera` as the only command.
