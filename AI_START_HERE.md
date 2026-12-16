# AI Start Here: Explain, Build and Use Ting

You are an AI assistant reading the Ting repository for the first time. A user has asked something like:

> Would this help you work in my codebase? Can you set it up?

Your job is to decide whether Ting helps with the work in front of you, explain it plainly, build it if the
user wants it, verify it, and leave the user knowing what changed. Use this document before improvising.

## Status you must carry into every answer

Ting indexes a project's symbols by name, with the calls, imports and inheritance between them, and keeps the
index current. It answers in one call: callers, callees, impact, a symbol's source, or `explore` by names or a
question. It matches names and indexed code words, not meaning. It runs one HTTP server per machine, not one per
agent: every agent, project and git worktree reaches it over MCP, and the stdio relay is only for clients that need
it (Cursor, clients that cannot take a URL, and Windows in 1.0.0). Ting is **released**, version `1.0.0`,
for macOS, Linux and Windows. It makes no network call, and version 1.0.0 carries no CodeGraph name on its own things (`ccting`, `.ccting/ccting.db`,
`~/.local/state/ccting`, `CCTING_*`).

Its own results, the case the README makes in "Why try it":

- **One call answers.** `explore` takes names or a question and returns the matching symbols' source, what depends
  on them, and the call path among the names when three or more of them form a call chain.
- **Fresh.** A background builder keeps the index in sync; `fresh: true` on a tool call, or
  `ccting checkpoint --fresh`, waits until it matches the working tree, and every answer ends with an `Index:` line.
- **New worktrees start indexed.** `ccting project seed` copies a sibling worktree's index instead of rebuilding.
- **Gaps are marked.** Every callers, impact, orphans, affected, references, reachable and orphaned-by answer says
  `Complete.` or `May be missing edges:` with the reason. Files that hold no code and ignored paths are never
  counted as missing.
