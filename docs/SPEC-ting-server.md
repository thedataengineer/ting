# Ting server spec

What the server does. Bob's decisions, first written 2026-10-30. `docs/adr/` records when each later change was made and why. Sessions reach the server over HTTP or through the `serve --mcp` fallback (rules 20-22), and the launch settings below travel either way.

## Ting's own name

0. **Ting answers as `ccting`, never as CodeGraph** (Bob, 2026-12-10: "ting should not impersonate codegraph; it should register as mcp__ccting__*; the codegraph name doesn't belong to us"). From 0.2.0 this rule overrides every name in the rules below that follows the fork's:
   - **The MCP server** answers `initialize` with `serverInfo.name` `ccting`. Its instructions, help and every user-facing line say Ting, never CodeGraph (`CodeGraph not initialized` becomes `Ting not initialized`).
   - **Tool names** have no `codegraph_` prefix: the fork's `codegraph_explore` is `explore`, and so for every tool; a client that registers the server as `ccting` sees `mcp__ccting__explore`. Xiu's tools are the command's word with `_` for `-` (`symbols_in`, `orphaned_by`, `inline_check`).
   - **Environment variables:** every `CODEGRAPH_*` the rules name is `CCTING_*` with the same meaning (`CCTING_DIR`, `CCTING_STATE_DIR`, `CCTING_NO_DAEMON`, `CCTING_MCP_TOOLS`, and the rest). The old names are not read.
   - **The index folder** is `.ccting/` (and `.ccting-*` where the rules name `.codegraph-*`). **Project files** are `ccting.json` and `.cctingignore`. Ting never reads, writes or removes `.codegraph/`, `codegraph.json` or `.codegraphignore`; `uninit` removes only `.ccting/`. There is no migration: an index left by 0.1 is not read, and 0.2 builds a new one.
   - **Ting's own names in code and protocol** carry no CodeGraph name either (Bob, 2026-12-10, creator #25156): the CLI-to-server methods are `ccting/cliCommand`, `ccting/cliToolCall`, `ccting/indexWrite`, `ccting/releaseProject` and `ccting/projectRegister`, and the notification `ccting/indexWriteEvent`. The hello lines' keys are `ccting` (server) and `ccting_client` (client); a 0.1 server, which says `codegraph`, is not recognised and reads as unreachable (no migration, and its state folder differs). The name stays only where it means upstream CodeGraph: port-origin lines, parity, measurements against it, credits, and ADR history.
   - **HTTP headers** (rule 21) are `Ccting-Launch-Dir`, `Ccting-Focus`, `Ccting-Tools` and `Ccting-Session`; the `Codegraph-*` names are not read.
   - **The index folder ignores itself.** The `.gitignore` that `init` (and a seed) writes in it is `*` alone, with no `!.gitignore` line, and its comment says Ting, so git shows nothing of the folder, not even that file.
   - **Install** writes the client entry as server `ccting`; the worktree hook matches `mcp__ccting__.*`; the prompt hook and the bundled skill say Ting.
   - **Parity** compares the fork's `codegraph_X` with Ting's `X`, and its folders and variables likewise; the answers compared are unchanged.
   - **One name everywhere** (Bob, 2026-12-10, creator #24682: "one name everywhere"). Nothing a user sees says Tessera or CodeGraph: the index file is `ccting.db` and the search files beside it `ccting-search.db` (with its delta and base files named the same way), the state folder `~/.local/state/ccting`, the config folder `~/.config/ccting`, the skill `ccting`, the tokens-saved tag `[ccting]`, and the build command names the package `ccting`. There is no migration from the old names: 0.2 starts a new state folder and a new index. Names no user sees, such as a Kit id, are not covered.

## Server

1. **One server per computer.** It serves any repo or directory on the machine.
2. **Databases on demand.** A database is opened when a call needs it and closed after **10 minutes** idle. There is no limit on how many are open at once.
3. **An index covers the paths its folder holds.** For a full working copy, that is the whole repo. For a sparse one, it is only the paths checked out.
   - A sparse folder registered over a base (rule 11) answers for the paths it doesn't hold from its base.
   - A sparse folder with no base leaves those paths out of its answers, as the fork leaves out files that are not on disk.

## Launch settings (headers over HTTP, flags on `serve --mcp`; rule 21)

4. **Repo anchor.** The session's launch directory fixes its repo. A call whose path is outside that repo is rejected. A `ccting` command's anchor is the repo of the index it picked (rule 39).
5. **Focus.** `--focus <dir>` (repeatable) applies to the session and all its subagents.
   - Finding tools (search, explore, grep) default to the focus directories, and the caller can ask for the whole repo.
   - Impact tools (callers, impact, blast) always cover the whole repo, and list results outside the focus separately.

## Calls

6. **Every call needs a root path** (`projectPath`). A call without one gets: "missing argument: root path to the code you wish to query".
7. **Worktree hook** (optional, shipped with CodeGraph). A Claude Code `PreToolUse` hook on `mcp__ccting__.*` sets `projectPath` to the working-copy root of the calling agent's `cwd`.
   - **When deployed, it always wins.**
   - **When not deployed,** callers pass the path themselves.
   - **Either way, a call on a registered folder is answered over its base.** The folder's own rows answer where it has them, its base's rows answer the rest, and the two are merged into one answer that covers the whole repo (rule 11).
8. **No security or access control of Ting's own** beyond the repo anchor. The fork's own refusals stay, since Ting answers as the fork does (MISSION): a call whose path, or the index root it resolves to, is a sensitive system directory is refused in the fork's words, on every tool call that opens an index (fork 4fdda779 `src/mcp/tools.ts:2696-2705`, `:2736`, `:2955`). The fork's private state stays too, and it is not access control in this rule's sense, which is about the calls that are answered. The state folder, the lock and record files written in it, and the socket or pipe belong to the user who runs the server alone: on Unix by the fork's modes (0700 and 0600; fork 4fdda779 `src/extensions/host/server/state-dir.ts:109`, `src/mcp/daemon.ts:282`), and on Windows, where those modes do nothing, by owner-only access, their Windows form (MISSION, Done 10).

## Index building

9. **One long-lived builder process with a queue**, separate from the server. It does every index write: cold builds, catch-ups after a copy, and syncs.
10. **Small jobs never wait behind a large cold build.** The builder process runs two runners. *(1.0.0 runs one job runner, `tessera-builder-jobs`; the two-runner split below is accepted in ADR 0096 and not built.)*
   - **The main runner** takes cold builds of large roots, then maintenance (rule 16).
   - **The second runner** takes every sync-class job (open, seed, catch-up, sync, watch-sync) and the cold build of a small root, ahead of nothing on the main runner and behind nothing there.
   - **A small root** holds fewer than 1,000 files: the files version control tracks under it, counted by the server when it queues the build. A folder outside version control is walked with that bound, and the walk stops once it passes it.
   - **One job per root at a time.** A job on a root another job holds waits for it, on either runner. Neither runner preempts the other or its own running job.

## Worktree indexes

11. **A folder gets its index by copy-in, or by registration over a base.**
   - **With no registered base, the first call on a worktree with no index copies one in** from a sibling worktree of the same repo, and adds it to the worktree registry. This is the worktree lifecycle already on `ours`, including cleanup when the worktree is gone and pins. Done 2 compares it with the fork.
   - **Registration.** A caller can register a folder over a *base*: another working copy of the same repo. The base's index answers for what the folder's own layer doesn't hold. A base can have a base of its own, so the folders form a stack. Registration is always explicit and never inferred from version control. codeteam registers each zone over integration (which has a full index) and each request over its zone.
   - **A registered folder has its own index or an overlay, chosen when it is registered.** Neither is a copy of another index.
     - An index holds every path the folder holds (rule 3).
     - An overlay holds only the paths that differ from the base: those that version control reports as changed since the base's revision, plus uncommitted changes, plus the paths whose scope differs from the base's (rule 11, Scope files).
   - **The overlay is built by the existing sync.** The sync reads through the base and writes only to the overlay.
   - **Merged answers.** Where a folder's own layer holds a path, including a deleted path, its rows win and the base's rows for that path are hidden. This applies all the way down the stack.
     - An edge in a base that points into a hidden row is resolved again, by name, against the merged view. It either finds where its target now is or is reported as unresolved.
     - A symbol that moved between files is matched this way, by the resolver. Version control's rename detection is not used: it knows only whole files.
     - A merged answer equals the answer from one index synced with the same changes.
   - **No mixed revisions.** A layer records the content revision of the base it was built over. When the base has moved, the layer is brought up to date before it answers.
     - If that catch-up does not finish within the call's time bound, the answer is guidance in place of entries (rule 53): it names the layer and says it is being brought up to date over its base's new revision, and where rule 45 gives completeness, the reason is `not-run` (rule 46). The catch-up goes on, so a later call answers. The answer never comes from the layer as it stands, which would mix revisions, nor from the base alone, which would drop the folder's own changes.
   - **A landing folds into the base.** When a folder's changes land in its base, the base's index is synced over the paths changed between its revision and the landed one. The same write records the landed revision. Nothing is rebuilt from scratch. A zone lands in integration the same way.
   - **Scope files.** The files that set which paths a folder's index holds are the folder's `ccting.json`, its `.gitignore` files, its `info/exclude` files and git's `core.excludesFile`. The `info/exclude` files are two in a linked worktree and one in a plain repository: the one in the folder's own git directory (`<common>/worktrees/<name>/info/exclude` for a linked worktree), which is read as the fork reads it and applies to every listed file, tracked ones included; and the common git directory's, which git applies when it lists the untracked files (fork 4fdda779 `src/extraction/index.ts:499-515`, `:567-571`, `:642-656`, `:1421`). A change to any of them made while nothing watched is seen by the folder's next catch-up or sync, even when version control does not report it, as the fork's catch-up sees it by walking the tree again under the scope it reads afresh. This holds for a folder's own index and for each layer (an overlay or a base) alike. A path the change brings into scope is indexed. A path it puts out of scope leaves the index.
     - Each index and each layer records a digest of its scope files with its revision, in the same write (rule 52). A catch-up that finds the digest changed walks the tree again under the new scope.
     - A scope file that version control reports when it changes, such as a nested `.gitignore`, may be left out of the digest.
     - An index or layer with no digest recorded, which includes every one made before the digest, reads as changed: its next catch-up walks the tree once and records one.
     - A layer whose digest changed is rebuilt by walking its folder against the base under the new scope. It holds a path the new scope brings in that the base does not hold, and a hidden marker (a deleted path, as Merged answers has it) for each base path the new scope puts out. It then answers as one index synced under that scope would.
   - **Cleanup.** When a registered folder is gone, its layer and its registration are removed, as copied indexes are.
12. **The copy comes from the indexed sibling with the nearest commit.**
   - **A source has finished its last job:** no incomplete mark (rule 56) and no build holding it. A sibling that fails this is passed over for the next-nearest.
   - **`init` copies too.** `init` on a folder with such a sibling copies from it and catches up, as the first call does, in place of a cold build; with none, it cold-builds. The catch-up brings the copy to the folder's own revision and scope (rule 11), so it answers as a fresh build would. `index` stays a full build from scratch.
13. **Standing worktrees are pinned**, so they're always open and current as the source for copies.

## Generic

14. **Nothing in CodeGraph is codeteam-specific.** codeteam supplies `--focus` from `CODETEAM_ZONE` and deploys the hook. The one exception is the session key of the tokens-saved record (rule 28).

## Maintenance

15. **The server runs a daily maintenance window.** It falls due once 24 hours have passed since the last one finished, and runs at the first moment after that when no client has made a call for 30 minutes; it also falls due at server start when the last one is more than 24 hours old. No wall-clock schedule: a machine asleep at night catches up when it wakes. If no 30-minute quiet spell comes within 48 hours of the last window, it runs anyway, still at the lowest priority (rule 16).
16. **Maintenance work goes through the builder, at the lowest priority:** behind cold builds, catch-ups and syncs (rule 10).
   - Maintenance is queued as one job per step, and the TRUNCATE step as one job per index, all at the lowest class.
   - A client call that needs the builder never queues behind maintenance. At most it waits for the one maintenance step already running.
   - Index work a step finds (a pinned worktree to bring current, rule 13) is queued as an ordinary sync job at its own class, not run inside maintenance.
17. **The work, in order:**
   - **The builder queue's done-row cleanup.** The builder keeps one cleanup function, and the window calls it. It deletes done rows only through QueueKit's own call for that, never behind the Kit's API. Where it is not wired to such a call, it deletes nothing and touches no Kit table, and done rows accumulate.
   - **A WAL TRUNCATE checkpoint on each registered index** (PersistenceKit `perform_maintenance`, stopped before VACUUM, as the WAL heal does).
   - **Removing the indexes of worktrees that are gone** (the rule 11 cleanup, done ahead of need).
   - **Bringing pinned standing worktrees current** (rule 13).
   - **No network call and no build-machine path.** Maintenance reaches nothing outside the machine, and the server reads no Kit checkout path recorded at build time. Noticing a new Moot release, so the `docs/MOOT-KIT-ISSUES.md` entries get rechecked (MISSION, "What it's built from"), is the team's work, not the server's.
18. **Each window leaves a record** in the server's state directory: when it ran, each step's result. A failed step is recorded and the window goes on to the next. Tool answers do not show it before parity (Done 1 compares them with the fork); after parity it is shown in status.

## Version control

19. **Ting reads version control and never writes it.** It makes no commit, no ref move, no checkout and no staging write in a user's repo.
   - **One seam.** Every version-control read in shipped code goes through one trait that names no version-control concept. Git is one implementation of it. Another can be added without touching the code that calls it.
   - **The seam is ccvcslib's trait** (MISSION, Done, item 9), and Ting asks it whatever it needs from version control. The questions include which revision a folder is at; which paths changed between two revisions (added, changed or deleted); which files are tracked; where the working copy's root is; and which shared store a working copy belongs to.
   - **Exempt:** test helpers that build real repos.
   - **The one write** into a repo's version-control folder is installing the fork's sync hook, which a user asks for. It lives on the git implementation only, outside the trait, and changes no history.

## Transport

20. **Sessions reach the one server over MCP streamable HTTP.** The server serves it on 127.0.0.1, on a fixed port recorded in its state folder, local only.
   - **The port** is chosen once and recorded in the state folder (`<state>/http-port`). Whichever needs it first (install writing an entry, or the server starting) picks a free port on 127.0.0.1 and records it. The server binds exactly that port, never another, because every entry's URL names it. If another program holds the port, the server logs it and keeps serving its socket, `ccting daemon` shows it, and sessions use the fallback (rule 22).
   - **Local only.** The server binds 127.0.0.1, never all interfaces. It refuses a request whose `Origin` header names a non-local origin, as the MCP transport spec requires against DNS rebinding.
   - **A request that panics is answered 500,** with `Ccting-Server-Pid`, and its connection closes. A panic anywhere else in serving a connection closes it and drops the server's record of it. A client is never left waiting on a connection whose thread died.
   - **Sessions** follow streamable HTTP's own rules. The server issues `Mcp-Session-Id` at initialize, and a client's DELETE ends the session. A session the server no longer knows (after a restart) gets 404, and the client initializes again.
21. **A session's MCP entry is `{"type": "http", "url": "http://127.0.0.1:<port>/mcp", "headers": {...}}`.** The launch settings (rules 4 and 5) and the tool list travel as headers, filled from the session's environment.
   - `Ccting-Launch-Dir: ${PWD}`.
   - `Ccting-Focus: <dir>,<dir>`, written only by a writer that has a focus (codeteam fills it from the zone, rule 14).
   - `Ccting-Tools: ${CCTING_MCP_TOOLS:-}`.
   - `Ccting-Session: ${CODETEAM_SESSION:-}`, the session key for tokens saved (rules 25 and 28); install's entry writes it. The `:-` default is there because Claude Code refuses a config that names an unset variable with no default.
   - Each header carries what `serve --mcp` carries for the same environment, so a session gets the same anchor, focus and tool list over either transport, and the same answers.
   - An HTTP entry cannot start the server. The login service that `ccting install` registers keeps it running (`SPEC-install-2026-11-18.md`, item 9).
22. **`serve --mcp` is the fallback,** for clients without HTTP and for when the server is down. It is one process, never a launcher plus a child. It finds the server or starts it; the server it starts is the detached machine server, not a child of the session.

## botLink

23. **`ccting botlink` is the one-shot command path** for agents that cannot hold an MCP connection, such as cloud sandbox agents.
   - It has four operations: `ping`, `list`, `call` and `rpc`.
   - It runs one process per MCP operation, and writes JSON on stdout only.
   - It writes nothing on stderr, even where rules 42 to 44 give other commands a stderr line. A failure, including a state directory that cannot be named and a server it can neither reach nor start, is `{"ok":false,"error":"<why>"}` on stdout, with exit 1.
   - It is local only: it talks to the one Ting server on the machine.
   - Given no socket and no URL, it finds or starts the machine server as every command does (rule 39). A socket or URL given to it is only reached, never started.
   - The binary invoked by the name `ccting-botLink` runs `botlink`, as `mootx01-botLink` runs mootx01's. The name is the command's, so it follows `ccting`, and it runs nothing else, so it is not a second name for the command. Install places no such link (`SPEC-install-2026-11-18.md`, item 4). The name is there for a caller that copies or links the binary under it.
   - It behaves as mootx01's botLink does (mootx01-ee `docs/specs/MOOTX01_BOTLINK_SPEC.md`, `apps/mootx01/rust/src/commands/botlink.rs`).

## Tokens saved

*Built in 1.0.0: the formatter and the help text (`crates/tool-support/src/tokens_saved/`). Not built: the host's session that supplies the line to answers (rule 25's per-session credit), the `config.toml` switch (rule 27), the `savings.jsonl` log (rule 28) and `ccting stats` (rule 31). In 1.0.0 the line never prints.*

