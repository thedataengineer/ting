# 0075. The tokens-saved line is off by default and asks nothing of the agent

- Date of the decision: 2026-12-10
- Decided by: Bob, 2026-12-10 (creator #24773), after four blind reviewers in two rounds called the "tell the user"
  text a dealbreaker: the line is "off by default", printed only when switched on, and every instruction to the agent
  ("At the end of your reply, tell the user...", the 🌱 sign-off) is removed; "CODETEAM_SESSION keeps switching it on
  for our teams so nothing changes for them". 0.2.0 prints no line (Orc-Ting #24791), so the line is built to these rules in the release cut as 0.2.1, which shipped as 1.0.0 (ADR 0102). In 1.0.0 the formatter and help text exist; the host session that supplies the line is not built (SPEC rules 24-31).
- Amends: 0074 (the line and its switch).

## What changed in the spec

- Rule 24: the line is `[ccting] saved ≈ N tokens (estimate)`, a plain output string, printed only when switched on.
- Rule 27: off by default; on by `savings_line = true` in `~/.config/ccting/config.toml`, by `CCTING_TOKENS_SAVED=1`,
  or by a non-empty session key; `savings_line = false` turns it off whatever else is set.
- Rule 29: help and skill text say what the number is and ask nothing of the agent.
- The `saved` JSON object, the baseline, the once-per-session credit and the log are unchanged.

## Not yet in the spec

- Bob's third part, a `ccting saved` report over a period (`--since`, default 7 days), per repository and in total,
  comes after 0.2.0. It will need the log kept without a session key, which rule 28 does not do today.
