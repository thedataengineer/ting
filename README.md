<img src="docs/assets/ting-hero.png" alt="Code Chi Ting. Find the callers." width="100%">

<div align="center">

# Code Chi Ting

### Callers, callees, impact and a symbol's source, in one call.

[code-chi.ai/ting](https://code-chi.ai/ting) · [First run](#first-run) · [What it touches](#what-it-needs-and-what-it-touches) · [Get it](#get-it) · [Commands](#commands) · [For agents](#for-agents) · [Contribute](#contribute)

</div>

Coding agents spend much of their effort finding their way around code: searching text, opening file after file,
and guessing at what calls what. Code Chi Ting indexes a project's symbols by name, with the calls, imports and
inheritance between them, and keeps that index current as the code changes. Ask it what calls a function, what the
function calls, what a change to it would reach, or for a symbol's source. Or give `explore` a few names or a
question: it answers in one call with the source of the matching symbols, what depends on them and, when the names
you gave form a call chain of three or more, the call path between them. It matches names and indexed code words, not meaning.

## First run

With Homebrew on macOS or Linux (the other installers are under [Get it](#get-it)), on a copy of
[sharkdp/fd](https://github.com/sharkdp/fd) at v10.5.2, the repository the scorecard times:

```bash
brew install codedaptive/codechi/ccting
git clone --depth 1 --branch v10.5.2 https://github.com/sharkdp/fd && cd fd
ccting init -y .                                          # build the index into .ccting/
ccting explore "run build_patterns build_regex_matcher"   # how does run reach build_regex_matcher?
```

Ting 0.2.0, one run with no Ting server running yet; the path is shown as `/Users/you/fd`.
`init` starts the one Ting server, which builds the index and keeps its state in `~/.local/state/ccting`. `-y`
answers init's questions without asking (see [The index](#the-index)); on macOS or Linux, where live file watching
runs, it writes nothing in the project outside `.ccting/`:

```text
$ ccting init -y .
┌  Initializing Ting
│
◆  Initialized in /Users/you/fd
│
Scanning files...
Parsing code...
Resolving refs...
Linking dynamic dispatch...
│
◆  Indexed 30 files
│
●  715 nodes, 2,401 edges in 3.5s
│
└  Done

$ ccting explore "run build_patterns build_regex_matcher"
**Flow (call path among the symbols you queried)**

1. run (src/main.rs:83)
   ↓ calls [name only]
2. build_patterns (src/patterns.rs:73)
   ↓ calls
3. build_regex_matcher (src/patterns.rs:145)

> Full source for these symbols is below — the call flow among them, followed by their bodies.
**Exploration: run build_patterns build_regex_matcher**

Found 44 symbols across 4 files.

**Blast radius — what depends on these (update/verify before editing)**

- `build_patterns` (src/patterns.rs:73) — 3 callers in `src/patterns.rs`, `src/main.rs`; no tests found within 3 caller hops
- `build_regex_matcher` (src/patterns.rs:145) — 1 caller in `src/patterns.rs`; no tests found within 3 caller hops
- `patterns_match_strings_with_leading_dots` (src/patterns.rs:104) — 2 callers in `src/main.rs`; no tests found within 3 caller hops
- `Patterns` (src/patterns.rs:14) — 5 callers in `src/walk.rs`, `src/patterns.rs`; no tests found within 3 caller hops

**Source Code**
```

The answer goes on with the line-numbered source of `src/patterns.rs`, `src/main.rs`, `src/walk.rs` and
`src/filter/owner.rs`, 353 lines in all, and ends with `Index: b2a287b3993768e0ec52f0852916917f23fb2a38 write 1`:
fd's commit and the index write it was read from. `[name only]` marks an edge bound by name alone (`ccting suspects`
lists them). The 3.5 s is that one run; the scorecard's 10 timed cold runs of the same repository have a median of
0.33 s ([scorecard](docs/SCORECARD.md#processes-at-scale)).

To remove Ting again:

```bash
ccting uninit -f .       # delete this project's .ccting/
ccting uninstall         # only if you ran `ccting install`: removes exactly what it placed
ccting daemon --stop     # stop the server
brew uninstall ccting
```

Then delete the server's state folder, `~/.local/state/ccting`; nothing else removes it. The other installers'
removal commands are under [Remove it](#remove-it).

**Measure it on your own repository:** give your agent [the test recipe](https://code-chi.ai/try). It works in a scratch clone, never pushes, and reports measured bytes and time against the plain tools.

## What it needs and what it touches

- **Platforms:** macOS | Linux | Windows. Release builds: macOS (arm64 and x86_64), Linux (x86_64 and arm64)
  and Windows (x64 and arm64). Windows has no login service in 1.0.0, so MCP clients there use the stdio relay.
- **Tools it requires.** At run time, `git` for a project in a git repository, and nothing else: no Node, no other
  runtime. On macOS it also runs the system's `ps`, `/usr/bin/vm_stat` and `/bin/cp`. The curl and Windows installers check
  a minisign signature: they use `minisign` from your `PATH` and otherwise download a pinned copy for that run, and
  they stop if that fails. A build from source needs a stable Rust toolchain, a C compiler, `git` and network access.
- **Files and folders it writes.**
  - `<project>/.ccting/`: the index (`ccting.db` and its search databases) and a `.gitignore` that keeps the folder
    out of git.
  - The server's state folder, `~/.local/state/ccting` (`$XDG_STATE_HOME/ccting` when that is set, or the absolute
    path in `CCTING_STATE_DIR`). When that folder's path is too long for a Unix socket, the socket goes in the
    system temp folder as `ccting-server-<hash>.sock`.
  - Git hooks, only where live file watching is off (`CCTING_NO_WATCH=1`, or WSL with the project on a `/mnt/`
    Windows drive): `ccting init` then offers to add a sync block to `post-commit`, `post-merge` and
    `post-checkout`, and `init -y` adds it without asking.
  - `ccting install`, only when you run it: `~/.local/bin/ccting` (not for a binary under `/opt/homebrew`, `/usr/local` or `/home/linuxbrew/.linuxbrew`), a skill file and an
    MCP entry for each agent harness you pick (listed under [Wire it into your agents](#wire-it-into-your-agents)),
    and on macOS or Linux a login service: `~/Library/LaunchAgents/com.codedaptive.ccting.plist` or
    `~/.config/systemd/user/ccting.service`.
  - The installers: Homebrew's own prefix; the curl installer `~/.ccting/bin/ccting` and a link in `~/.local/bin`;
    the Windows installer `%LOCALAPPDATA%\ccting\bin` and your user `PATH`.
- **Network use.** The server listens on this machine only: a Unix socket in its state folder, readable by its owner
  only, and MCP over HTTP on `127.0.0.1` at the port in `<state>/http-port`. It refuses a request whose `Host` or
  `Origin` names another host. Ting makes no network call: it has no HTTP client and no telemetry, and the git
  commands it runs read the local repository. The installers download from GitHub.
- **Local records it keeps,** all in the state folder: the server's `server.pid`, `server.log` and `http-port`; the
  index builder's `builder.pid`, `builder.log` and build queue (`ccting-builder-queue.db`); the projects the server
  knows (`projects/`); a record of each daily maintenance window (`maintenance.jsonl`); and install's record of what
  it placed (`install.json`), which `ccting uninstall` reads. The details are in [`SECURITY.md`](SECURITY.md).

## Why try it

Every figure is from [`docs/SCORECARD.md`](docs/SCORECARD.md), and each names what it compares. Two CodeGraphs
appear: **the fork**, CodeGraph 1.6.2-sm.12, Codedaptive's own fork (codedaptive/codegraph, commit `4fdda779`), and
**upstream** CodeGraph 1.6.7 (colbymchenry/codegraph, commit `1dd70eb2`). The main repository is mootx01-ce
([codedaptive/mootx01-ce](https://github.com/codedaptive/mootx01-ce)) at commit `4e076e80`. Each bullet names the
Ting commit it was measured at ([the commits](docs/SCORECARD.md#the-commit)).

- **Cold index of mootx01-ce against the fork** (2,852 files; Ting at commit `7a685228`), release builds, default
  settings, two runs each, back to back on the same clone: Ting 35.1 s and 32.5 s, the fork
  57.2 s and 70.3 s. Peak memory: Ting 1.89 GB and 1.75 GB, the fork 2.49 GB and 2.28 GB
  ([speed](docs/SCORECARD.md#speed)).
- **Parity with the fork** (Ting at commit `4ebb4ff4`). Of 68 core answers compared on mootx01-ce (where a name is
  defined, what calls it, what it calls, what a change reaches), 0 differ, 3 are known differences and 25 are
  reported but not judged because their output text is not compared; the 3 are the `files` listing of QueueKit in
  its flat, grouped and JSON forms, where a kernel difference gives Ting only the first enum member of a Swift
  `case a, b` (87 symbols in `Job.swift`, the fork 100) ([parity](docs/SCORECARD.md#parity)).
- **Correct answers on hard code, against the fork** (Ting at commit `4ebb4ff4`). On 12 example repos of ambiguous
  names, dynamic dispatch, generated code and incomplete checkouts, labelled by hand before either tool ran: Ting
  finds 88 of 110 callers, 60 of 77 callees and 161 of 225 reach entries; the fork finds 81, 54 and 144. Counting
  definitions, callers, callees and reach entries together, 32 labelled edges are right in Ting and wrong in the
  fork, and 3 the other way round ([correct answers](docs/SCORECARD.md#correct-answers)).
- **It says when an answer may be incomplete, and why.** In those repos Ting names the reason in 56 of 56 cases;
  the fork in 0.
- **One server per machine, not one per agent.** Every agent, project and git worktree talks to one Ting server, and
  a new worktree gets its index copied from a sibling. 80 sessions on mootx01-ce, one run each,
  Ting 0.2.0 measured at commit `2520c263`: Ting peaked at 4.1 GB of memory in all with no Node process, the fork at
  16.1 GB with 160 Node processes, and upstream CodeGraph 1.6.7 at 17.3 GB with 240. Once the index was built,
  Ting answered those 80 more slowly than either (its last answer 51 s after its build ended, the fork's 11 s), and
  upstream built that index faster (13.7 s against 15.3 s) ([processes at scale](docs/SCORECARD.md#processes-at-scale)).
- **Against upstream CodeGraph 1.6.7 on a small repo.** sharkdp/fd at v10.5.2 (commit `b2a287b3`, 30 files), Ting
  0.2.0, 10 alternating cold runs each, medians: Ting 0.33 s against 0.585 s, with 0.31 s of CPU against 0.90 s and
  a peak of 98 MB of memory against 295 MB.
- **One native program.** No Node, no runtime to install. The same answers come as MCP tools
  (`mcp__ccting__*`) for agents and as commands (`ccting callers`, `ccting impact`, `ccting affected`) for people
  and scripts, in a terminal or as JSON.

Ting is one of the six [Code Chi](https://code-chi.ai) tools for teams of coding agents
([How it fits Code Chi](#how-it-fits-code-chi)).

## Get it

### Homebrew (macOS and Linux)

```bash
brew install codedaptive/codechi/ccting
```

Homebrew checks the download against the SHA-256 the formula pins.

### curl (macOS and Linux)

```bash
curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh | sh
```

The script picks the build for your OS and architecture, checks its SHA-256 sum and the minisign signature on
`checksums.txt` (it uses `minisign` from your `PATH`, or downloads a pinned minisign 0.12 and checks its SHA-256 when none is installed, for that run only), and on macOS checks the Developer ID signature. It installs to
`~/.ccting/bin` and links `ccting` into `~/.local/bin`, prints the installed version, and tells you how to put
`~/.local/bin` on your `PATH` if it is not there.

| Variable | Effect |
|---|---|
| `CCTING_VERSION` | Release tag to install, for example `v1.0.0` (default: the latest release) |
| `CCTING_INSTALL_DIR` | Where the binary goes (default `~/.ccting/bin`) |
| `CCTING_BIN_DIR` | Where the link goes (default `~/.local/bin`) |

Run the same command again to upgrade.

### Windows

Download the script, read it, then run it; do not pipe it into the shell. `-ExecutionPolicy Bypass` applies to this
one run only.

```powershell
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
irm https://raw.githubusercontent.com/codedaptive/ting/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

It verifies `checksums.txt` and its minisign signature (fetching a pinned minisign 0.12 for the run if none is on
`PATH`), installs into `%LOCALAPPDATA%\ccting\bin` and adds that folder to your
user `PATH`. Or take the zip by hand: `ccting-v1.0.0-windows-x64.zip` (or `-arm64`) from the
[releases page](https://github.com/codedaptive/ting/releases) holds `ccting.exe`; check it as below and put it on
your `PATH`.

### Check a download by hand

Every release on the [releases page](https://github.com/codedaptive/ting/releases) has builds for macOS and Linux
(arm64 and x86_64, `.tar.gz`) and Windows (arm64 and x64, `.zip`), with `checksums.txt` and its minisign signature
`checksums.txt.minisig`. In the folder you downloaded them to:

```bash
minisign -Vm checksums.txt -P RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
shasum -a 256 -c checksums.txt --ignore-missing   # Linux: sha256sum -c checksums.txt --ignore-missing
```

The key is also in [`distribution/minisign.pub`](distribution/minisign.pub). Each release also carries SLSA
provenance, `ccting.intoto.jsonl`, covering every archive in `checksums.txt`.

### Remove it

In each project, `ccting uninit -f .` deletes its `.ccting/` folder. Then `ccting uninstall`, which removes exactly
what `ccting install` placed, the login service included, if you ran it; then `ccting daemon --stop`. Then:

| Installed with | Remove with |
|---|---|
| Homebrew | `brew uninstall ccting` |
| curl | `curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh \| sh -s -- --uninstall` |
| Windows script | `powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall` |

Last, delete the server's state folder (`~/.local/state/ccting`, or the one `CCTING_STATE_DIR` names) by hand.

## More questions

In any git repository you have checked out:

```bash
ccting init -y .              # build the index into .ccting/
ccting status                 # what it holds; ends with "Index is up to date"
ccting query <word>           # symbols whose names match
ccting node <function>        # one symbol's source, with what calls it
ccting callers <function>     # every caller, with file and line
ccting callees <function>     # what it calls
ccting impact <function>      # what changing it would reach
ccting affected <file>        # the test files that reach a changed file
ccting explore <names or a question>   # the matching symbols' source and what depends on them
```

On the same fd v10.5.2 index as the [first run](#first-run):

```text
$ ccting callers build_regex_matcher
Callers of "build_regex_matcher" (1):

function build_regex_matcher (rust) — src/patterns.rs:145
function    build_patterns
  src/patterns.rs:99
```

Every answer ends with `Index:`, the commit and index write it was read from. Before it, a `callers`, `impact`,
`orphans` or `affected` answer, and a `references`, `reachable` or `orphaned-by` answer, says `Complete.` or
`May be missing edges:` with each reason and its count, so you know when to check further. One reason is
`files not in the index`: source files Ting tried to index and could not, such as a file that failed to parse, one
over the size limit, or a script in a programming language Ting does not parse. Files that hold no code (README,
LICENSE, `Cargo.toml`, JSON and other data, config and prose files Ting does not parse) and paths the repository
ignores are never counted, and never make an answer incomplete (rule 46 of the
[server spec](docs/SPEC-ting-server.md)).

To give the same answers to an AI agent, see [Wire it into your agents](#wire-it-into-your-agents).

## When it fails

| What you see | Exit | Do this |
|---|---|---|
| `ccting: command not found` | 127, from your shell | Put `~/.local/bin` (curl), `%LOCALAPPDATA%\ccting\bin` (Windows) or your build's `target/release/` on your `PATH`, and open a new terminal |
| `✗ Ting not initialized in <folder>` | 1 | `ccting init -y .` in the project, or pass `-p <project>` |
| `Refusing to initialize in / — it looks like the filesystem root.` (or your home folder) | 1 | Run `init` inside one project; `--force` if you mean it |
| `error: unknown command '<word>'` or `error: missing required argument '<name>'` | 1 | `ccting --help`, or `ccting help <command>` |
| `ccting checkpoint` prints `fresh=no` | 3 | The index is behind your files: `ccting sync`, or `ccting checkpoint --fresh` |
| `ccting cycles` lists groups of files | 1 | That is its answer: those files import each other in a circle |

`ccting status` in a folder with no index says `Not initialized` and `Run "ccting init" to initialize`, and exits 0.
If indexing reports a lock left by a process that died, `ccting unlock` removes it.

## Contribute

A fresh clone builds with plain cargo. You need a stable Rust toolchain, a C compiler (the vendored grammars are
C), `git` and network access: cargo fetches Moot's PersistenceKit, QueueKit and CorpusKit and `ccvcslib` from their
public GitHub repositories by tag.

```bash
git clone https://github.com/codedaptive/ting
cd ting
cargo build --release --locked -p ccting --bin ccting    # the binary is target/release/ccting
cargo test --locked -p name-segments                     # one crate's tests
```

When this line was written (0.2.0, commit `ee33ab3d0`), a fresh clone of `main` built this way in 6 min 53 s, and
`name-segments` passed its 7 tests. Every crate is a folder under `crates/` with its own tests; `cargo test -p <crate>` runs them.

To send a change: open an issue saying what you saw, then a pull request with the tests that prove the fix.
[`CONTRIBUTING.md`](CONTRIBUTING.md) says where a fix belongs, how the code is written and the `make` targets the
maintainers use. Wrong answers are the most useful report: the command, what Ting said, what you expected, and the
smallest code that shows it.

## Who it is for

- **Coding agents.** An agent that speaks MCP connects to the one server, over HTTP or through the stdio relay
  (see [MCP](#mcp)), and asks `explore` (`mcp__ccting__explore`) for the source of the symbols a task touches and
  the call path among them when three or more form a call chain. An agent that cannot hold an MCP
  connection runs `ccting botlink`, one process per question.
- **People working beside agents.** Every answer is also a command: `ccting callers`, `ccting impact`,
  `ccting affected` and the rest print the same facts in a terminal or as JSON for a script.
- **Teams that run many working copies of one repository.** A git worktree with no index gets one copied from an
  indexed worktree of the same repository on its first call, so each agent's checkout answers for its own files.

## What it is not

- **Not a writer.** Ting reads and reports. It never changes your code and never commits, stages, checks out or
  moves a ref. Inside a project it writes only its own `.ccting/` folder, with three exceptions you choose:
  `ccting init` can add a sync block to the repository's git hooks (see [The index](#the-index)), its offer to index
  nested repositories your `.gitignore` excludes adds them to the project's `ccting.json` when you accept, and
  `ccting install --location local` writes Claude Code's skill file and MCP entry into the project.
- **Not a compiler, linter or test runner.** It reports structure. Whether the code is correct is still the job
  of your compiler, tests and linter.
- **Not semantic search.** `explore` and `query` match names and indexed code words, not meaning.
- **Not a hosted service.** Everything runs on your machine. The server listens on a local Unix socket and, for MCP over HTTP, on
  `127.0.0.1` only, never on another interface. Neither has access control beyond the repository a session was
  launched in ([`SECURITY.md`](SECURITY.md)).
- **Not all of CodeGraph.** Ting has no web UI, and no `telemetry` or `upgrade` command.

Calls across files are resolved by name where nothing better is known, so an ambiguous call can be bound to the
wrong definition. `ccting suspects` lists the edges bound that way.

## Wire it into your agents

`ccting install` sets Ting up for your user, without root: it writes a skill file, an MCP entry or both for the
agent harnesses it finds (Claude, Codex, Cursor). A binary under `/opt/homebrew` or `/usr/local` (Homebrew on macOS) or
`/home/linuxbrew/.linuxbrew` (Homebrew on Linux) stays where it is. One anywhere else is copied to `~/.local/bin/ccting`, unless a file install did not place is
already there, such as the curl installer's link; then install uses the binary where it is and says so.
`--no-place` always leaves it. The full contract is
[`docs/SPEC-install-2026-11-18.md`](docs/SPEC-install-2026-11-18.md).

```bash
ccting install -y   # -y takes every default; from a build: target/release/ccting install -y
```

| Command or option | What it does |
|---|---|
| `ccting install` | Copies the binary to `~/.local/bin/ccting` and offers to wire the agent harnesses it finds |
| `--target <list>` | The harnesses to wire (`claude`, `codex`, `cursor`) instead of the interactive picker |
| `--mode skill\|mcp\|both` | Write Ting's skill file, wire its MCP server, or both |
| `--location local` | Write the skill file into this project instead of the home folder (Claude) |
| `-y` | No prompts: every detected harness, mode both. A run with no terminal does the same |
| `--no-place` | Use the binary where it is instead of copying it; implied when it runs from `/opt/homebrew`, `/usr/local` or `/home/linuxbrew/.linuxbrew` |
| `ccting uninstall` | Remove exactly what install placed, and nothing else; it asks nothing |

What install writes for each harness (the entries are under [MCP](#mcp)):

| Harness | Skill file | MCP entry | Entry form |
|---|---|---|---|
| Claude Code | `~/.claude/skills/ccting/SKILL.md` (`--location local`: the project's `.claude/skills/ccting/SKILL.md`) | `~/.claude.json` (`--location local`: the project's `.mcp.json`) | HTTP |
| Codex | `~/.agents/skills/ccting/SKILL.md` | `~/.codex/config.toml` | HTTP |
| Cursor | `~/.cursor/skills/ccting/SKILL.md` | `~/.cursor/mcp.json` | stdio relay |

On Windows every entry is the stdio relay, and no login service is registered.

Install never overwrites what it did not write. Ting's MCP entry is named `ccting`; a `codegraph` entry belongs to
CodeGraph, and install leaves it alone. It records each thing it placed
in its state folder, `~/.local/state/ccting` (`$XDG_STATE_HOME` is followed when set), and `uninstall` removes what that record names. It never touches a
project's index or the server's state.

The program is `ccting`, its one name, and Ting writes `ccting` in every command line it prints or installs.

## Languages

The index recognises TypeScript, JavaScript, TSX, JSX, ArkTS, Python, Go, Rust, Java, C, C++, C#, Razor, PHP,
Ruby, Swift, Kotlin, Dart, Svelte, Vue, Astro, Liquid, Pascal, Scala, Lua, Luau, Objective-C, R, Solidity, Nix,
YAML, Twig, XML, `.properties` files, CFML (with CFScript and CFQuery), COBOL, VB.NET, Erlang and Terraform. The
list is CodeGraph's (`crates/shared/src/language.rs`).

## Commands

`ccting --help` lists them. `ccting help <command>` or `ccting <command> --help` prints a command's options,
except for `grep`, `blast`, `orphans`, `daemon` and `botlink`, which do not answer `--help` yet; their
options are given below. Commands that take `-p, --path <path>` look for the index at that project instead of the
working directory. Most accept `-j, --json`.

### Build and maintain the index

| Command | What it does |
|---|---|
| `ccting init [path]` | Create `.ccting/` and build the first index. `-y, --yes` no prompts; `-f, --force` allow a home folder or root; `-v, --verbose` |
| `ccting index [path]` | Rebuild the whole index from scratch. `-q, --quiet`, `-v, --verbose`, `-f, --force` |
| `ccting sync [path]` | Bring the index up to date with the files changed since the last index. `-q, --quiet` |
| `ccting status [path]` | Files, symbols and edges in the index, and whether it is up to date |
| `ccting checkpoint [path]` | The git state the index reflects (HEAD, a hash of uncommitted changes, files pending). Exit 0 when fresh, 3 when not. `--fresh` syncs first, then reports |
| `ccting unlock [path]` | Remove a stale lock file that is blocking indexing |
| `ccting uninit [path]` | Delete the project's `.ccting/` folder. `-f, --force` skips the confirmation |

### Ask about the code

| Command | What it answers |
|---|---|
| `ccting explore <query...>` | The source of the matching symbols, what depends on them and, when three or more of the names form a call chain, the path among them, in one answer. Takes a question or a list of names. `--max-files <number>` |
| `ccting context <task...>` | Context for a task: relevant symbols, relationships and code. `-f, --format markdown\|json`, `-n, --max-nodes <number>`, `--no-code` |
| `ccting query <search>` | Symbols by name. `-l, --limit <number>`, `-k, --kind <kind>` |
| `ccting node [name]` | One symbol's source with its callers and callees; with `-f, --file <file>`, a file with line numbers and what depends on it (`--offset`, `--limit`, `--symbols-only`) |
| `ccting callers <symbol>` | What calls it. `-f, --file <path>` narrows to one definition; `-l, --limit <number>` |
| `ccting callees <symbol>` | What it calls. Same options as `callers` |
| `ccting impact <symbol>` | What is affected by changing it. `-d, --depth <number>` |
| `ccting implementations <symbol>` | The types that implement or extend a trait, interface or class. `-d, --depth <number>` (1 to 6) |
| `ccting affected [files...]` | The test files that changed files reach. `--stdin` reads the file list from stdin; `-f, --filter <glob>` says which files count as tests; `-d, --depth <number>`; `-q, --quiet` prints paths only |
| `ccting files` | The project's files, from the index. `--filter <dir>`, `--pattern <glob>`, `--format tree\|flat\|grouped`, `--max-depth <number>`, `--no-metadata` |
| `ccting cycles [path]` | Circular imports between files. Exits 1 when there are any |

### Ask about a change

| Command | What it answers |
|---|---|
| `ccting grep <pattern>` | Text matches in every indexed file, grouped under the symbol that encloses each and ranked by incoming edges. `--in <path>`, `--fixed`, `-i, --ignore-case`, `--strict`, `--json` |
| `ccting blast` | The symbols and files that depend on the lines changed since a base ref, grouped by directory. `-b, --base <ref>`, `-d, --depth <number>`, `-f, --format <format>`, `--strict` |
| `ccting orphans` | The symbols added since the merge base of a base ref and HEAD with no callers found. `-b, --base <ref>` (required), `--json` |
| `ccting suspects` | List call edges the resolver bound by name only (std-collision (Rust and Swift), missing-import, several-definitions, low-confidence). Edge confidence is a ranking of how the edge was bound, not a probability. `-l, --limit <n\|all>`, `-e, --edges <n>`, `--json` |

### Answers for editing tools

These answer what Code Chi Xiu, the editing tool, needs before it changes code; an agent can use them directly too.
Each takes `-p, --path <path>` and `--json`; the JSON is the contract (`docs/SPEC-ting-server.md`,
"Answers for Xiu"), and the text form prints the same facts as lines. A symbol is an id,
`<path>::<qualified name>` as answers give it (`src/app.rs::Server::start`), or a name; a name that matches several
symbols answers with the candidates. Every file an answer names carries the SHA-256 of its bytes on disk, and
`stale: true` when the index is behind the disk. Each is also an MCP tool, the command with `_` for
`-` (`symbols_in`).

| Command | What it answers |
|---|---|
| `ccting symbol <symbol>` | One symbol's source, with its lines, byte range and kind |
| `ccting symbols-in <file>` | Every symbol in a file, with its lines |
| `ccting parse-check <file>` | Whether the content on stdin parses as that file's language, with each error's line and column. Writes nothing |
| `ccting changed <paths...>` | Tells Ting these files changed on disk; it re-reads them before its next answer about them |
| `ccting references <symbol>` | Every place the symbol is named (definition, use, import or test name), each marked verified or matched by name only |
| `ccting reachable <symbol>` | What reaches the symbol (calls, references, tests), and whether a caller is outside the repository |
| `ccting orphaned-by <symbols...>` | Which further symbols nothing would reach once these are deleted |
| `ccting module-path <file> <language>` | How other files name that file's items (`crate::a::b` in Rust, `pkg.mod` in Python) |
| `ccting imports <file>` | Each import in the file: its line, text, the names it brings in and where from |
| `ccting inline-check <symbol>` | Whether a function can be inlined: its one-statement body and parameters, or the reason not, with its call sites |

`module-path`, `imports` and `inline-check` answer for Rust and Python; for any other language they say it is not
supported yet.

### The server and the rest

| Command | What it does |
|---|---|
| `ccting daemon` | Show the running server: pid, version, uptime, socket, HTTP port and state folder. `--stop` stops it. Also `ccting daemons` |
| `ccting project list\|seed\|register\|pin\|unpin\|remove` | The projects the server knows. `seed <path>` gives a worktree an index now, copied from a sibling; `register <folder>` registers a folder over a base; a pinned project stays open instead of closing when idle; `remove` unregisters one and deletes nothing |
| `ccting version` | Print the version. Also `-V`, `--version` |
| `ccting help [command]` | Help |

The global options `--color` and `--no-color` force or disable ANSI colours; `NO_COLOR` is honoured.

## For agents

### MCP

**One HTTP server per machine.** One Ting server serves every client, project and worktree on the machine. A
client reaches it with MCP over HTTP on `127.0.0.1`, at the port recorded in `~/.local/state/ccting/http-port`;
`ccting daemon` shows the server and its URL. On macOS and Linux, `ccting install` registers a login service that
keeps the server running: the launchd LaunchAgent `com.codedaptive.ccting`, or the systemd user unit
`ccting.service`.

**The stdio relay only where a client needs it.** `ccting serve --mcp` is one process per session that relays to the
same server, or starts it when none is running. Install uses it for Cursor, whose config cannot send the session's
launch folder, and for every client on Windows in 1.0.0. Use it by hand for a client that cannot take a URL, such as
Claude Desktop.

`ccting install --target <client> --mode mcp` writes the entry for each client, under the name `ccting`:

**Claude Code** (`~/.claude.json`, or the project's `.mcp.json` with `--location local`):

```json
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
```

**Codex** (`~/.codex/config.toml`), each header sent with the value of the environment variable it names:

```toml
[mcp_servers.ccting]
url = "http://127.0.0.1:<port>/mcp"
env_http_headers = { "Ccting-Launch-Dir" = "PWD", "Ccting-Tools" = "CCTING_MCP_TOOLS", "Ccting-Session" = "CODETEAM_SESSION" }
```

**Cursor** (`~/.cursor/mcp.json`), and by hand any client that cannot take a URL, and every client on Windows:

```json
{
  "mcpServers": {
    "ccting": {
      "command": "<path to ccting>",
      "args": ["serve", "--mcp"]
    }
  }
}
```

The server reads `Ccting-Launch-Dir` (the folder the session was launched in), `Ccting-Tools` (the tools to list)
and an optional `Ccting-Focus: <dir>,<dir>`. The 1.0.0 server does not read `Ccting-Session`.

The tools are `explore`, `search`, `callers`, `callees`, `impact`, `node`, `status`, `files`, `grep`, `blast`,
`orphans` and `suspects`, and the [answers for editing tools](#answers-for-editing-tools); a client shows them as
`mcp__ccting__explore` and so on.

- **One tool is listed by default.** `tools/list` shows `explore` alone; the others can be called but
  are not listed. Set `CCTING_MCP_TOOLS` to a comma list (`explore,callers,impact`) to list and allow exactly
  those.
- **Every call needs `projectPath`,** the root of the code to query. A call without it is answered
  `missing argument: root path to the code you wish to query`.
- **A session answers for one repository:** the one it was launched in, and that repository's git worktrees. A
  path outside them gets guidance, not results. `-p, --path <path>` sets the launch directory.
- **Focus** (`--focus <dir>` on `serve --mcp`, repeatable; over HTTP the `Ccting-Focus` header) narrows `search`
  and `explore` to those directories; pass `scope: "repo"` on a call to search the whole repository. `callers` and
  `impact` always cover the whole repository and list results outside the focus separately.
- **`fresh: true`** on any tool waits, within a bound, until the index matches the working tree before answering.
- **`CCTING_NO_DAEMON` changes nothing.** A session or command that finds it set writes one line on stderr saying it
  is ignored (the prompt hook and botlink write none), and still goes through the one server.

### botLink

For an agent that cannot hold an MCP connection, `ccting botlink` runs one MCP operation per process against the
server on this machine and prints exactly one JSON value:

```bash
ccting botlink ping
ccting botlink list
ccting botlink call explore --projectPath "$PWD" --query "greet"
ccting botlink rpc '<json-rpc frame>'
```

`call` takes its arguments as `--<key> <value>` pairs, as one JSON object, or with `--args '<json object>'`. `rpc`
reads its frame from stdin when none is given. `--socket <path>` names the server's Unix socket; only a local
socket is accepted. Exit codes: 0 for a result, 2 when the tool answered with an error, 1 for a transport or
server failure, 64 for bad arguments. A link named `ccting-botLink` to the binary runs `botlink` directly.

### Hooks for Claude Code

Two commands are meant to be run by a harness, not typed: `ccting worktree-hook`, a `PreToolUse` hook for the
`mcp__ccting__*` tools, and `ccting prompt-hook`, a `UserPromptSubmit` hook that adds code context to prompts about
code structure. Nothing installs them for you today.

## The index

- **Where.** `<project>/.ccting/`. The main file is `ccting.db`, with its search files beside it. The folder
  carries its own `.gitignore`, so git leaves it out. Storage is built on Moot's PersistenceKit, over SQLite.
- **Beside CodeGraph.** Ting's index format is its own, and Ting never reads, writes or removes CodeGraph's
  `.codegraph/` folder, so both tools can index the same project.
- **Staying current.** While the server has a project open, a background builder watches its files and syncs
  the index as they change. From the command line, `ccting sync` brings it up to date, and
  `ccting checkpoint --fresh` syncs and then reports.
- **What `init` asks, and what `-y` answers.** `init` asks at most two questions, and `-y` (`--yes`) answers
  both without a prompt:
  - **Git hooks.** Only where live file watching is off (`CCTING_NO_WATCH=1` is set, or WSL with the project on a
    `/mnt/` Windows drive) and the project is in a git repository without them: `init` offers to add a sync block
    to the repository's `post-commit`, `post-merge` and `post-checkout` hooks, so the index refreshes after a
    commit, pull or checkout. `-y` adds them. Existing hook content is kept, and a hook that is not a shell script
    is left alone. Where live watching runs, the default on macOS and Linux, there is no question and no hook.
  - **Nested repositories your `.gitignore` excludes.** Only when the first build found no symbols and the
    project holds such repositories: `init` offers to add them to the project's `ccting.json` and index them.
    `-y` declines, and prints the `includeIgnored` line to add by hand.

  `-y` changes nothing else: `init` refuses a home folder or the filesystem root with or without it (`--force`
  allows them).
- **Worktrees.** A git worktree with no index gets one on its first call: copied from an indexed worktree of the
  same repository, or built in the background when there is none.
- **Server state.** The server keeps its lock, socket, logs and build queue in `~/.local/state/ccting`
  (`$XDG_STATE_HOME/ccting` when that is set to an absolute path), or in the absolute path `CCTING_STATE_DIR`
  names.

## Ting and CodeGraph

Ting began as a Rust rewrite of CodeGraph and answers the same questions through the same MCP tools and CLI
commands. **Ting 1.0.0 carries no CodeGraph name on its own things:** the program is `ccting`, its MCP server
registers as `ccting` (tools `mcp__ccting__*`), the index is `.ccting/ccting.db`, the project settings file is
`ccting.json`, the server's state is in `~/.local/state/ccting`, `ccting install` writes its skill as
`skills/ccting/SKILL.md`, its environment variables are `CCTING_*`, and its messages name Ting. The one exception is
the parsing kernel under `kernel/`, used as CodeGraph wrote it, which reads two `CODEGRAPH_*` variables
([`SECURITY.md`](SECURITY.md)). It adds:

| Addition | What it is |
|---|---|
| `grep` | Text search grouped by enclosing symbol |
| `blast` | What depends on the lines changed since a base ref |
| `orphans` | Symbols added since a base ref with no callers found |
| `suspects` | Call edges bound by name only |
| `--fresh` | `checkpoint --fresh` on the command line and `fresh: true` on the tools: sync first, then answer |
| Worktree indexes | An index for each git worktree, copied from a sibling on first use |
| botLink | One MCP operation per process, for agents that cannot hold a connection |

It leaves out CodeGraph's UI, installer, upgrade and telemetry.

The parsing kernel under `kernel/` is CodeGraph's `codegraph-kernel/`, under its MIT license, taken unchanged from
Codedaptive's fork of CodeGraph ([codedaptive/codegraph](https://github.com/codedaptive/codegraph)) at the commit
[`docs/KERNEL.md`](docs/KERNEL.md) records. A parser fix goes to that fork, and Ting moves its pin.

### Scorecards

Two scorecards, kept apart and never added together. Both compare Ting at commit `4ebb4ff4` with CodeGraph
1.6.2-sm.12, Codedaptive's own fork of CodeGraph (commit `4fdda779`), not the upstream release, on mootx01-ce at
commit `4e076e80` and on 12 labelled example repos.

- **Parity with CodeGraph.** Of 68 core answers compared on mootx01-ce (where a name is defined, what calls it,
  what it calls, what a change reaches), 0 differ, 3 are known differences and 25 are reported but not judged
  because their output text is not compared; the 3 are the `files` listing of QueueKit in its flat, grouped and
  JSON forms, where a kernel difference gives Ting only the first enum member of a Swift `case a, b` (87 symbols in
  `Job.swift`, the fork 100).
- **Correct answers,** against 12 labelled example repos of hard cases. Ting finds 76 of 78 definitions, 88 of
  110 callers, 60 of 77 callees and 161 of 225 reach entries; CodeGraph finds 75, 81, 54 and 144. Ting names the
  reason an answer may be incomplete in 56 of 56 cases, CodeGraph in 0. Counting definitions, callers, callees and
  reach entries together, 32 labelled edges are right in Ting and wrong in CodeGraph, and 3 the other way round.

[`docs/SCORECARD.md`](docs/SCORECARD.md) has both in full, the commit they were measured at, and where each wrong
answer went.

## How it fits Code Chi

[Code Chi](https://code-chi.ai) is a family of small tools for people and coding agents, each with one job, built
to be used together. Xiu needs Ting, and Dan needs Wuji.

| Tool | Program | What it does |
|---|---|---|
| **Code Chi Ting** | `ccting` | Reads the code and graphs it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | `cctao` | Checks the code for lint against standards |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Skips tests that already passed on the same inputs, with a receipt for each run |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | `ccwuji` | Keeps agents apart and lands their work in plain git |
| [Code Chi Xiu](https://github.com/codedaptive/xiu) | `ccxiu` | Edits code across files, checked before it writes |
| [Code Chi Dan](https://github.com/codedaptive/dan) | codeteam2 (ccdan is coming) | Runs a standing team of agents |
| [`ccvcslib`](https://github.com/codedaptive/ccvcslib) | a library | The git library |

Works with [MOOT](https://github.com/codedaptive/mootx01-ce).

The `ccting` program calls none of the other tools. It reads version control only through `ccvcslib`.

## Where to go next

- **An AI reading this repository:** [`AI_START_HERE.md`](AI_START_HERE.md), then [`llms.txt`](llms.txt).
- **The documents:** [`docs/README.md`](docs/README.md).
- **Changes:** [`CHANGELOG.md`](CHANGELOG.md).

## Security

Ting runs locally and reads the code you point it at. What it reads, writes and runs, and how to report a
problem, are in [`SECURITY.md`](SECURITY.md).

## Contributing

Start at [Contribute](#contribute); the details are in [`CONTRIBUTING.md`](CONTRIBUTING.md).

## License

Ting is licensed under the MIT License, the same license as upstream CodeGraph. The third-party code in this
repository keeps its own licenses: the parsing kernel is MIT, Copyright (c) 2026 Colby Mchenry, and the vendored
grammars under `kernel/grammars/` and `kernel-grammars/grammars/` carry their own `LICENSE` files.
[`NOTICE`](NOTICE) lists each one.