- **Fast.** A cold index of mootx01-ce (2,852 files, commit `4e076e80`) in 35.1 s and 32.5 s, peak memory 1.89 GB
  and 1.75 GB, two runs, Ting at commit `7a685228`
  ([`docs/SCORECARD.md`](docs/SCORECARD.md#speed)); sharkdp/fd v10.5.2 (commit `b2a287b3`, 30 files) in 0.33 s, the
  median of 10 runs, Ting 0.2.0.
- **Checked.** 68 core answers compared with the CodeGraph fork on mootx01-ce: 0 differ, 3 are known differences and 25 are
  reported but not judged because their output text is not compared; the 3 are the `files` listing of QueueKit in
  its flat, grouped and JSON forms, where a kernel difference gives Ting only the first enum member of a Swift
  `case a, b` (87 symbols in `Job.swift`, the fork 100) ([`docs/SCORECARD.md`](docs/SCORECARD.md#parity)); on 12
  hand-labelled repos it names the reason an answer may be incomplete in 56 of 56 cases
  ([`docs/SCORECARD.md`](docs/SCORECARD.md#correct-answers)). The CodeGraph compared is CodeGraph 1.6.2-sm.12,
  Codedaptive's own fork of CodeGraph, not the upstream release.

How it compares with CodeGraph is its own section below ([How it compares](#how-it-compares)).

The path that works, the same one the README and `llms.txt` give:

    brew install codedaptive/codechi/ccting        # or the curl or Windows installer (README, Get it)
    ccting --version                               # 1.0.0 (<commit>)
    cd <project>
    ccting init -y .                               # build the index into .ccting/
    ccting status                                  # ends with "Index is up to date"
    ccting callers <function>                      # every caller, with file and line

- Packages (README, Get it): Homebrew (`brew install codedaptive/codechi/ccting`), which checks each build against
  the SHA-256 the formula pins; the curl and Windows installers, which check `checksums.txt` and its minisign
  signature; or a release zip by hand, which the user checks against `checksums.txt`. Building this repository is
  the second way.
- Once installed, `ccting install` sets the binary up for the user without root: it writes each AI client's MCP
  entry (HTTP to the one server on the machine for Claude Code and Codex, the stdio relay for Cursor), and registers
  a login service that keeps that server running (on Windows in 1.0.0 every entry is the stdio relay and no service
  is registered). `ccting uninstall` removes exactly what
  it placed, the login service included ([`docs/SPEC-install-2026-11-18.md`](docs/SPEC-install-2026-11-18.md); options in the
  README). It edits the user's AI client configuration, so run it only with the user's approval.
- Every dependency is public; the build fetches Moot's Kits and `ccvcslib` by git tag (see [Install or build](#2-install-or-build)).
- The license is MIT ([`LICENSE`](LICENSE)); the third-party code it lists keeps its own licenses.

## What to read, in this order

1. [`README.md`](README.md): what Ting is, who it is for, what it is not, every command and its options.
2. This file: how to decide, build, verify and use it safely.
3. [`llms.txt`](llms.txt): the index of the documents and of the source files that settle a question.
4. [`SECURITY.md`](SECURITY.md): what Ting reads, writes and runs on the user's machine.
5. [`docs/README.md`](docs/README.md): the documents under `docs/` and what each is for.

When a document and the code disagree, the code is right. The fastest checks are the program's own help
(`ccting --help`, `ccting <command> --help`) and these files:

| Question | File |
|---|---|
| Which commands exist, and their one-line descriptions | `crates/cli-support/src/program_help.rs` |
| How a command line is dispatched, including the unlisted commands | `crates/cli/src/run.rs` |
| Which MCP tools are served | `crates/cli/src/registry/tool_registry.rs` |
| What the server tells an agent at `initialize` | `crates/server-core/src/instructions/server_instructions.rs` |
| Which tools are listed by default | `crates/server-core/src/allowlist/default_mcp_tools.rs` |
| The languages the index recognises | `crates/shared/src/language.rs` |
| Where the index lives and what it is called | `crates/store/src/location/` |

## Plain explanation

Use this when the user asks what Ting is:

Coding agents spend much of their effort finding their way around code: searching text, opening file after file,
and guessing at what calls what. Ting keeps an index of a project's symbols, by name, and of the calls, imports and
inheritance between them, and keeps it current as the code changes. Ask it where something is defined, what calls
it, what it calls, what a change would reach or which test files reach a file, and it answers in one call; `explore`
takes names or a question and returns the matching symbols' source. It ships as one binary, and it only reads: it
never edits code.

The short version:

- One binary, `ccting`.
- One HTTP server per machine, not one per agent: every agent, project and git worktree reaches it over MCP; the
  stdio relay is only for clients that need it.
- One index per project, in the project's `.ccting/` folder.
- An MCP server named `ccting`, whose tools a client shows as `mcp__ccting__explore` and the rest.
- Runs locally. No account, no hosted service.

## Does it help with this task?

| The work | Ting's part |
|---|---|
| Understand how an area works before changing it | `mcp__ccting__explore` returns the source of the matching symbols and what depends on them in one call, with the call path when three or more of the names form a chain |
| Find every caller of a function before changing its signature | `mcp__ccting__callers`, `ccting callers` |
| Judge how far a change reaches | `mcp__ccting__impact`, `ccting impact`; for a diff, `ccting blast --base <ref>` |
| Pick the tests to run for changed files | `ccting affected <files...>` |
| Find code a change added with no callers found | `ccting orphans --base <ref>` |
| Search text but see which symbol each hit sits in | `ccting grep <pattern>` |
| Check whether the index matches the working tree | `ccting checkpoint`, or `fresh: true` on a tool call |
| Edit code, run tests, commit | Not Ting. It reads and reports |
| Search by meaning ("code that handles retries") | Not reliably. It matches names and indexed code words |
| Prove a call graph edge is exact | Not always. Cross-file calls may be bound by name; `ccting suspects` lists them |
| Configs, docs and other files that are not code | Use your own file tools |

If the task is a small edit in a file you already have open, Ting adds little. It earns its place when the
question spans files.

## How it compares

Ting against CodeGraph, from [`docs/SCORECARD.md`](docs/SCORECARD.md). The CodeGraph measured is CodeGraph
1.6.2-sm.12, Codedaptive's own fork of CodeGraph (codedaptive/codegraph, commit `4fdda779`), not the upstream
release; upstream CodeGraph 1.6.7 (colbymchenry/codegraph, commit `1dd70eb2`) is in the 80-session and
small-repository rows. The speed rows are mootx01-ce
([codedaptive/mootx01-ce](https://github.com/codedaptive/mootx01-ce)) at commit `4e076e80`, release builds, two
runs each. Ting was measured at commit `7a685228` for speed, at commit `4ebb4ff4` for
parity and correct answers, as 0.2.0 at commit `2520c263` for the 80-session rows, and as 0.2.0 for the
small-repository row (sharkdp/fd v10.5.2, commit `b2a287b3`).

| | Ting | CodeGraph |
|---|---|---|
| Cold index of mootx01-ce (2,852 files), two runs | 35.1 s, 32.5 s | 57.2 s, 70.3 s |
| Peak memory, the same two runs | 1.89 GB, 1.75 GB | 2.49 GB, 2.28 GB |
| 80 sessions on mootx01-ce, one run each: Node processes, peak memory in all | 0, 4.1 GB | fork 160, 16.1 GB; upstream 1.6.7 240, 17.3 GB |
| 80 sessions: last full answer after the index was built | 51.0 s (slower; being fixed) | fork 11 s |
| Parity: core answers compared on mootx01-ce | 68: 0 differ, 3 known differences (QueueKit's `files` listing, flat, grouped and JSON: a Swift `case a, b` gives Ting its first enum member only), 25 reported but not judged (output text not compared) | (the reference) |
| Definitions found, 12 hand-labelled repos | 76 of 78 | 75 |
| Callers found | 88 of 110 | 81 |
| Callees found | 60 of 77 | 54 |
| Reach entries found | 161 of 225 | 144 |
| Reason named when an answer may be incomplete | 56 of 56 | 0 |
| Labelled edges right where the other is wrong (definitions, callers, callees and reach entries together) | 32 | 3 |

Against upstream CodeGraph 1.6.7, a cold index of sharkdp/fd at v10.5.2 (30 files), 10 alternating runs each,
medians: Ting 0.33 s, 0.31 s of CPU, 98 MB peak; upstream 0.585 s, 0.90 s, 295 MB. On mootx01-ce upstream built its
index faster than Ting (13.7 s against 15.3 s, one run each). The 80-session rows and their caveats are in
[`docs/SCORECARD.md`](docs/SCORECARD.md#processes-at-scale).

## What not to promise

- That a harness is wired before `ccting install` has run for it, or that install replaced an existing `ccting`
  MCP entry: it leaves one it did not write, and says so.
- That Ting's answers equal CodeGraph's in every case. Parity: 68 core answers compared with the CodeGraph fork on mootx01-ce: 0 differ, 3 are known differences and 25 are
  reported but not judged because their output text is not compared; the 3 are the `files` listing of QueueKit in
  its flat, grouped and JSON forms, where a kernel difference gives Ting only the first enum member of a Swift
  `case a, b` (87 symbols in `Job.swift`, the fork 100) ([`docs/SCORECARD.md`](docs/SCORECARD.md#parity)).
- That every call edge is correct. Name-matched edges can be wrong.
- That it builds or runs on a platform you have not tried. Check before you say so.
- That it searches by meaning.
- A speed, memory or process-count figure other than those in [`docs/SCORECARD.md`](docs/SCORECARD.md), with the
  machine and repository it was measured on.
- That the HTTP entry works on Windows in 1.0.0. There the client uses the stdio relay, `ccting serve --mcp`.

## Safety rules

- Do not use `sudo`. Nothing here needs it.
- Do not edit shell startup files or an AI client's configuration without the user's approval.
- **`ccting init --yes` can write git hooks.** Where live file watching is off (`CCTING_NO_WATCH=1`, or WSL with
  the project on a `/mnt/` Windows drive) and the project is a git repository, `--yes` installs a sync block in
  `post-commit`, `post-merge` and `post-checkout`; where live watching runs, the default on macOS and Linux, it
  adds none. Its only other answer declines the offer to index nested repositories the `.gitignore` excludes. Tell
  the user before you pass `--yes` where watching is off, or run `init` without it and relay the question.
- Do not pass `--force` to `init` or `index` to get past the refusal of a home folder or filesystem root.
- Do not run `ccting uninit`: it deletes the project's `.ccting/` folder. Only on the user's request.
- Do not run `ccting daemon --stop` on a machine where other sessions may be using the server, without asking.
- If CodeGraph is installed on the same machine, leave its `codegraph` MCP entry, its `.codegraph/` folders and
  its `CODEGRAPH_*` settings alone. Ting uses none of them apart from two the parsing kernel shares with CodeGraph
  (`CODEGRAPH_VALUE_REFS`, `CODEGRAPH_KERNEL_CCPP_ERROR_EXTRACT`): its state folder is `~/.local/state/ccting`, or
  the absolute path in `CCTING_STATE_DIR`.
- Do not claim the build or the wiring succeeded until you have verified it.

## Flow

### 1. Ask only what you need

1. Which project should be indexed?
2. Which AI client should use it, if any?
3. Is CodeGraph already installed on this machine?

### 2. Install or build

A package is the first way: Homebrew, the curl installer or the Windows installer (README, Get it). Then go to
step 3. To build instead, from a fresh clone, you need a stable Rust toolchain, a C compiler and `git`:

    git clone https://github.com/codedaptive/ting && cd ting
    cargo build --release --locked -p ccting --bin ccting

The result is `target/release/ccting`. A fresh clone of `main` built this way in under 7 minutes.

The build fetches the Moot Kits in `[workspace.dependencies]` of the root `Cargo.toml` from the public
`https://github.com/codedaptive/moot-system` and `https://github.com/codedaptive/moot-memory`, so it needs network
access. If that fetch fails, tell the user; do not rewrite the manifest unless they ask.

### 3. Verify the binary

    ccting --version
    ccting --help

`--version` prints `1.0.0 (<commit>)`, the build's commit in brackets. If `ccting` is not found, the release folder is not on `PATH`; say so and let the user
choose how to add it.

### 4. Index a project

    cd <project>
    ccting init -y .
    ccting status

`status` ends with `Index is up to date` when the index matches the files.

### 5. Try it

    ccting query <name>
    ccting node <name>
    ccting callers <name>
    ccting affected <a source file>

### 6. Wire an MCP client, if the user wants one

One Ting server runs per machine and serves MCP over HTTP on `127.0.0.1`, at the port in
`~/.local/state/ccting/http-port`. The stdio relay, `ccting serve --mcp`, is one process per session that relays to
that server or starts it; it is only for clients that need it.

With the user's approval, `ccting install --target <claude|codex|cursor> --mode mcp` writes the entry for you. On
macOS and Linux it also registers a login service that keeps the server running: on macOS the launchd LaunchAgent
`com.codedaptive.ccting` (`~/Library/LaunchAgents/com.codedaptive.ccting.plist`), on Linux the systemd user unit
`ccting.service`. `ccting uninstall` removes both. The entries it writes, which you can also add by hand:

**Claude Code** (`~/.claude.json`, or the project's `.mcp.json` with `--location local`), HTTP:

    {
      "mcpServers": {
        "ccting": {
          "type": "http",
          "url": "http://127.0.0.1:<port>/mcp",
          "headers": {
            "Ccting-Launch-Dir": "${PWD}",
            "Ccting-Tools": "${CCTING_MCP_TOOLS:-}",
            "Ccting-Session": "${CODETEAM_SESSION:-}"
          }
        }
      }
    }

**Codex** (`~/.codex/config.toml`), HTTP, each header sent with the value of the environment variable it names:

    [mcp_servers.ccting]
    url = "http://127.0.0.1:<port>/mcp"
    env_http_headers = { "Ccting-Launch-Dir" = "PWD", "Ccting-Tools" = "CCTING_MCP_TOOLS", "Ccting-Session" = "CODETEAM_SESSION" }

**Cursor** (`~/.cursor/mcp.json`), the stdio relay, since Cursor's config cannot send the session's launch folder.
Use the same entry for a client that cannot take a URL (Claude Desktop), and for every client on Windows in 1.0.0,
where install writes it and registers no service:

    {
      "mcpServers": {
        "ccting": {
          "command": "<path to ccting>",
          "args": ["serve", "--mcp"]
        }
      }
    }

The server reads `Ccting-Launch-Dir`, `Ccting-Tools` and an optional `"Ccting-Focus": "<dir>,<dir>"`; 1.0.0 does
not read `Ccting-Session`.

Keep the name `ccting`: the tools are then `mcp__ccting__*`, the names agents and hooks expect.
A `codegraph` entry that points at CodeGraph is a separate server; leave it unless the user asks.

Restart the client, then confirm it lists `mcp__ccting__explore`. To verify without a client:

    ccting botlink ping
    ccting botlink call explore --projectPath "$PWD" --query "<name>"

`ping` prints one JSON object with `"ok":true`. It starts the background server if none is running;
`ccting daemon` shows the running server and its HTTP port, and `ccting daemon --stop` stops it.

## Using the tools well

- **Pass `projectPath` on every call.** There is no default project. A call without it is answered
  `missing argument: root path to the code you wish to query`.
- **Start with `explore`.** It is the one tool listed by default. Give it a question or a list of
  symbol and file names; it returns line-numbered source you can edit from. The narrower tools are callable, and
  are listed when `CCTING_MCP_TOOLS` names them.
- **Stay inside the session's repository.** A session answers for the repository it was launched in and that
  repository's git worktrees. For code elsewhere, use your own file tools.
- **Ask for freshness when it matters.** `fresh: true` waits, within a bound, until the index matches the working
  tree. A response that begins with a notice about files edited since the last sync names the files to read
  directly.
- **Let the server build a missing index.** When an answer says an index is being built, use your own tools for
  that code and retry later.
- **No MCP connection?** `ccting botlink call <tool> --projectPath <path> --<key> <value>` runs one call and
  prints one JSON value. Exit 0 is a result, 2 a tool error, 1 a transport failure, 64 bad arguments.

## Explain what changed

After a successful setup, tell the user:

- where the binary is;
- that the project now has a `.ccting/` folder, which git ignores, and that `ccting uninit` removes it;
  Ting never reads or writes a `.codegraph/` folder, which belongs to CodeGraph;
- whether git hooks were installed, and in which repository;
- which client configuration you changed, if any;
- whether install registered a login service, and its name and file: on macOS the LaunchAgent
  `com.codedaptive.ccting` (`~/Library/LaunchAgents/com.codedaptive.ccting.plist`), on Linux the systemd user unit
  `ccting.service`; `ccting uninstall` removes it;
- that a background server may be running (`ccting daemon` shows it and its HTTP port), and where its state folder
  is.

## Troubleshooting

| What you see | What to do |
|---|---|
| `ccting: command not found` (exit 127, from the shell) | Put `~/.local/bin` (curl), `%LOCALAPPDATA%\ccting\bin` (Windows) or `target/release/` on `PATH`, and open a new terminal |
| `✗ Ting not initialized in <folder>` (exit 1) | `ccting init -y .` in the project, or pass `-p <project>` |
| `Refusing to initialize in / ...` (exit 1) | Run `init` inside one project, not the root or the home folder |
| `error: unknown command` or `error: missing required argument` (exit 1) | `ccting --help`, `ccting help <command>` |
| `ccting cycles` exits 1 | That is its answer: it found files that import each other in a circle |
| `May be missing edges: N files not in the index` | The answer stands; N counts source files Ting tried and failed to index (a parse failure, a file over the size limit, a programming language Ting does not parse). A file Ting parses counts whatever its kind, YAML included; documents, data Ting does not parse and ignored paths are never counted |
| `missing argument: root path to the code you wish to query` | Add `projectPath` to the tool call |
| `ccting checkpoint` exits 3 (`fresh=no`) | The index is behind the working tree. Run `ccting sync`, or `ccting checkpoint --fresh` |
| Indexing is blocked by a lock left by a dead process | `ccting unlock` |
| `No Ting server running.` from `ccting daemon` | Where install registered the login service, it keeps the server running: check that service. Otherwise nothing is wrong: the next `serve --mcp` session or `botlink` call starts one |
| `--help` is an unknown option for `grep`, `blast`, `orphans`, `daemon` or `botlink` | Their options are in the README |
| A document and the code disagree | Trust the code, and tell the user which you used |

## Completion checklist

Before you say Ting is set up:

- `ccting --version` ran and printed a version.
- `ccting status` ran in the project and reported an index.
- One question (`query`, `callers` or an `explore` call) returned an answer from the project's own code.
- Any client configuration was changed only where the user agreed.
- The user knows about `.ccting/`, any git hooks, and the background server.
- The user has heard that this is version 1.0.0, licensed MIT.

## Origin

Ting began as a Rust rewrite of CodeGraph (https://github.com/colbymchenry/codegraph), checked against it answer
for answer. It shares neither CodeGraph's name, its tool names nor its index folder, so both install side by side.
