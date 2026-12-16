# Ting Documentation

> These documents describe Ting at version `1.0.0`. Where a document and the code disagree,
> the code is right.

This folder holds the documents behind the product. The top-level files answer the first questions a reader
arrives with; the files here go one level deeper.

## How to find what you want

**You are new and want to know what this is.**
Start with the [`README`](../README.md): what Ting is, who it is for, what it is not, how to build it, a first
run, and every command.

**You are an AI deciding whether Ting helps, or setting it up for someone.**
Read [`AI_START_HERE.md`](../AI_START_HERE.md), then [`llms.txt`](../llms.txt).

**You want to know what Ting does on your machine.**
[`SECURITY.md`](../SECURITY.md) lists what it reads, writes and runs, and how to report a problem.

**You want to install it.**
The README's [Get it](../README.md#get-it) section: Homebrew, the curl and Windows installers, or a release zip,
and its [First run](../README.md#first-run), which shows one real answer and how to remove Ting. To build from a fresh
clone, see its [Contribute](../README.md#contribute) section.
[`SPEC-install-2026-11-18.md`](SPEC-install-2026-11-18.md) is the specification of `ccting install` and
`ccting uninstall`, both built; the README's [Wire it into your agents](../README.md#wire-it-into-your-agents)
section shows how to use them.

**You want to know how the server behaves.**
[`SPEC-ting-server.md`](SPEC-ting-server.md) is the specification the MCP server
is written to: one server per machine, the required `projectPath`, the repository a session answers for, focus,
the builder and its queue, worktree indexes, daily maintenance, and which files count as missing from an answer
(rule 46).

**You want to know where the parser comes from and what license it carries.**
[`KERNEL.md`](KERNEL.md) records the provenance of `kernel/`, the upstream commit it was taken at, how it is
compiled here, and its MIT license. [`NOTICE`](../NOTICE) lists every third-party notice.

**You want to change the code.**
[`CONTRIBUTING.md`](../CONTRIBUTING.md) says how to build and test and where a fix belongs.
[`CHARTER-small-code-files-2026-10-30.md`](CHARTER-small-code-files-2026-10-30.md) is the rule every file under
`crates/` is written to: one public symbol per file, one objective per file.

**You want to know what changed.**
[`CHANGELOG.md`](../CHANGELOG.md).

**You want to know why a specification says what it says.**
[`adr/`](adr/README.md) holds one record for each change to the specifications: the date, what changed and why.
The records are history. The specifications say what Ting must do.

## The source at a glance

Ting is one Cargo workspace. Each folder under `crates/` is a crate with its own `src/` and, where it has
them, `tests/`. A crate depends only on crates below it.

| Area | Crates | What they do |
|---|---|---|
| The binary | `ccting` (folder `crates/tessera/`), `cli` | `ccting` is `main`; `cli` turns a command line into an exit code and holds the MCP tool registry |
| Commands | `cli-index`, `cli-nav`, `cli-host`, `cli-botlink`, `cli-support` | Index maintenance, `status`, `unlock` and `version`; navigation, `explore`, `context`, `affected` and `checkpoint`; server startup, hooks, `project` and the `grep`, `blast`, `orphans` and `suspects` commands; `botlink`; help text and terminal output |
| Server | `server-core`, `server-host`, `host-lock` | The MCP protocol, sessions, the repository anchor, focus and the tool allowlist; the machine server and its proxy; lock files |
| Tools | `tool-explore`, `tool-nav`, `tool-node`, `tool-grep`, `tool-status`, `tool-blast`, `tool-orphans`, `tool-suspects`, `tool-symbol`, `tool-changed`, `tool-parse-check`, `tool-support` | One crate per MCP tool or tool group, and what they share |
| Graph and search | `graph`, `search`, `fts-tokens`, `name-segments` | Graph queries; symbol search; the tokenising both rely on |
| Storage | `store` | The index database, on PersistenceKit: its format, reads and writes, and where the index file is |
| Building the index | `index`, `builder`, `builder-process`, `watcher`, `watch-sync`, `repo-state`, `vcs` | Cold builds and incremental sync; the builder service, its queue and its process; file watching; what changed in a working copy; `vcs`, over ccvcslib, runs git while Ting runs |
| Resolution | `resolve`, `resolve-base`, `strip-comments` | Linking calls, imports and inheritance to their definitions, with per-language strategies |
| Extraction | `extract`, `extract-base`, `extract-preparse`, `extract-arkts`, `extract-cfml`, `extract-erlang`, `extract-nix`, `extract-objc`, `extract-pascal`, `extract-solidity`, `extract-terraform`, `source-files` | Turning a source file into symbols and references; file discovery and language detection |
| Parsing | `kernel` | Mounts the pinned upstream kernel in `kernel/` (unchanged, `docs/KERNEL.md`) |
| Shared | `shared` | The data model and path helpers every crate uses |

Outside `crates/`:

| Path | What |
|---|---|
| `kernel/` | CodeGraph's parsing kernel, unchanged and pinned by commit, with the seven grammars it vendors |
| `kernel-grammars/` | A crate that compiles the vendored grammars as C: the kernel's seven and those of the languages the kernel lacks |
| `Makefile`, `scripts/` | The build and test entry points ([`CONTRIBUTING.md`](../CONTRIBUTING.md)) |

Integration tests that cross crates live in `crates/tessera/tests/`.

## Conventions

Specifications and charters carry the date they were written in their file name (`-YYYY-MM-DD`). A specification
says what Ting must do; it is not a statement that the code already does it. The README and the changelog say
what is built.