Ting counts as the Code Chi family does (Tao's `docs/spec/SPEC-savings.md`); these rules say where Ting differs. The line is off by default and gives the agent no instruction (Bob, 2026-12-10, creator #24773).

24. **When switched on (rule 27), every answer that replaces reading opens with a tokens-saved line.** That is every search, callers, node and explore answer, from the MCP tool and from the CLI command alike. The line is a plain output string, the answer's first, on one line, and asks nothing of the agent:

    `[ccting] saved ≈ N tokens (estimate)`

   - **Characters** are Unicode scalar values, not bytes. **Tokens** are characters / 4, rounded half up.
   - **X** is the tokens of the answer after the line (in JSON, the object without `saved`); **B** is rule 25's baseline. **N** = B − X, never below 0. **P** = N × 100 / B, rounded down; 0 when B is 0.
   - N in the line carries thousands commas; numbers in JSON are plain integers.
   - No line when the switch is off, when B is 0, or under `--json`; the line never appears inside JSON output.
25. **The baseline is the reading the answer replaced:** the files the agent would have read to get the answer.
   - They are the files that hold the answer's symbols, taken in the answer's rank order, at most 8 per call.
   - A file is credited once per session: a file already credited in this session, at the same content hash, adds nothing. With a session key (rule 28) the credited files are kept in `sessions/<key>.keys` in the state directory (rule 28); a key holding `/`, `\`, `:`, NUL or `..` is treated as no key. With no key, the session is the MCP session (its `Mcp-Session-Id`, or the `serve --mcp` process), held in the server's memory; a CLI command with no key is a session of its own. A keys file that cannot be read credits every file; one that cannot be written drops the new key, silently.
26. **JSON output carries the numbers in a `saved` object,** whatever the switch: `"saved": {"files": <count>, "baseline_chars", "output_chars", "baseline_tokens": B, "output_tokens": X, "tokens_saved": N, "percent": P}`.
27. **(Not built.) The switch is off by default.** The line prints when any of these is set: `savings_line = true` in `~/.config/ccting/config.toml` (under `$XDG_CONFIG_HOME` when that is set, `SPEC-install-2026-11-18.md` item 2); the environment variable `CCTING_TOKENS_SAVED=1` (for the CLI and `serve --mcp`); or a non-empty session key (rule 28), so codeteam's teams see it as before. `savings_line = false` in the file turns it off whatever else is set. The switch decides only whether the line prints: `saved` and the record (rule 28) never depend on it. A missing file or no home folder leaves the file's setting unset. A file that does not parse, or an unknown key, gives one stderr line (`ccting: ignoring ~/.config/ccting/config.toml: <why>`) and is treated as unset; it never changes an answer or an exit code. Over MCP the stderr line goes to the server's log, not the session.
28. **(Not built.) Ting always records its estimates.** Every call of a command or tool that rule 24 names appends one line, B 0 included, to `savings.jsonl` in the state directory: `CCTING_STATE_DIR` when it is set, otherwise `~/.local/state/ccting` (`SPEC-install-2026-11-18.md` item 2), so a test run that sets it never writes the user's log (folder made if missing), whatever the switch and with or without a session key: `{"time":"<UTC RFC 3339, seconds>","folder":"<the answer's project root, absolute>","verb":"<command or tool>","output_tokens":X,"baseline_tokens":B,"session":"<key, or empty>"}`.
   - The session key is `CODETEAM_SESSION` for the CLI and `serve --mcp`, and the `Ccting-Session` header over HTTP (rule 21). Unset or empty, the line records `"session":""`.
   - One write per line, on a file opened for append. A write failure is silent and changes nothing. A symlink at the log's path is never written through (on Windows, any reparse point).
   - The log is bounded at 16 MiB with one older file, `savings.jsonl.1`; keys files unchanged for 30 days are removed.
29. **The help text says what the number is:** an estimate of the reading the answer replaced, at characters / 4; it names the switch (rule 27) and the log. The installed skill text says the line may appear and what it means, and asks nothing of the agent.
30. **Against the fork.** The line is a deliberate difference from the fork. Parity runs set the off switch, and the JSON `saved` field is a known difference.
31. **(Not built.) `ccting stats` reports the recorded estimates** from `savings.jsonl` (and `savings.jsonl.1`): tokens saved over a period, per repository (`folder`) and in total. `--since <duration>` sets the period (`7d`, `24h`; default 7 days); `--json` prints `{"since", "repositories": [{"folder", "answers", "tokens_saved"}], "total": {"answers", "tokens_saved"}}`, where `tokens_saved` sums each line's B − X floored at 0. The text output says the figures are estimates: characters / 4 of the files an answer replaced reading (rule 25), less the answer itself. It works whatever the switch. No log, or nothing in the period, answers zeros, exit 0. A malformed log line is skipped.

## Answers for Xiu

The contract is `~/dev_docs/forge-design/charters/xiu/SPEC-ting-xiu.md` (MISSION, Done, item 11). These rules settle what it leaves open for Part A. Rules 57 to 64, at the end of this spec, settle Parts B and C.

32. **The command is `ccting`** (MISSION, "Names"), as the contract names it. Each answer the contract names is an MCP tool and a `ccting` command with `--json`.
   - **A file operand** (`symbols-in`, `parse-check`, `changed`, `module-path`, `imports`) is either a path relative to the index root, in the form ids (rule 34) and answers give paths, or an absolute path. Relative paths are read the same way from the command line and over MCP, whatever the command's working directory, so a path taken from an answer can always be passed back. The asker's working folder (rule 38) is its working copy, not its working directory.
33. **A file's `hash` is the SHA-256, lowercase hex, of its bytes on disk** when Ting read it for this answer.
   - `stale: true` means the index's copy of the file differs from the disk: the hash of the indexed content does not match the disk's, the index holds the file and it is gone from disk, or the index does not hold a file of a kind Ting indexes (rule 35). Every file an answer marks `stale: true` is in its `staleFiles` (rule 53) and gives its completeness `stale` (rules 46 and 57). A file gone from disk has no bytes, so its hash is `null` (rule 63's path not on disk). `symbol` still answers a symbol in such a file as not found (rule 36).
   - A stale answer gives the disk hash, never the indexed one.
   - `start_byte` and `end_byte` are 0-based offsets into those same bytes, and `end_byte` is exclusive: the symbol's text is the bytes from `start_byte` up to, not including, `end_byte`. `start_line` and `end_line` are 1-based and both included.
34. **A symbol id is `<repo-relative path>::<qualified name>`, with the qualified name exactly as the index stores it.** For Python that is `pkg/mod.py::Class::method`. Xiu treats an id as opaque: it gets ids from Ting's answers and passes them back unchanged.
35. **A file the asker names that the index does not hold:**
   - if Ting indexes that kind of file, the answer is `stale: true` with the disk hash and no symbols;
   - if Ting does not index it (an ignored path, or a language it does not parse), the answer says so in plain words, with the disk hash and no symbols, and is not `stale`.
36. **`symbol` on a stale file catches the file up first,** as `changed` would (rule 38), and then answers from the new index. If the catch-up does not finish within the call's time bound, the answer is `stale: true` with the disk hash and no `source`: old lines are never returned as current. A symbol whose file is no longer on disk is not found, whether or not the catch-up has finished: no file holds it now.
37. **`parse-check` reports the grammar's own errors.** `parses: false` when the parse tree holds an error or a missing node, each given as `{line, col, message}`. `line` is 1-based and `col` is 0-based in UTF-16 units, as every position the index stores. A file the index still reads by its fallback walker can answer `parses: false`.
38. **`changed` answers `{accepted: [...], refused: [{path, reason}]}`.** A path outside the asker's working folder, or one Ting does not index, is refused with its reason in plain words. Every accepted path is re-read before Ting's next answer about it.

## The command line through the server

MISSION, Done, item 7: `ccting` sends each question to the one server, and no command opens an index itself.

39. **Every `ccting` command asks the one server.** A command that finds no server starts the detached machine server, as `serve --mcp` does (rule 22), so the bare binary works alone (`SPEC-install-2026-11-18.md`, item 6).
   - A command whose output is an MCP tool's answer, exactly as the tool gives it, sends that tool's call. `explore` asks `explore`.
   - Every other command is answered by a server request on the CLI's own control connection. That includes a command that prints a tool's answer in its own form, such as `grep`, whose zero-hit note goes to stderr. These requests are not MCP tools and never appear in `tools/list`, so the tool list stays the fork's, under rule 0's names.
   - The server computes each answer and the command prints it. Each command keeps its output text and its exit codes as they are.
   - A command on a root whose first build is in progress, so that no finished index exists yet, gives the same building note the MCP tools give for that root, in place of `Ting not initialized` and with that answer's exit code. The root was initialized; it is not yet built. Every command answered on the control connection does this, not only `affected`, except `prompt-hook`, which never answers `Ting not initialized` and stays silent (rule 44).
     - The root is the one the command picks (the next bullet): a nested root whose first build is in progress gives the note, even under an indexed parent.
     - An index whose write count is 0 (rule 52) while a build holds it is a first build. So is a root whose `init` the server accepted and whose first build is still queued: the note then says it is queued and gives its place, the number of jobs ahead of it on its runner (rule 10).
     - `init` and `index`, while their job waits in the queue, print its place each time it changes, then the build's progress once it runs.
   - Each command answers from the index it picks today: the nearest index at or above its path; `blast` and `orphans` also keep their check for a nested repo. Every request a command sends, tool calls included, carries that choice to the server. The server's own choice for MCP sessions does not apply to it.
     - The choice includes the index folder's name, which `CCTING_DIR` sets in the command's own shell, read as the fork reads `CODEGRAPH_DIR`: a plain folder name, `.ccting` when it is invalid, and when it is unset the name picked for each root as the fork picks its own. That is `.ccting`, except for a root on a Windows drive under WSL, which gets `.ccting-wsl` when that folder exists or `.ccting` holds no index (fork 4fdda779 `src/directory.ts:95-127`). It travels as a field of the request, not as the server's environment, and an unset name travels as unset.
     - The server opens, and the builder writes, the index in that folder. Open indexes and builder holds are kept per root and folder, so one root's indexes under two folder names never share a handle, and rule 2's idle close applies to each on its own.
     - In a layered answer (rule 11), the name applies to every layer's root, bases included, and an unset name is picked for each of them, as the fork's process applies its one name to every root it reads, siblings it copies from included (fork 4fdda779 `src/extensions/host/worktree-lifecycle/seed.ts:658-663`). A base with no index in that folder has no index for that answer, and its index under another name is never read in its place.
     - The file walk and the watcher for that index skip that folder, as the fork's skip the folder its own process names. `.ccting` and every `.ccting-*` folder are always skipped, and so are CodeGraph's `.codegraph` and `.codegraph-*`, which Ting never reads (rule 0).
     - A command has no launch directory of its own, so the index root it picked stands as one. Rule 4's anchor for its requests, control requests and tool calls alike, is the repo of that root, and the builder's hold on the root is asked under that anchor. A path at or below the root is never refused, one in a nested repo included, so a command answers wherever the fork's would.
40. **Index writes go to the builder through the server** (rule 9). `init`, `index`, `sync`, `checkpoint --fresh` and `uninit` ask the server, which queues the work on the builder and answers when it is done. The builder takes any root it is asked for. No command writes an index itself, not even as a fallback when the builder does not answer.
   - `init`'s index folder and its `.gitignore` are part of `init`, so the builder makes them. `init --force` discards nothing: as in the fork, it only overrides the refusal of an unsafe root, and a root already initialized answers that it is.
   - `uninit` removes the index in the root and folder the command picked (rule 39). The server first closes its own handles on that index and opens none until the removal ends. The builder lets go of its hold on the root and removes the index. No command removes an index itself.
41. **`serve --mcp` never answers from an index it opens itself.** It reaches or starts the machine server (rule 22). If it cannot, each tool call is answered with an error that says why in plain words. Requests that read no index, such as `initialize`, `ping` and `tools/list`, are still answered, so the session sees its tools and gets the reason when it calls one.
42. **`CCTING_NO_DAEMON` changes nothing.** A command or `serve --mcp` that finds it set writes one line on stderr saying the variable is ignored, and goes on through the server. `prompt-hook` writes no such line (rule 44).
43. **A state directory that cannot be named** (for example a relative `CCTING_STATE_DIR`) is an error. Without it no command can find the server, so the command names the bad value on stderr and exits 1.
44. **A command that can neither reach nor start the server** says why on stderr and exits 1. There are two exceptions. `prompt-hook` prints nothing and exits 0, so the hook never stands in the way of a prompt. For the same reason, it writes no rule 42 line, and a state directory that cannot be named (rule 43) ends it in the same way: nothing printed, exit 0. `botlink` gives the reason as JSON on stdout and exits 1 (rule 23).

## Absence: what an answer did not find

MISSION, Done, item 13. These rules add lines and fields to answers; they change no entry, so the entries still match the fork's (MISSION, Done, item 1: output text and JSON fields are not compared).

45. **Every `callers`, `impact`, `orphans` and `affected` answer says whether it is complete,** and so does every `references`, `reachable` and `orphaned-by` answer that answers its symbol, and every `inline-check` answer that lists call sites (rules 57 and 64). It is complete only when none of the reasons in rule 46 applies to it. Otherwise it may be missing edges, and it names each reason that applies, with the files, names or counts behind it. When the symbol argument of `references`, `reachable` or `orphaned-by` matches no symbol or several, the answer is rule 57's and nothing else: it lists no edges, so it carries no completeness, except rule 56's from an incomplete index.
   - In text: after the entries, and before the index lines (rule 53), one line: `Complete.` or `May be missing edges: <reason>; <reason>`. Each reason is its plain words from rule 46 followed by what it applies to (for example `3 unresolved references named parse`).
   - In JSON: `"completeness": {"complete": <bool>, "reasons": [{"kind": "<kind>", "detail": "<plain words>"}]}`.
   - The CLI command and the MCP tool give the same line and the same object.
   - A `--quiet` form, which prints only its entries for a pipe, writes them alone on stdout. Its completeness line, its `Stale:` and `Index:` lines (rule 53) and its uncertain marks (rule 49; one line `Reached only through uncertain edges: <entry>` per marked entry) go to stderr.
46. **The reasons an answer may be missing edges.** The list is closed; a new reason is a change to this rule.
   - `unresolved`: the index holds references that the resolver left unresolved under a name the answer asked about or passed through.
   - `name-only`: an edge in the answer was bound by name only (rule 50), so a same-named symbol elsewhere may own the call.
   - `dynamic`: the answer asked about or passed through a method that dynamic dispatch can reach (a member of an interface, trait or protocol, a method a subclass can override, or any method in a dynamically typed language), and the index binds such a call only where it can see the receiver's type.
   - `not-indexed`: files that could hold a caller are not in the index: files that failed to parse or were read only by the fallback walker, files stored with their symbols missing that the fork's index health lists as needing a reindex (a grammar that did not load, a row left with no symbols; `getIndexHealth`'s `needsReindex`), files over the size limit, files in a language Ting does not parse, and paths a sparse folder with no base does not hold (rule 3). The detail gives their count.
     - **Only source files count** (Bob, 2026-12-10, ADR 0077). A source file is one whose extension GitHub Linguist lists under a language of type `programming`, or one Ting parses. A file Ting parses is a source file whatever its kind (`.yaml`, `.xml`, `.properties`: Ting reads edges from them), so one that fails to parse counts as `not-indexed`. Data, config, markup and prose files Ting does not parse (`.toml`, `.json`, `.lock`, `.md` and the like) hold no code edges, so they are never `not-indexed`, under any clause above, and never make an answer incomplete.
     - **Only what the index tried and failed to index counts** (Bob, 2026-12-10, ADR 0078). A path it was told to skip is never `not-indexed`: a file or folder ignored by Ting's built-in patterns, the repo's `.gitignore` or the exclude list counts as data, whatever its extension, and a folder ignored as a whole counts once. A repo that ignores a folder with real callers takes it out of its ignore list.
     - Data files and ignored paths are given instead as an informational count: in JSON `"completeness": {..., "dataFiles": <n>}`, left out when `0`. They are in the JSON only: no text line names them, so an answer with no other reason reads `Complete.`.
     - Files in a language Ting does not parse are both kinds: those discovery passed over for their extension, which are never stored, and those stored with no symbols because no extractor reads them. A file is counted once, whichever clause it falls under. A name with no extension (`Makefile`) or only a leading dot (`.env`) has no extension to pass over and is not counted, as the fork's tally leaves it out.
     - The counts of ignored paths and of files discovery passed over are those the last walk of the whole tree found: a cold build's, a whole-tree sync's, or a fold that walks the whole tree again (rule 11, Scope files). That pass writes them in its closing write, and writes `0` when it found none. A pass over some paths leaves them as they were.
     - In a layered index (rule 11), a layer's walk of its whole folder is such a walk when the folder holds the whole tree, and the layer writes its own counts. A sparse folder's walk covers only the paths it holds, so its layer writes none and removes any it wrote before, leaving them absent rather than `0`. A layer emptied for a rebuild loses its counts with its rows. A folder made sparse without a walk (a sparse-checkout change syncs as deletions) keeps its last counts until its next walk, as any pass over some paths does. An answer takes the counts from the topmost layer that holds them, or else from the base, whose walk also covers the paths a sparse folder leaves to it (rule 3). Files stored with failed parses or no symbols are counted from the index's own rows when the answer is given.
   - `stale`: a file the answer used differs on disk from the index (rule 53).
   - `cut-short`: a limit or a depth stopped the answer before it was finished, or the index changed while the answer was being read and the answer stopped at the rows it had read from one state (rule 54). The detail names the limit, or says that the index changed during the read.
     - When `callers` stopped at its limit, its `Showing N of M callers` line also says how to see the rest. Over MCP, whose limit is at most 100: ``Showing N of M callers; pass `limit` (up to 100) to widen.`` The CLI says `Showing N of M; pass --limit M to widen.` The callees line is unchanged.
   - `incomplete-index`: the index's last build or sync did not finish (rule 56).
   - `not-run`: the answer read the index but its query did not run, so it holds no entries; for example, the text search it needs cannot open. The detail says why.
47. **An empty answer says what was searched, never what exists.** An answer with no entries says, for example, `No callers found in the index`, then its completeness line. It never says that a symbol has no callers, is unused or is dead. `orphans` calls its entries symbols with no callers found.
   - **A miss on an index whose last job did not finish says so on its first line.** `explore` answers `No relevant code found for "<query>" (the index is still building or did not finish, so this is not a confirmed miss)`, and an empty unfinished index says `Nothing is indexed yet.` An index that finished keeps `This project has nothing indexed.` The `May be missing edges` line (rule 45) still follows.
48. **`affected` says what it measures.** Its text opens with the line `Tests reached through the code graph, not tests shown to cover the change.`, and its JSON carries `"basis": "graph-reachability"`. A test that reaches the change only by a path the graph cannot follow is not listed, and its completeness line says so where rule 46 gives a reason.

## Uncertainty: edges the index is not sure of

MISSION, Done, item 14.

49. **`explore`, `impact` and `affected` mark each low-confidence or name-only edge where it appears.** `suspects` keeps its own list too.
   - In text, the edge's line carries `[name only]`, `[low confidence <n>]`, or both.
   - In JSON, the edge carries `"confidence": <n>` and `"nameOnly": <bool>`.
   - In `impact` and `affected`, an entry reached only through marked edges is marked `[reached only through uncertain edges]` (JSON `"uncertainPath": true`).
   - `affected`'s JSON entries are plain paths, so its marked entries are listed again in `"uncertainTests": ["<path>"]`, beside `affectedTests`. It is left out when no entry is marked.
50. **Which edges are marked.** Both tests are the ones `suspects` already uses (`crates/tool-support/src/queries_shared/is_candidate_edge.rs`; `crates/tool-suspects/src/suspects/edge_flags.rs`), so the marks and `suspects` never disagree.
   - **Name-only:** a call edge the resolver bound by `fuzzy`; by `exact-match` from another file; or by `instance-method` below the declared-instance confidence.
   - **Low-confidence:** an edge whose confidence is below 0.8, the fork's line for `suspects`. An edge with no confidence recorded counts as 1.
51. **What the confidence number means.** The resolver gives each edge a fixed score for the way it bound that edge. Every resolution method, and each case inside one, has its own value, the same as the fork's.
   - The score puts edges in order, from those bound by an import, a qualified name or a known type, down to those bound by a name alone.
   - It is not a probability, and it is not calibrated: 0.9 does not mean nine in ten such edges are right.
   - `docs/lanes/resolve.md` lists each value with the method and case that give it. Every tool's help that shows the number says, in one line, that it is a ranking of how the edge was bound and not a probability. Both land before or with the first answer that shows the number (rule 49).
   - The one measured statement about it is the correct-answers scorecard (MISSION, Done, item 12): for each band of the score, how many edges in the labelled set were right.

## Freshness: which index an answer came from

MISSION, Done, item 15.

52. **Each index has a state:** the version-control revision it records (rule 11), and its write count. The builder raises the write count by one in the same write as each cold build, sync, catch-up or fold it finishes on that index. A layered answer's state is the states of its layers, top layer first.
   - The count starts at 0. An index that has no count yet, including every index made before this rule, reads `write 0`. It is a count of finished jobs, not a time or a revision stamp.
   - A job that writes no row to a complete index has nothing to finish: the count and the rows stay as they were. Such a job may still record the revision it found, with the digest of the scope files it read (rule 11), in one write that sets no mark (rule 56). That changes the state's revision and leaves the count and the rows as they were. A job run on an index that is not complete finishes it even when it writes no row, and that finish raises the count and clears the mark (rule 56).
53. **Every answer names the state it came from.**
   - In text, the answer ends with `Index: <revision> write <count>`; a layered answer gives one such line per layer, top first.
   - In JSON: `"indexState": [{"folder": "<path>", "revision": "<revision>", "writes": <count>}]`, top layer first.
     - An answer whose JSON the fork gives as a bare array (`files -j`, `search -j`) gives one object instead. The array comes first, its entries unchanged, under a key that names them (`files`, `results`). Then come the fields these rules add, in their order: `completeness` only from an incomplete index (rule 56), `indexState`, `folderRevision` when rule 55 gives it, and `staleFiles` when a file it used is stale.
   - A layer that records no revision, or an empty one, gives `no revision` in its text line (`Index: no revision write <count>`) and `"revision": null` in JSON.
   - The answer lists each file it used that is stale: its content on disk differs from the index's copy, or it is gone from disk (rule 33). Every stale file is listed, none cut by a limit, by its path relative to the project root, as the answer's entries name files.
     - In text, one line `Stale: <path>` per file, after the completeness line (rule 45) and before the `Index:` lines.
     - In JSON: `"staleFiles": ["<path>"]`, after `indexState`. It is left out when no file the answer used is stale.
   - A text answer printed by the CLI whose zero-hit note goes to stderr (`grep`) writes its `Stale:` and `Index:` lines to stderr too, after the note, so stdout stays empty when nothing matched.
   - An answer that gives guidance in place of entries after it has read the index (the index is not caught up, or its query did not run) names its state like any other answer. In JSON it is one object, `{"message": "<the guidance>", "completeness": {...}, "indexState": [...], "staleFiles": [...]}`, with `completeness` only for the answers rule 45 names or from an incomplete index (rule 56), and `staleFiles` only when a file it used is stale. A refusal given before any index is read (arguments that do not parse, a base ref the checkout does not have) reads no state and names none.
54. **One answer reads one state.** Every row an answer uses from one index comes from the same state. A write the builder finishes while the answer is being read is not seen by that answer; the next answer sees it.
55. **Source and relationships come from the same state.** An answer that shows a file's source (`explore`, `node` with code, `symbol`) shows it as that state indexed it.
   - When the disk differs from the index for that file, the file is caught up first and then answered, as rule 36 does.
   - If the catch-up does not finish within the call's time bound, the answer leaves the file's source out and lists the file as stale. Lines read from disk are never shown beside relationships from an older state.
   - A folder whose revision has moved since the index recorded it (a branch switch or a checkout) is caught up first in the same way, and an answer that cannot wait names both revisions and lists the files that differ as stale.
     - The index's revision is in its `Index:` lines and `indexState` (rule 53). The folder's own revision is given beside them, and only on such an answer. The request decides which answers those are, not what it finds: every answer to `explore`, to `node` with `includeCode` or on a file without `symbolsOnly`, and to `symbol` that was read before the folder's catch-up finished, whatever it shows (entries, a miss, a file the index does not hold or cannot read, or guidance in place of entries, rule 53). In text, it is one line `Folder: <revision>` after the `Stale:` lines and right before the `Index:` lines, written wherever those lines go (rule 45's `--quiet` form, rule 53's `grep` case). In JSON, it is `"folderRevision": "<revision>"` right after `indexState`.
     - The revision is written as rule 53 writes one: a folder with none gives `Folder: no revision` and `null`. A folder has none when its revision cannot be read or is empty (an unborn branch, a folder no longer in a repository). Such a folder has moved when the index records a revision, and has not moved when the index records none either. It is the revision of the folder the answer was asked for, given once, in a layered answer too. An index copied in from a sibling gives none (the next bullet).
   - An index copied in from a sibling (rules 11 and 12) keeps the sibling's state until its catch-up finishes. Until then its answers name that state, never the folder's own revision.
56. **A build or sync cut short is never shown as finished.** A cold build, sync, catch-up or fold that stops before it finishes (killed, crashed, or the machine lost power) leaves the index at its last finished state, or marks the index incomplete.
   - A job that can be cut short partway sets the incomplete mark in its first write. It clears the mark in the same write that raises the write count (rule 52), so a job that stops leaves the mark set.
   - A write may come before the mark only if a job stopped right after it would still leave the index at its last finished state, with nothing the next job needs to see lost. A row written or removed never qualifies, nor does a change to the recorded revision or scope digest (rule 11) in a job that writes or removes rows.
   - A job that writes no row to a complete index (rule 52) records the revision and scope digest it found in one write, which sets no mark and leaves the count as it was. The job has found that the rows already match that revision and scope. Stopped before the write, it leaves the last finished state; stopped after it, it leaves the same rows under the revision and scope they match.
   - An index made before this rule, or one no job has finished, has neither a count nor a mark, so nothing shows whether its last job finished. It is not read as complete: the first time it is opened, one sync is queued on it, and until that sync finishes its answers give `incomplete-index`.
   - An answer from an incomplete index names its state and gives `incomplete-index` (rule 46). Every answer does, whether or not rule 45 names it.
     - An answer rule 45 names gives it among its reasons.
     - Any other answer gives it in rule 45's completeness line and object, holding that reason alone, in the places rule 45 gives them. From a complete index it gives neither, and it never prints `Complete.`.
     - `status` never says an incomplete index is up to date.
   - The next build or sync on that index finishes the work or starts it again.
   - **The search index finishes with the job.** A job finishes (clears the mark and raises the count) only after its search index (`ccting-search.db`) holds the job's rows, and the search index is stamped with the state it holds. A search index whose stamp does not match the index's state is never read beside it (rule 54): text search falls back as it does when the search index cannot open, until a job rebuilds it. The next job on the index does: it sets the stale search index aside, does its index work, then rebuilds the search index from the index's rows and stamps it before it finishes.
     - A search index that fails to update does not hold the finish back: the job finishes, says so in a warning, and leaves the search index to that fallback and rebuild. The graph's rows are complete, and an index whose search index keeps failing is never left incomplete for it.
   - MISSION, Done, item 15 names the tests: an edit made while a query runs, a branch switch, a sibling copy, and a build or sync killed partway.

## Answers for Xiu: Parts B and C

MISSION, Done, item 11. These rules settle what the contract (`SPEC-ting-xiu.md`) leaves open for Parts B and C. Where the contract says what to answer, these rules say how Ting decides it, from rules the code already keeps: the fork's `orphans` (`crates/tool-orphans/src/orphans/`), rule 50's name-only test, and the resolver's own reading of modules and imports.

57. **What every Part B and C answer shares.**
   - **Names.** Each answer is a `ccting` command named as the contract names it (`references`, `reachable`, `orphaned-by`, `module-path`, `imports`, `inline-check`) and an MCP tool named with the same word and `_` for `-` (`references`, `orphaned_by`, ...; rule 0). Part A's tools are named the same way: `symbol`, `symbols_in`, `parse_check`, `changed`. These ten tools are the one addition to the fork's tool list that rule 39 otherwise keeps unchanged.
   - **The JSON is the contract.** Without `--json` the command prints the same facts as lines, followed by the lines rules 45 and 53 give. Part A's four commands (`symbol`, `symbols-in`, `parse-check`, `changed`) print the same way, so that every Xiu command reads alike. `symbol` prints its source as the file's lines, not as an escaped string.
   - **A symbol argument** is an id (rule 34) or a name, and is looked up as `symbol` looks it up. A name that matches several symbols answers only `candidates[]`, as `symbol` does. One that matches none answers `{"candidates": [], "not_found": "<plain words>"}`. Neither is an error.
   - **Files and hashes.** Each answer that names files carries `"files": [{"file": "<path>", "hash": "<disk hash>", "stale": <bool>}]`, one entry for each file it names, in path order (rule 33's hash and `stale`). Only an answer that reads a file's bytes carries `files`: an answer about a path not on disk carries its own `"hash": null` (rules 62 and 63) and no `files`.
     - A file whose disk differs from the index is caught up first, as rule 36 does.
     - A file still stale after the call's time bound is listed with `stale: true` and its disk hash, and the answer's completeness gives `stale` (rule 46).
     - `references` leaves out a stale file's places, because their lines may no longer be right, and `inline-check` leaves out its call sites. `reachable` and `orphaned-by` keep their entries.
   - **Completeness.** `references`, `reachable` and `orphaned-by` say whether they are complete when they answer their symbol, as rule 45 says and with rule 46's reasons, and so does `inline-check` when it lists call sites. A place, a caller, an orphan or a call site the index cannot see is what they may be missing. Every other Part A, B or C answer carries a completeness only from an incomplete index (rule 56), or when a file it names is still stale after the time bound: then its completeness gives `stale`, with `staleFiles` from the files the answer used (rule 53).
   - **State.** Every answer names its index state (rule 53).
   - **Languages.** `module-path`, `imports` and `inline-check` answer for Rust and Python. For any other language they answer `{"unsupported": "not supported for <language> yet"}`, so that Xiu can pass the words on. Part B's three answers work for every language Ting indexes.
58. **Which functions are tests.** A function or method is a test when `orphans`' test rule says so (fork `orphans.ts` `isTest`; `crates/tool-orphans/src/orphans/is_test.rs`):
   - its file is a test file;
   - its name or its attribute marks it as a test (`test_foo`, `testFoo`, `TestFoo`; Rust `#[test]` and its kin; Swift `@Test`);
   - it sits inside a symbol that is marked that way;
   - or, in Rust, it sits inside a `#[cfg(test)]` module.
59. **`references <id>` (B1) answers every place where the symbol's own name is written:** `{"id", "places": [...], "files": [...], "completeness"}`.
   - **Each place** is `{file, line, col, end_col, kind, verified}`.
     - `line` is 1-based. `col` and `end_col` are 0-based, in UTF-16 units, as rule 37 gives positions, and they bound the name itself, so that replacing that span renames it there.
     - Two references at one position are one place.
   - **`definition`:** the name in the symbol's own declaration.
   - **`import`:** an `imports` edge into the symbol: the import statement that names it.
   - **`use`:** every other edge into the symbol, except `contains` and `exports`, which are never uses (as `orphans` counts uses). This includes calls, type uses, `extends`, `implements`, `overrides`, `decorates` and instantiations. In Rust, an `impl` header that names a type (`impl Foo`, `impl Trait for Foo`) is a `use` place of that type.
   - **The span.** A reference's position is where the index recorded it. That position can be the start of a longer path or receiver (`a::b::name`, `obj.name(...)`). The place is the symbol's name as written at or after that position on the same line.
   - **When the name cannot be pinned down,** the place has `verified: false`. That covers a recorded line where the name cannot be found, and an edge recorded with no line. For an edge with no line, each place where the name is written as a whole identifier in code (not in a comment or a string) inside the using symbol's lines becomes a place.
   - **An alias.** A use through an alias writes the alias, not the name (`use a::B as C`, `from m import b as c`). The import that binds the alias is a place; the alias's own uses are not.
   - **`verified`** is false for a place whose edge is a guess by `orphans`' guess rule (`crates/tool-orphans/src/orphans/is_guess.rs`). For a call edge that is rule 50's name-only test. Every other place is `verified: true`.
   - **`test-name`:** the name of a test (rule 58) that holds a verified place of the symbol inside its own lines, when the test's name contains the symbol's name as a whole word. Such a place is `verified: true`.
     - The span is the symbol's name inside the test's name, so that `test_get` becomes `test_fetch`.
     - **A whole word** is the symbol's name exactly, with the same case, with neither a letter nor a digit right before it or right after it. `_` and the ends of the name are boundaries; a change of case is not one. So `test_get` and `get_returns_none` contain `get`, while `test_getter` does not; `test_Get` contains `Get`, while `GetUser`, `test_GetUser` and `TestGet` do not.
   - **Not places:** a reference the resolver left unresolved under the same name. It is counted in the completeness as `unresolved` (rule 46).
60. **`reachable <id>` (B2) answers who reaches the symbol:** `{"id", "reached", "by": [...], "from_outside", "files", "completeness"}`.
   - **`by`** has one entry `{id, file, line, kind}` per use that `orphans` counts (`crates/tool-orphans/src/orphans/counted_uses.rs`). That is every edge into the symbol except `contains` and `exports`, and except uses from inside the symbol's own lines. A guessed use is counted too: a same-named symbol may own it, and the completeness gives `name-only`.
     - `id` is the id of the innermost symbol that holds the use. It is `null` for a use at file level, such as an import or module-level code.
     - `line` is the line the index recorded, or the using symbol's first line when it recorded none.
     - `kind` is `test` when the using symbol is a test (rule 58), or when the use is at file level in a test file. Otherwise it is `call` for a `calls` or `instantiates` edge, and `reference` for any other edge.
   - **Reached with no caller in the index.** These are the symbols `orphans` never reports (`crates/tool-orphans/src/orphans/classify.rs`).
     - An entry point (`is_entry.rs`), such as `main` or a Python dunder method, is reached from outside: the runtime calls it.
     - An implementation (`member_check.rs`) of an interface, trait or protocol member is reached. When the member is in the index, `by` also names that member, with kind `reference`. When it is not in the index, as with Rust's `Display::fmt`, the caller is outside and `from_outside` is true.
     - A constructor of a type that is used is reached, and `by` also lists that type's instantiations, each as a use above.
   - **`reached`** is true when `by` has an entry or one of those rules applies.
   - **`from_outside`** is true when one of these holds:
     - a use sits in a path the asker's folder does not hold and its base answers for (rule 11). That is outside the asker's working folder.
     - the asker's folder is sparse with no base (rule 3). A caller in a path it does not hold cannot be ruled out.
     - a use crosses a workspace boundary Ting knows: it sits in another Cargo crate of the crate graph the Rust resolver reads, or in another package of the workspace the JavaScript resolver reads (`workspaces`, `pnpm-workspace.yaml`, ohpm). Ting knows no other boundary. A file's unit is the deepest folder holding it that is a crate's folder or a package's folder, whatever the file's language; a file in none is in no unit, and a use from no unit into one, or the other way, crosses.
     - the symbol is an entry point, or an implementation of a member outside the index, as above.
   - **Visibility alone is not reach.** A `pub` or exported symbol with no use in the index is not reached, and not reached from outside. Ting has no record of callers outside the repository.
61. **`orphaned-by <id>...` (B3) answers which further symbols the set would leave unreached:** `{"ids": [...], "orphaned": [{id, name, kind, file, start_line, end_line}], "files", "completeness"}`.
   - The set, and every symbol inside a set member's lines, counts as deleted. A symbol is orphaned by the set when all of these hold:
     - it is not in the set and not inside it;
     - `orphans` counts at least one use of it, and every such use lies inside the set;
     - `orphans` would not exclude it as a test, an entry point, an implementation or a constructor of a type still used;
     - `orphans` would not call it guessed once the set is gone. That means no counted use outside the set is a guess, no failed reference outside the set names it, and no text outside the set and its own lines mentions it.
   - It is one step. Xiu repeats it until the set stops growing.
   - Each argument is looked up as rule 57 says. An argument that matches no symbol, or several, gives that `not_found` or `candidates` answer, and nothing else is answered.
62. **`module-path <file> <language>` (C1) answers how other files name that file's items:** `{"file", "hash", "language", "module_path", ...}`.
   - **Rust.** `module_path` is the file's module path from its crate root, written `crate::a::b`, as the Rust resolver walks the crate's `mod` declarations (`crates/resolve/src/rust/modules/`). A crate root's path is `crate`.
     - `"crate"` is the name other crates write for it: the `[lib]` target's `name` when the manifest sets one, else the package name with `-` as `_`, as Cargo names the library crate. It is `null` when the file's crate root is not the package's library root: a file in a binary's, an example's, a test's or a bench's module tree, which no other crate can name. The resolver names crates as Cargo does when it binds `use <crate>::...` across crates:
       - A crate is named by that same name, and only by it: when the `[lib]` name differs, the package-derived spelling does not resolve.
       - A dependent names a dependency by its key in `[dependencies]` when the dependency is renamed (`package = ...`); else by the dependency's own `[lib]` name when its manifest is on disk; else (a registry dependency with no manifest on disk) by its package name with `-` as `_`.
       - A change to a manifest's `[lib]` name is a change to its module configuration: the files that depend on it are resolved again, as any other such manifest change does.
     - `"parent"` is the file whose `mod` declaration makes it a module, or `null` for a crate root.
   - **Python.** `module_path` is the file's path made dotted below the longest root that holds it, out of the roots the resolver's module index reads (`resolve_base::import_path::PythonModuleIndex`, its project and local roots), such as `pkg.mod`. A package's `__init__.py` gives the package's name.
   - **A path not yet on disk** is answered as the module it would be once created, with `"hash": null`, by the same rules. For Rust, `parent` names the file where its `mod` declaration goes. In the crate root's own folder that is the crate root (`src/lib.rs`, or the root the resolver gives the file, such as `src/main.rs`). Below it, it is `<dir>/mod.rs` or `<dir>.rs`, whichever exists, and `<dir>.rs` when neither does. Xiu creates new files this way (its acceptance item A20).
   - **No module path.** A file with no module path, such as a Rust file no `mod` declaration reaches, answers `"module_path": null` and `not_found` in plain words.
   - `<language>` is Ting's name for the language (`rust`, `python`). A file that is on disk and that the index reads as another language answers `not_found` in plain words.
63. **`imports <file>` (C2) answers each import statement in the file, at any depth:** `{"file", "hash", "stale", "imports": [{line, text, names, from}]}`. A stale file past the time bound answers as rule 36 does, with no imports.
   - `line` is the statement's first line, and `text` is the whole statement as written, across lines.
   - `from` and `names` are as written: Ting does not resolve them. Spaces and line breaks inside a path or name are dropped, except the spaces around `as`.
   - **A path not on disk** inside the index root has no bytes, so it answers `"hash": null` and `"imports": []`.
     - Its language is the one the index would give it from its path. A language other than Rust and Python answers rule 57's `unsupported`, and a path Ting does not index answers rule 35's plain words with `"hash": null`.
     - A path the index held when the call began is caught up first (rule 57): `stale: false` once the catch-up removes its record, `stale: true` if the record outlasts the time bound (rule 33).
   - **Rust** (`use` and `extern crate`, `pub` or not):
     - `from` is the path before the last segment or the brace group, and is empty when there is none.
     - `names` lists each path below `from`, with nested groups flattened. For example, `use a::{b::C, d::{E, F as G}, self}` gives `from: "a"` and `names: ["b::C", "d::E", "d::F as G", "self"]`, and `use regex;` gives `from: ""` and `names: ["regex"]`.
     - A glob is `*`.
   - **Python:**
     - `from x import a, b as c` gives `from: "x"` (relative dots kept, as in `..pkg`) and `names: ["a", "b as c"]`.
     - `import a.b, c as d` gives `from: null` and `names: ["a.b", "c as d"]`.
     - A glob is `*`.
64. **`inline-check <id>` (C3) answers whether a function or method can be inlined.** Any other kind of symbol answers `unsupported` in plain words. A stale file past the time bound answers `stale: true` with its disk hash and nothing more (rule 36).
   - **`inlinable: true`** gives `body` and `params`.
     - `body` is the one expression the function returns, or its one expression statement, as written, without `return` and without a trailing `;`.
     - `params` lists each parameter in order as `{name, text}`. `name` is the name it binds: `self` and Python's `cls` included, and `null` for a Rust pattern. `text` is the parameter as written, with any type or default.
   - **`inlinable: false`** gives `reason`, the first that applies, in the contract's order.
     1. `defer`: the function is `async`.
        - Rust: the body binds a name with `let`, at any depth (the value then drops at a point inlining would move), or invokes a macro whose last path segment is `defer`.
        - Python: the body yields (a generator), or holds a `try` with `finally`, or a `with` or `async with`.
     2. `spawn`: the body calls a function or macro whose last path segment is one of these:
        - Rust: `spawn`, `spawn_blocking`, `spawn_local`, `scope`;
        - Python: `Thread`, `Process`, `Timer`, `start_new_thread`, `create_task`, `ensure_future`, `run_in_executor`, `submit`, `spawn`.
     3. `captures`: the function is declared inside another function or method, and its body reads a name that the enclosing one binds (a parameter or a local). Python's `nonlocal` also counts, and so does `global` in any function, nested or not.
     4. `multi-return`: the body returns from more than one place, or returns several values.
        - More than one place: a `return` inside the expression (other than the leading one), Rust's `?`, or a Python `return` inside a compound statement.
        - Several values: a tuple, Rust `(a, b)`, Python `a, b` or `(a, b)`.
     5. `side-effect-arg`: a call site passes an argument with side effects.
        - An argument has none when it is a literal, a name or path, a field, attribute, index or subscript of one, a borrow of one (`&x`, `&mut x`), or an operator applied to these. Rust's `()` and Python's `...`, `None`, `True` and `False` are literals.
        - A Python splat (`*xs`, `**kw`) or keyword argument (`k=v`) has side effects only when the expression it holds does.
        - Anything else has side effects: a call, a method or macro call, `await`, an assignment (Python's `:=` too), `yield`, a closure or lambda.
        - A call site whose arguments cannot be read counts as passing one with side effects. That is a place where the name cannot be found on its line, where no argument list follows the name as written, or where the argument list holds a parse error.
     6. `not-single-statement`: the body is not exactly one statement or expression, or its one statement is not an expression, so there is no `body` to give. A Python docstring that opens the body is not counted. A Rust tail expression, or one statement ending in `;`, is one statement.
        - Not expressions: Python's `pass`, `raise`, `assert`, `del`, `import`, `global` and `nonlocal`, its assignments (`x = 1`, `x += 1`, `x: int = 1`) and its compound statements (`if`, `for`, `while`, `try`, `match`); a Rust `let` or an item declared in the body; and a bare `return` in either language. Where an earlier reason also applies, it is the one given: `let` answers `defer`, and `global` and `nonlocal` answer `captures`.
        - In Rust, `if`, `match`, `loop`, `while`, `for` and a block are expressions.
   - **`call_sites`.** Both answers list the function's call sites, beside `files` and the completeness rule 45 gives. They are B1's `use` places that come from `calls` edges, each with `"side_effects": <bool>`, true when the call site passes an argument with side effects (reason 5). In an `inlinable: true` answer every call site has `side_effects: false`, since reason 5 would apply otherwise.

## Edges beyond the fork's

65. **A call written through a type's name is also a use of that type** (Bob, 2026-12-11, creator #25845). When the resolver binds a call written as a type's name, then a member (Swift `Type.member()`, Rust `Type::f()`, Python `Class.method()`), it records the fork's `calls` edge to the member and also a `references` edge from the calling symbol to the type, at the position of the type's name.
   - So `references` (rule 59) gives the type's name there as a `use` place, and `reachable` (rule 60), `orphaned-by` and `orphans` count it as a use of the type.
   - The `references` edge carries the confidence of the `calls` edge it comes with (rule 51), so a name-only call gives a type use that is marked and counted the same way (rules 49 and 50).
   - Only a written type name counts. `Self::f()`, `self.f()`, `cls.f()` and a call on a value (`obj.f()`) name no type and add no edge. A call the resolver left unresolved adds none either, and stays `unresolved` (rule 46).
   - **Against the fork.** The fork links only the member: Swift members declared on the type get no type edge, and Rust `Limits::new()` links `new`, never `Limits` (fork test #2328). This is a deliberate difference and a row in parity's known differences.

## Answers for Xiu: comments (accepted, not built)

66. **`comments <file>` (D1) answers every comment in the file, so Xiu can strip comments across a codebase** (Bob, 2026-12-11, creator #25768). Accepted, not built: no lane builds it until an order names it.
   - The answer is `{"file", "hash", "stale", "comments": [{start_byte, end_byte, start_line, end_line, kind, directive, licence_header}]}`. It follows rule 57 as a Part C answer does: the command `ccting comments <file>`, the MCP tool `comments` (an eleventh tool beside rule 57's ten, once built), its file argument read as rule 63 reads one, and its state and completeness. A stale file past the time bound answers as rule 63 does, with no comments.
   - The spans come from the parser Ting indexes the file with, the one `parse-check` uses: every comment node the grammar gives, in file order. `start_byte` and `end_byte` are byte offsets into the file as Ting read it, end exclusive, and cover the whole comment, its markers included.
   - **`kind`** is `doc` for a documentation comment as its language writes one (Rust `///`, `//!`, `/** */`; Swift `///`; Java, Kotlin and JavaScript `/** */`), `block` for any other comment with an opening and a closing marker, and `line` for one that runs to the end of its line. A Python docstring is a string, not a comment, and is not listed.
   - **`directive`** is true for a comment a program reads: a `#!` first line, a source encoding line (`# -*- coding: ... -*-`), a build or compiler line (`//go:build`, `// +build`, `//go:generate`), and a tool's suppression or pragma (`eslint-`, `@ts-`, `noqa`, `type: ignore`, `pylint:`, `rubocop:`, `NOLINT`, `swiftlint:`, `clang-format`, `prettier-ignore`). The list is one table in the code, and a marker found missing is added there.
   - **`licence_header`** is true for each comment in the first run of comments in the file (after a `#!` or encoding line, with only blank lines between them) when that run names a licence or a copyright: `SPDX-License-Identifier`, `Copyright`, `(c)` or `License`, in any case.

## A unit's interface, from the index (accepted, not built)

67. **`ccting interface <unit>...` prints the public surface of the units named, from the index** (Bob, 2026-12-11, creator #26002: one written document per repo; a zone's promises are sections of its SPEC, and its names and signatures are generated). Accepted, not built: no lane builds it until an order names it, after 1.0.0.
   - **A unit** is a crate or package as rule 60 reads them (a crate's folder, a package's folder), named by its name or its folder. A zone is given as the units it owns, several at once; "other units" below are those not named.
   - **Public items.** Every item the unit exposes, with its signature as written (the declaration's text up to its body), grouped by module, in path order:
     - Rust: `pub`, but not `pub(crate)`, `pub(super)` or `pub(in ...)`, and reachable from the crate root;
     - Swift: `public` or `open`;
     - Python: a module-level name with no leading underscore, or one listed in the module's `__all__` when it has one.
     - Other languages answer `{"unsupported": "not supported for <language> yet"}` for their units, as rule 57's languages do.
   - **Who relies on each item.** For each public item, the uses from other units, from the same edges `reachable` counts (rule 60), each with its file and line. A public item no other unit uses is listed as a candidate to narrow.
   - **Spec sections.** When the repo's SPEC sections carry stable ids (a `{#<id>}` at the end of a heading or of a rule's bold lead), each item names the section whose text names it in backticks. The answer also lists the public items no section names, and the sections that name an item the unit no longer has.
   - **What it cannot see.** Items a macro or a build script makes are not in the index. The answer names each file and macro call it passed over for that reason, and gives its completeness as rule 45 does, with rule 46's reasons, rather than leaving them out silently.
   - **Deterministic.** The same index gives the same output, byte for byte, so the difference between two runs is exactly the interface change. `--diff <base> <head>` gives that difference directly, from the indexes of the two revisions (rule 11's copies or layers).
   - **Nothing is committed per change.** The docs pipeline writes the output to a file marked generated, at release only.

