# Server lane (`crates/{host-lock,server-core,server-host}/src`, `crates/{cli,cli-botlink,cli-host,cli-index,cli-nav,cli-support}/src`)

## Purpose

The server lane supplies Ting's MCP transport, session policy and command-line entry points.
It connects an agent's newline-delimited JSON-RPC session to indexed projects and to the separate
index builder. It does not implement graph queries, parsing, resolution or index writes.

This is a current-state guide, not a declaration of full fork or server-spec parity.
The product contract is `docs/SPEC-ting-server.md`; the mission is
`docs/MISSION-tessera-2026-10-30.md`.

## Boundary

- **Owns:** `crates/{host-lock,server-core,server-host}/src/`, `crates/{cli,cli-botlink,cli-host,cli-index,cli-nav,cli-support}/src/`, `crates/tessera/tests/server/`, `crates/tessera/tests/cli/`; since TS-WALLS (Bob, 2026-11-20) also `crates/cli/`, `crates/tessera/src/`, `crates/tessera/Cargo.toml`, `crates/tessera/tests/validation/main.rs`, `crates/tessera/tests/validation/install_check.rs` and `crates/tessera/tests/validation/server/`.
- **Tools seam:** `server::protocol::Tool` supplies a descriptor and handler; the tools lane supplies
  the registry and concrete indexed-project handles. Session admission and listing belong here.
- **Builder seam:** `server::builder::ProjectBuilder` is the server-facing interface; the concrete
  adapter delegates to `sync::BuilderClient`. Queues, watchers, copying and index writes belong to sync.
- **Storage seam:** server project handles are shared read-side resources, not database writers.
  Store and search implementation details stay with their owning lanes.
- **Shared policy:** repository discovery and path operations use `crates/shared/src/git/`.
- **Outside this lane:** crate-root configuration, the vendored kernel, installation and harness
  deployment. The harness supplies focus and deploys the optional hook; the server is not codeteam-specific.

## Public surface

The module bridges, `crates/server-host/src/lib.rs` and `crates/cli/src/lib.rs`, are the export maps.
The useful seams are deliberately smaller than the list of implementation files:

- `protocol::{Session, serve_lines}`: one session's JSON-RPC dispatch and line transport.
- `protocol::{Tool, ToolRegistry, ToolCall, SessionCall, ToolResult}`: tools register implementations of `Tool`;
  `ToolCall` carries guarded arguments, absolute project path, anchor, focus and shared project table.
  `SessionCall` separately carries borrowed opaque session state, trusted builder presence, the session's
  own `ToolAllowlist`, an optional fresh-sync handle, an optional CLI index root and the CLI's data folder
  (`cli_folder`, set with `with_cli_folder`) and an optional `SavingsSession` (`savings`, set with `with_savings`).
- `savings::SavingsSession` (`server_core::savings`): a session's tokens-saved state (`counts`, `line_on`, `credit`,
  `record`; spec rules 24-30), lent to a tool through `SessionCall::savings`. Nothing lends one in 1.0.0, so
  `savings` is `None` in every call.
- `protocol::{FreshSync, FreshSyncError}`: the handle a tool uses to have the builder hold a root (`hold`) and sync
  it on demand (`sync_now`, or `sync_within` and `sync_racing` to return by a bound when the handle can race its
  sync, `sync_racing` handing back a sync still running), or to have named root-relative paths
  synced and get the builder's `PathsSync` (`sync_paths`: accepted, refused with reasons, and how many files were
  added, changed or removed; the default answers `NoBuilder`), and why it did not sync.
- `server_core::protocol::{CliCommand, CliCommandCall}` and `ToolRegistry::{register_cli_command,
  cli_command_names}`: a CLI-only command the server answers for `ccting/cliCommand`, registered by name;
  `cli_command_names` lists the registered names in registration order. `CliCommand::picks_its_own_index` (default
  false; only prompt-hook) and `own_index_root` let a command pick its index root itself (see
  `ccting/cliCommand` below).
- `engine::Engine`: registry, open projects and optional builder shared by sessions.
- `projects::{OpenProjects, ProjectOpener, ProjectOpenerIn, ProjectHandle, folder_key}`: open-on-demand table and
  handle contract; `folder_key(root, folder)` is a request folder's key at a root, None when it is the server's own.
  `ProjectHandle::root` identifies the canonical root; dropping the last reference closes the handle. Rows are keyed
  by canonical root and data-folder key; key None is the server's own folder (the process's `CCTING_DIR`), and a
  request's unset folder is the store's default folder, never the server's environment. `OpenProjects::open_in` and
  `release_in` act on the row of the folder a request names; `with_opener_in` gives the table a `ProjectOpenerIn` for
  folders other than its own (without one, such an open is refused); `with_release_hook_in` tells a hook each released
  root with its folder key. `release_fenced_in(root, folder, work)` releases that row, then runs `work`, opening none of
  that root and folder until `work` returns (an `open_in` meanwhile waits).
- `builder::{ProjectBuilder, BuilderOnDemand, BuilderFreshSync}`: `ensure`, `freshness`, `run_maintenance`, `sync`,
  `sync_paths`, `seed`, `register`, `catch_up_layer`, `init`, `index`, `remove_index`, `release`, `stop`; `release` and
  `stop` return no outcome. `init`, `index` and `remove_index` take the request's data folder; `BuilderOnDemand` sends
  them to `BuilderClient::init_in`, `index_in` and `remove_index_in` and waits with no timeout.
  `init_with_progress` and `index_with_progress` are `init` and `index` that hand each build progress report
  (`builder::BuildProgress`) to a callback in order, before they return; by default they call `init` / `index` and
  report nothing, and `BuilderOnDemand` sends them to `BuilderClient::init_in_with_progress` and
  `index_in_with_progress`. `ensure_in`, `freshness_in`, `sync_in`, `sync_paths_in`, `seed_in` and `release_in`
  are the same operations in a folder key (`server_core::projects::folder_key`: None the server's own folder, a name
  another); their defaults ask the plain form for None and cannot help for a name. `BuilderFreshSync::new_in(builder,
  folder)` is a fresh-sync handle in that folder key. `sync` answers
  `Option<Result<Option<SyncAnswer>, WatchSyncError>>` (`Ok(None)`: another writer process owns the root);
  `BuilderOnDemand` sends it to `BuilderClient::sync_result`. `sync_paths` answers `None` by
  default; `BuilderOnDemand` sends it to `BuilderClient::sync_paths` and waits with no timeout, as `sync` does.
  `BuilderFreshSync` lends a shared `ProjectBuilder` to a tool as its `FreshSync`; `sync_now` and `sync_paths`
  translate the builder's answer (no builder is `NoBuilder`, a held writer lock is `LockContended`, any other error
  is `Failed`; `sync_now` counts the files the sync added, modified or removed, 0 for a root another writer owns; a
  `sync_paths` answer passes through unchanged); its `sync_within` runs the sync on its own thread and
  answers `Failed` when the builder has not answered by the bound, leaving the sync running on the builder. The
  adapter starts sync's client lazily, not during MCP initialization.
- `anchor::{resolve_repo_anchor, session_call_guard}`: launch-root discovery and required-path guard.
- `anchor::{nearest_index_root, select_index_root_for_call}`: shared schema-aware index discovery and
  builder-aware selection, the only copy: CLI and server selection, tool-grep and tool-support use this public
  server helper. The unsafe index-root refusal is `::shared::unsafe_index_root_reason`
  (crates/shared/src/sensitive_path/), which cli-index's `run_init` and `run_index` call (#8476).
  `anchor::nearest_index_root_in(path, folder)` is the same walk for the data folder a request names (unset or blank
  is the store's default folder), never the server's own environment; `select_index_root_for_call_in` is the
  selection in such a folder. `server_data_folder` is the folder the server process's own `CCTING_DIR` names,
  and `same_data_folder` whether two folder names resolve to one folder at a root. A request's folder key at a root
  is `server_core::projects::folder_key` (None: the server's own folder).
- `focus::{normalise_focus_args, session_focus_entries}`: launch validation and stored session focus.
- `allowlist::ToolAllowlist`: per-session listing and call policy, not tool implementation.
- `daemon::{Daemon, ServerPaths, ClientHello}` and `control::{request_project_release, request_project_seed,
  request_project_sync, request_project_init, request_project_index, request_project_uninit,
  request_project_register}`: local shared server lifecycle, session handshake, and the external project-release,
  register (`ccting/projectRegister`: has the server's builder register a root over a base), and seed, sync,
  init, index and uninit requests. The last five are the CLI's `ccting/indexWrite` ops, with the CLI's
  `CCTING_DIR` as `folder` for each (the key left out when unset), through the server's builder, reaching or
  starting the server. The server asks a seed or sync in the folder's key at the root (`folder_key`) and passes
  init, index and uninit the raw folder.
- `server_host::control::{reach_or_start_server, call_tool, ask_cli_command, ask_cli_command_quietly}` and
  `cli_support::{ask_server_tool, ask_server_command, command_state_dir, cli_data_folder}`: how a CLI command finds
  the state dir (`command_state_dir`), reaches or starts the server and sends its tool call (`ccting/cliToolCall`,
  `call_tool(state_dir, name, arguments, start, folder)`) or CLI-only command (`ccting/cliCommand`) on the control
  connection, with the data folder its raw `CCTING_DIR` names (`cli_data_folder`, None when unset).
  `CliIndexGate::uncovered(tool, start, index_root, folder, projects)` is given that folder. `ask_cli_command_quietly` is `ask_cli_command` with the
  launcher's notices off; the prompt hook uses it.
  `server_host::protocol::frame_awaits_reply` says whether the server replies to a frame.
- `cli_support::{command_help_row, commander_help_item, wrap_words, HELP_WIDTH}`: a command's row of the program help
  (`command_help_row`), one row of Commander's help (`commander_help_item`), word wrap (`wrap_words`) and the width
  of 80 (`HELP_WIDTH`); the Xiu commands' help is built from them.
- `daemon::{InstallStamp, install_changed_reason, install_changed_line, install_check_interval, arm_stop_signal,
  wait_for_stop_signal}`: the install check (see "Install check") and the stop signals. `arm_stop_signal()` installs
  the SIGTERM and SIGINT handlers; `run_server_process` calls it once the state dir is created and before the lock is
  taken, so a signal during startup is recorded rather than terminating the process, and the stop still removes the
  lock and socket. `wait_for_stop_signal(requested)` returns the signal recorded since arming at once, or
  `requested`'s stop reason. The handler on the first signal, and every return of the wait, restore `SIG_DFL` for
  SIGTERM and SIGINT; once restored, another such signal during shutdown terminates the process. Without arming
  first, a signal takes its default action. Off unix, arming does nothing and only a requested shutdown ends the
  wait.
- `hook::run_worktree_hook` and `cli_host::worktree_hook_command`: hook decision transport and command wrapper.
- `cli_host::prompt_hook_command(args, cwd, input: &mut dyn Read, glyphs, out, err) -> i32` and
  `cli_host::prompt_hook_command::PromptHookCliCommand`: the hidden Claude Code `UserPromptSubmit` hook (fork
  `codegraph.ts` :1694 at 4fdda779). `cli::run` dispatches `ccting prompt-hook` to `prompt_hook_command`
  (`run.rs`'s `run_prompt_hook`), passing stdin, or an empty reader when stdin is a terminal (the fork's `isTTY` check, :1701).
  After the kill switch, it forwards the payload to the machine server (`forward_prompt_hook`,
  `ask_cli_command_quietly`) and writes only the answer's stdout, nothing else ever, exit 0 (SPEC rules 42-44). The server
  computes it (`PromptHookCliCommand` -> `run_prompt_hook`, reading the index through its open-project table) and
  holds the root the hook's plan picks (`hook_plan`, made in `own_index_root` and kept for
  `answer` to take when the request matches, `plan_memo.rs`) under that root's anchor, as any command's
  (rule 39) when the request's data folder there is the server's own; rule 56's first-open sync applies then. Context comes only through store's location API, tools'
  `handle_explore` and `IndexedProject`, graph's `SymbolLookupHost` and search's `extract_prose_candidates`. The
  prompt hook writes nothing to the index (spec rule 40; `CCTING_EXPLORE_DEBUG` may still write its diagnostics
  file) and only reads whether the segment vocab is empty. On an index whose vocab is empty, a MEDIUM prompt gets no
  answer (the fork's `noop-vocab-empty`). The builder's sync fills the vocab.
- `cli_host::project_command(args, cwd, env: &ServeEnv, glyphs, out, err) -> i32`: `project
  list|seed|register|pin|unpin|remove` on the project registry of the state dir (fork `extension.ts` :35-72 and
  `worktree-lifecycle/cli.ts` at 4fdda779; `seed` as the fork's later `cli.ts` :97-155). `seed <path>` seeds the
  worktree, in the data folder `CCTING_DIR` names (rule 39), from its nearest indexed sibling through the running
  server's builder (`control::request_project_seed`), else through a builder it starts as `env.builder_program` (same
  folder); exit 0 indexed, 3 no sibling, 1 failed. `register` goes only through
  the machine server's builder (`control::request_project_register`), reaching or starting the server.
  `cli::run` dispatches `ccting project` to it (`run_project.rs`, with an empty directory when the working directory
  cannot be read). Help goes to `out` with 0, a parse failure to `err` with 1, both before the state dir is read.
- `cli::run`, `cli_host::{parse_serve_args, serve_command, ServeOptions}` and `cli_support::{ServeEnv, ServeMode}`:
  executable dispatch, launch options and injectable process environment. `ServeEnv::from_process` reads the real mode policy.
- `cli::run_cwd_command(command, args, cwd, glyphs, out, err) -> Option<i32>`: the working-directory commands
  (`status`, `checkpoint`, `unlock`, `version` and its flag spellings, `grep`, `blast`, `suspects`, `orphans`,
  `symbol`, `symbols-in`, `changed`, `references`, `reachable`, `orphaned-by`, `module-path`, `imports`,
  `inline-check`, `implementations`, `cycles`, `explore`, `context`) run on a given directory and streams; `None` for any other word.
  `cli::run` calls it with the process's directory, stdout and stderr. `version` prints `<version> (<commit>)`, the
  commit from `crates/cli-index/build.rs`: `TESSERA_BUILD_COMMIT`, else the first 12 characters of the checked-out
  commit, read through ccvcslib, else `unknown`.
- `cli_host::{install_command, uninstall_command, InstallEnv, InstallSystem}`: `install` places the binary at
  `~/.local/bin/<PROGRAM_NAME>` and no link, and wires the skills (`skills/ccting/SKILL.md`) and the `ccting` MCP entry
  into the detected claude, codex and cursor. The entry for Claude and Codex is HTTP, to
  `http://127.0.0.1:<port>/mcp` on the port recorded in `<state>/http-port` (install picks and records one when none is,
  `server_host::http::pick_free_port`), with the headers `Ccting-Launch-Dir`, `Ccting-Tools` and `Ccting-Session`:
  Claude's JSON entry is `{"type": "http", "url", "headers"}` with `${PWD}`, `${CCTING_MCP_TOOLS:-}` and
  `${CODETEAM_SESSION:-}`; Codex's TOML entry is `url` and `env_http_headers`, naming the variables `PWD`,
  `CCTING_MCP_TOOLS` and `CODETEAM_SESSION`. Cursor's entry, and every entry on Windows (install says so), runs
  `serve --mcp`, as does any entry when the state dir or port cannot be had (an error, exit 1). When an HTTP entry was
  written, install also registers a login service that runs `serve --mcp` as the one server, with
  `CCTING_DAEMON_INTERNAL=1` and `CCTING_STATE_DIR` set, in the state dir, logging to `<state>/server.log`, and
  restarts it: on macOS the LaunchAgent `com.codedaptive.ccting`
  (`~/Library/LaunchAgents/com.codedaptive.ccting.plist`, `RunAtLoad`, `KeepAlive`; `launchctl bootout`, `enable`,
  `bootstrap gui/<uid>`), on Linux the user unit `ccting.service`
  (`$XDG_CONFIG_HOME/systemd/user/ccting.service`, else `~/.config/systemd/user/`; `Restart=always`,
  `WantedBy=default.target`; `systemctl --user daemon-reload`, `enable`, `restart`). A detached server is stopped first,
  verified by its hello, so the service's server takes the lock. Install names the service and the checks:
  `ccting daemon`, `launchctl print gui/<uid>/com.codedaptive.ccting`, `systemctl --user status ccting`.
  `InstallEnv` carries `home`, `path`, `xdg_state_home`, `state_dir_var` (the raw `CCTING_STATE_DIR`), `xdg_config_home`,
  `current_exe`, `cwd`, `interactive`, `os` and `system`; `system` is an `InstallSystem` (`pick_http_port`,
  `stop_server`, `run`), injected so tests bind no port, stop no server and register no service. `install` retires a
  link an earlier install recorded, and an old binary an earlier install
  recorded at another path, each by uninstall's rules: removed and dropped from the record only while it is still
  what install placed; a changed or foreign file is left and keeps its record. An old binary stays while a recorded
  MCP entry or the login service still runs it, or when this run placed no binary. `--short-name` is gone. `uninstall`
  removes exactly what `install.json` records (in the default state dir, which `CCTING_STATE_DIR` does not move), in
  the order login service (stopped and unloaded), MCP entries, skills, links, binary, then the directories install
  created. A 0.1 install's manifest is not read (spec rule 0), so uninstall then finds none. `cli::run` routes both words
  to `cli::run_install(command, args, out, err) -> i32`, which reads the process's environment, terminal and stdin.
- `cli_index::index_maintenance_command`: injectable init/uninit/index/sync dispatch. Past their local refusals and
  checks, all four ask the machine server's builder (`control::request_project_init`, `request_project_index`,
  `request_project_uninit`, `request_project_sync`), reaching or starting the server; the builder does every
  data-folder write, and the CLI takes no lock and composes no store or index internals. It takes `terminal` (stdin
  is a terminal), which makes the ignored-repository offer interactive;
  that offer scans for ignored repositories and may write `ccting.json` in the CLI process.
  host-lock's `writer::*_at_database` and `*_at_path` forms tie `rebuild.pid`, `writer.pid` and the identity check to
  one selected database file (S-30); `try_acquire_writer_lock_at_path_in`, `with_rebuild_locks_at_database` and
  `is_rebuild_in_progress_in` take the caller's folder with its identity (None is the default folder), and the other
  root-based forms pass the process's own folder (`writer::process_index_folder`).
  `writer::rebuild_in_progress_in(root, folder) -> Option<RebuildInProgress>` reads `rebuild.pid` once and says which
  build holds it: `FirstBuild` (a live lock with no database, or a write count of 0: no job has finished, spec rule 52)
  or `OverFinishedIndex`.
- `cli_host::tool_forms::{symbol_command, symbols_in_command, changed_command, references_command,
  reachable_command, orphaned_by_command, module_path_command, imports_command, inline_check_command}` are the CLI
  forms of the Xiu tools of the same names (`crates/cli-host/src/tool_forms/xiu/`; the first three are also
  re-exported as `cli_host::{symbol_command, symbols_in_command, changed_command}`). Each sends its operands as typed
  (`module-path` takes `<file> <language>`, `orphaned-by` one or more ids, `changed` one or more paths) as
  `ccting/cliToolCall` from `--path` (default the working directory). `--json` prints the tool's object; the text
  prints the facts as lines (for `references`, `reachable`, `orphaned-by` and `inline-check`, then a `Files:` block
  when the answer lists files), then the completeness line (rule 45) when the answer carries one, then the `Stale:`
  lines, the `Folder:` line when the answer carries `folderRevision` (rule 55, symbol only), and the `Index:` lines
  (spec rules 53, 57).
  `cli_host::tool_forms::parse_check_command` is the CLI form of `parse_check`; `cli::run` reaches it, and
  `affected`, through `stdin_route` (`crates/cli/src/stdin_route.rs`), not `run_cwd_command`, since both take stdin.
- `cli_host::{grep_command, blast_command, suspects_command, orphans_command}(args, cwd, glyphs, out, err) -> i32`:
  the CLI forms of the grep, blast, suspects and orphans tools (`crates/cli-host/src/tool_forms/`). Blast, suspects
  and orphans send `blast`, `suspects` and `orphans` as `ccting/cliToolCall` from
  `--path` (default the working directory); the server answers from the nearest index at or above it, and for blast
  and orphans its `ToolFormIndexGate` refuses a start in a nested git repository the index does not cover. Orphans
  refuses a missing or empty `--base` with tools' `base_required` line before the server is asked, and prints a
  failed store read as `✗ <message>` (`orphans_answer`). Suspects reads `-h`/`--help` as a switch: it prints the
  help on stdout and exits 0, before `--limit` or `--edges` is checked or the server is asked. Grep is a `ccting/cliCommand` (`GrepCliCommand`), which
  calls `grep_index` and the grep formatters, since the CLI's exit codes must tell a bad pattern, a bad scope and
  zero hits apart; with `--path` the server opens that root only, with no upward walk; without it, the nearest
  index at or above the working directory. Grep answers from one state of the index (spec rule 54): after the hits,
  or after the zero-hit note on stderr, a blank line, a `Stale: <path>` line for each file of its hits that differs
  on disk, then the `Index:` lines (rule 53); `--json` adds `indexState`, and `staleFiles` when any file is stale. A
  read the index kept changing under is cut short, exit 0. Arguments are parsed commander-style; failures are one
  `✗` or `error:` line on stderr and exit 1, except that a grep argument error also prints grep's two usage lines
  after it.
- Partial folders in the CLI: the commands listed below carry tools' sign, since the CLI has no detector of its own;
  they ask tool-support's `is_partial_index`, `is_outside_folder` and `outside_folder_text` and write
  `PARTIAL_INDEX_SIGN`. The sign follows the index state: `is_partial_index` keeps its answer per state of the
  index, so it changes at the next index write after a sparse-checkout change. From a partial (sparse) folder, a successful text answer ends with the sign after a blank
  line on its own stream; a JSON answer gets the sign on stderr, so stdout stays parseable; an error or exit 1 never
  carries it. `write_partial_index_sign(answer, json, out, err)` (cli-support) writes it. Its callers are
  `signed_answer` (cli-nav `nav_commands/signed_answer.rs`: `node --json`, `query`, `implementations`, `callers`,
  `callees` and `impact`, after a clean write with status 0), `node_text_answer` (`node` text),
  `ContextCliCommand`, `write_grep_answer` (a zero-hit answer's sign follows the note on stderr), and
  `write_tool_form_result` (`blast`, `orphans`, and through `write_xiu_answer` `symbol`, `symbols-in` and `changed`)
  and `write_suspects_result` (`suspects`), which take a last content item equal to `PARTIAL_INDEX_SIGN` (added by
  tool-support's `append_partial_index_sign` to a successful answer of a `ProjectTool` from a partial folder) off the result and write
  it through `write_partial_index_sign`, placed by the command's JSON mode. `parse-check` carries no sign: its tool
  opens no project. `explore` and `files` write
  `PARTIAL_INDEX_SIGN` themselves, and the prompt hook's explore text carries it in front, since the hook's cap cuts
  the end. `checkpoint` carries no sign. `node --json` gives no outside-folder text, only
  `indexed: false`. A `files --filter` outside the folder answers `outside_folder_text` (exit 0); a grep `--in`
  outside it prints `✗ ` and `outside_folder_text`, exit 1; a graph command's `--file` that matches no definition
  gives `file_miss_note_text`, which for a file outside the folder gives `outside_folder_text` and says every
  definition of the symbol is shown instead.

## Current serve wiring

1. `crates/cli/src/run.rs` supplies `cli::registry::tool_registry()` (`crates/cli/src/registry/tool_registry.rs`)
   to `serve_command` and sets `ServeEnv::builder_program` to the current executable. The registry registers the
   tools served (the list is `docs/lanes/tools.md`, "Tools served"), the blast/orphans `ToolFormIndexGate` and the
   commands `ccting/cliCommand` answers.
2. `crates/cli-host/src/serve_engine.rs` builds the machine server's `OpenProjects` with an opener that, for the
   server's own folder, calls `open_indexed_project_over(root, layer_bases(...))` (a root with no overlay record
   opens as a plain index), and, through `with_opener_in`, `open_indexed_project_in` for a folder a request names.
   With a builder it also adds `with_open_hook`: before each open of a root the table does not hold in the server's
   own folder, outside the table's lock, it asks `ProjectBuilder::catch_up_layer` to catch up each stale layer within
   the fresh bound (`CCTING_FRESH_TIMEOUT_MS`); a layer still behind is opened anyway, and the read answers rule
   11's guidance. The builder release hook releases only rows in the server's own folder. It sets the table's pin check
   (`server_host::pinned_open::root_is_pinned` on its state dir's registry), so the idle close keeps a pinned root
   (fork tools.ts:3059 has no mode gate). The machine server also opens pinned projects ahead of a call.
   That opener supplies the tools lane's `IndexedProject`, not the server's test stand-in.
3. `crates/cli-host/src/serve_builder.rs` supplies `BuilderOnDemand` when a builder executable and usable state
   directory are available. It runs the executable's `builder` command through sync's `BuilderClient`.
4. A registered tool call first passes the path/anchor guard and allowlist check. The session asks
   the builder to ensure the project before invoking the handler, unless the anchor refuses the selected index
   (then it takes no builder hold). The handler chooses the index root
   and uses the shared project table; the server does not open a default project at initialization.
5. The engine's project-release hook delegates released roots to the builder. Machine-server shutdown runs
   `Engine::stop` (server-shutdown-freshness):
   - It closes the engine's projects and ends every status change-count measurement together
     (`crate::sync::end_freshness_measurements`, fork engine.ts:203-221), and returns only when both
     have finished.
   - The builder is stopped after that, by `run_server_process`, which owns it.
   - The detached server watches both stops with an 8 s backstop, including a hung freshness-worker join or builder
     supervisor join. On timeout it attempts to write `[Ting daemon] Shutdown did not finish within 8000ms; exiting anyway.`
     to stderr (`<state>/server.log`) and exits 0. A later server can clear a stale lock and reuse a stale socket path,
     subject to the usual takeover and filesystem checks. Eight seconds exceeds the builder client's 5 s stop wait
     and is shorter than `daemon --stop`'s 10 s wait; scheduling and earlier shutdown work also take time. The fork's
     proxy uses 20 s (15 s worker-start settle + 5 s); Ting has no query worker pool (S-66).
   - A concurrent second `Daemon::stop` returns at once without waiting for the first.
   - Every lib unit test that stops a daemon or engine holds `crate::sync::measurement_test_lock()` as
     its first statement, never inside a helper; the lock is not reentrant.
   - `Daemon::stop` stops the pinned opener, then joins the housekeeping timer, before the clients and the engine.
     The fork stops both too, in the other order (engine.ts:291 the timer, :294 the opener). An opener pass still waiting on the builder's `ensure` is never
     joined; its open then finds the table closed and `Engine::open_pinned` releases the builder's hold
     (server-project-pinned; the order is Orc #11707, which moved this from sync-pinned-open to the server lane).
     The HTTP listener stops after the socket clients are closed and before the engine: its accept loop is joined,
     so its port is closed, and its connections are shut (`HttpListener::stop`).

The detached machine server uses this builder wiring. The proxy (`serve_through_server`) opens no index and
starts no builder: its local session answers the handshake, `ping` and the listings at once. While the link is
still connecting, every other request waits; once it has failed, each gets a JSON-RPC -32603 error carrying why
(`LinkState.why`, set by `ProxyLink::fail`). A state dir that cannot be named is printed by `serve_command`, which
exits 1 before anything is served. An injected `ServeEnv` without `builder_program` serves existing indexes without
starting a builder.

## Commands and modes

These are the commands dispatched by `cli::run`, not every command the fork or mission names. A command the
machine server answers picks its index from the nearest index at or above the path in the data folder the CLI's
`CCTING_DIR` names (the request's folder):

| Command | Current behavior |
|---|---|
| `ccting --help` / `-h` / `help [command]` | `--help`, `-h` and bare `help` print `cli_support::program_help()` on stdout (commander's program help layout at width 80, every term padded to the longest term of the options and commands, with fork 4fdda779's description strings for its commands, except the `suspects` row, which carries rule 51's sentence (edge confidence is a ranking of how the edge was bound, not a probability) in place of the fork's ranking phrase; the commands listed are the shipped commands plus `orphans` and the ten Xiu commands (`symbol`, `symbols-in`, `changed`, `parse-check`, `references`, `reachable`, `orphaned-by`, `module-path`, `imports`, `inline-check`), then `install`, `uninstall` and `help [command]`; usage line from `PROGRAM_NAME`; the text already ends in a newline), exit 0, or 1 when stdout refuses the write; `help <cmd>` runs `<cmd> --help` (server-cli-program-help, with Orc's dispatcher arms). Each of the ten Xiu commands answers `-h`/`--help` (and so `help <cmd>`) with Commander's help on stdout, exit 0, before any server contact (and, for `parse-check`, before stdin is read): `Usage: <program> <term>` with the term from program_help's row, the row's description wrapped at 80 columns, and the options `-p, --path <path>`, `--json`, `-h, --help`. |
| `ccting serve --mcp` | Agent-facing stdio session, normally a proxy to the local machine server. |
| `ccting serve` | Writes explanatory configuration/tool text to stderr and returns 0. |
| `ccting daemon` / `ccting daemons` | Reports the server, with an `http:` line: `http://127.0.0.1:<port>/mcp` when the recorded port answers with this server's pid, else why sessions use the socket (no port recorded, the record unreadable, nothing listening, or the port held by another program); `--stop` requests a verified stop. |
| `ccting builder` | Runs the sync lane's builder process over stdio until stdin closes. |
| `ccting botlink ping\|list\|call\|rpc` | One local MCP operation per process, over the socket or with `--http [<url>]` over the server's MCP HTTP port. With no `--socket` and no `--http` URL it finds or starts the machine server, as every command does (spec rule 39); a given socket or URL is never started. `--http` with no URL waits up to 6 seconds for the server's port record. A server whose version (socket hello, or the HTTP `initialize` reply's `serverInfo.version`) is not this release is refused: `the Ting server on <endpoint> runs version <theirs>, not <ours>`, exit 1, and over HTTP the session it opened ends with one DELETE. JSON on stdout only, no banner; nothing on stderr, ever: every failure is `{"ok":false,"error":...}`, exit 1 (64 for bad arguments or a non-local address), except that an `rpc` reply carrying a JSON-RPC `error` is printed whole, exit 1; `call` exits 2 when the tool answered `isError: true`. |
| `ccting worktree-hook` | Reads a hook payload and emits one JSON line or nothing; exit 0. |
| `ccting prompt-hook` (hidden) | Reads the `{prompt, cwd}` payload; for a structural prompt with an index in reach prints a `<ccting_context>` block (explore answer, capped at 9,000 UTF-16 units, or a sub-project `projectPath` nudge), or, for a prose prompt whose words match indexed symbol-name segments, a `<ccting_context>` list of those symbols (MEDIUM), else nothing; from a partial folder the explore answer starts with `PARTIAL_INDEX_SIGN` and a blank line, so the cap never cuts it; exit 0 on every failure. Writes only that context on stdout: no launcher notice, warning or other stderr line, whatever fails. `-h`/`--help` print commander's help; an unknown option or an argument is refused with commander's error line on stderr, exit 1. |
| `ccting project list\|seed\|register\|pin\|unpin\|remove` | `list [-j]` prints the registered projects: `-j` one object `{"projects": [...]}` (`{"projects": []}` when there are none; it reads no index, so it has no `completeness` or `indexState`), text one line each (`<root>  <flags>  registered <time>`, then `  repo <common dir>` when it has one) or the info line `No registered projects.`; `register <folder> --base <base> [--kind overlay\|index]` asks the machine server on its control connection (`ccting/projectRegister`), reaching or starting it (rule 39); the server's builder checks the base (spec rule 11), records the folder's git common dir and registers the folder over the base, as an overlay unless `--kind index`, and never pins it; a folder or base that does not exist, a refusal (the builder's message) or a server it cannot reach is exit 1; `seed <path>` seeds the worktree, in the data folder `CCTING_DIR` names (rule 39), from its nearest indexed sibling through the server's builder when a server runs, else its own builder (same folder; exit 0 indexed, 3 no sibling, 1 failed); `pin <path>` registers the index root and sets its pinned bit; `unpin <path>` clears it; `remove <path>` unregisters and deletes nothing. A path that does not exist is refused by `pin` with exit 1, and one that is not a folder by `seed`; an unregistered path to `unpin` or `remove` is an info line, exit 0. |
| `ccting init [path]` | Creates and indexes that exact project by default; `--index` is an accepted no-op. |
| `ccting index [path]` | Recreates the full index; an explicit uninitialized path is refused, never redirected to its parent. |
| `ccting sync [path]` | Asks the machine server's builder to sync the project, reaching or starting the server; the CLI never writes the index itself. Prints the builder's summary. A failed request is `Failed to sync: <message>`, and a project with no index `Ting not initialized in <path>`, each exit 1. `--quiet` suppresses output and errors; the `CCTING_NO_DAEMON` line is still written (spec rule 42). |
| `ccting uninit [path]` | Confirms, then removes the selected data directory and its owned git sync-hook blocks; `--force` skips confirmation. |
| `ccting node\|files\|callers\|callees\|impact` | The fork's navigation commands (server-cli-nav), with commander's flags, answered by the machine server from the nearest index at or above `--path`: `node` text sends `node` (`ccting/cliToolCall`), the rest `ccting/cliCommand` (`NavCliCommand`). `callees` text ends with one blank line, the completeness line when there is one, the `Stale:` lines and the `Index:` lines (spec rule 53), and its `--json` adds `completeness` when there is one, `indexState` and, when any, `staleFiles`; that completeness is rule 56's `incomplete-index` alone, only from an unfinished or unrecorded index, since `callees` is not a rule 45 answer; a symbol not found is the not-found line with the same end lines, or under `--json` one object of `message` and those members; `callers` is below. `impact` answers through `impact`'s JSON: `--json` prints the tool's object; text is the fork's form with `[reached only through uncertain edges]` marks, then the completeness, `Stale:` and `Index:` lines; an empty radius says where it looked (spec rule 47): after the heading, `No impact found in the index for "<symbol>"`, or among several definitions a dim `  (no impact found in the index)`; `callers` and `callees` say the same of an empty list (`No callers found in the index for "<symbol>"`, `  (no callees found in the index)`); a non-numeric `--depth` leaves the tool's default. `files` text ends with a blank line, the completeness line when there is one (rule 56's `incomplete-index` alone, from an unfinished or unrecorded index), the `Stale:` lines and the `Index:` lines; `files -j` prints one object, `{"files": [...]}` (entries in the fork's field order: `path`, `isTest`, `language`, `nodeCount`, `size`, `errors`) then `completeness` when there is one, `indexState`, and `staleFiles` when a listed file is stale. Nothing indexed, and a `--filter` that matches nothing outside the partial folder, are guidance: the info line then the same end lines, or under `-j` one object of `message` and those members; a filter that matches nothing else is the info line and the end lines in text, and under `-j` the object with an empty `files`. `node -f <file> --symbols-only -j`/`--json` prints one JSON object `{path, indexed, symbols: [{name, kind, qualifiedName, startLine, endLine}]}`: every symbol of the file except file, import and export nodes, in start-line order, no row cap (`--limit`/`--offset` ignored); the file is looked up as the text form does; no match gives `indexed: false` and `[]`, exit 0; several matches exit 1; `--json` without a file or `--symbols-only` exits 1; node's help and its text form are the fork's, unchanged, except that from a partial folder `node` (text, and `--json` on stderr) and `files` (text, and `--json` on stderr) end with `PARTIAL_INDEX_SIGN`, and a `files --filter` that matches nothing outside the folder prints `outside_folder_text`; numeric flags give the fork's result for every input; `-h`/`--help` print commander's help on stdout, exit 0. |
| `ccting implementations <symbol>` | The fork's `implementations` (server-cli-implementations, fork `codegraph.ts` 4fdda779:2898-3006) through `cli_nav::nav_commands::implementations_command`, answered by the machine server (`ccting/cliCommand`) over graph's `build_type_hierarchy(.., false)` and `is_test_code`: each definition's subtypes with relation, location and `[test]`/`[synthesized]` tags; `-p`, `-f`/`--file`, `-d`/`--depth` (1-6, default 1), `-j`/`--json`; an unknown symbol or a non-type is an info line followed by the end lines (the completeness line when there is one, `Stale:`, `Index:`), or under `--json` one object of `message` and the state members (`completeness` when there is one, `indexState`, `staleFiles` when any; rule 53), exit 0; a found answer ends with the same end lines, and its JSON carries the same members after the fork's object. The completeness is rule 56's alone: `incomplete-index`, only from an unfinished or unrecorded index (`implementations` is not a rule 45 answer); uninitialized or failure exit 1. With `--file`, a miss outside a partial folder gets the outside-folder note (`file_miss_note_text`): `outside_folder_text`, then `Showing all definitions of "<symbol>" instead.`; a miss inside it gets the no-match note. From a partial folder an exit-0 answer carries the sign through `signed_answer`. |
| `ccting cycles [path] [-j, --json]` | The fork's `cycles` (server-cli-cycles, fork 4fdda779 `src/bin/codegraph.ts:3148-3199`) over graph's `find_circular_dependencies`: groups of files that import each other, at most 12 files shown per group (`--json` prints `{count, cycles}` with all of them, then `completeness` (rule 56's `incomplete-index` alone, only from an unfinished or unrecorded index), `indexState`, and `staleFiles` when a file in a cycle is stale; the text ends with a blank line, that completeness line when there is one, the `Stale:` lines and the `Index:` lines); "No circular imports found" exits 0, any cycle exits 1 after the whole report, a project without an index exits 1 with "Ting not initialized in <path>", and a failed open, read or close exits 1 with "cycles failed: <msg>", both on stderr. Entry `cli_nav::nav_commands::cycles_command`; the machine server answers (`ccting/cliCommand`). |
| `ccting status [path]` | The fork's status (4fdda779), answered in the machine server (`ccting/cliCommand`, `StatusCliCommand`) on the nearest initialized index at or above the path, opened through the server's open-project table; the CLI never opens or probes the index, and prints the not-initialized answer (exit 0) when the server finds none. It reads the store's counts, WAL size and heal threshold, and the unbounded inline change count (`count_changes_since_index`); `-j`/`--json` prints one JSON line; the Backend line and `backend` value use the MCP status's Ting wording (known-differences row 10); the Journal line and `journalMode` print `wal` without reading the mode in effect; `--strict` is not accepted. The JSON shows every key of the fork's, including `parsedFilesByLanguage` and `unparsedLanguages`. Not shown in text: the build stamps, the fork's index-state, re-index and framework warnings, health and parsed counts; "Index is up to date" does not check health. When a layer is not complete, the text has the completeness line and the JSON a `completeness` member after `index`. The text ends with one `Index: <revision> write <count>` line per layer; `-j` ends with `indexState`. No `Stale:` lines: status reports counts, not files. |
| `ccting checkpoint [path] [--fresh] [-j, --json]` | The fork's `checkpoint` (server-cli-checkpoint, fork 4fdda779 `src/extensions/host/fresh/cli.ts` `runCheckpointCommand`) over tools' checkpoint, answered by the machine server (`ccting/cliCommand`, `CheckpointCliCommand`); exit 0 fresh, 3 not fresh, 1 on error. `--fresh` syncs only through the server's builder: it has the builder hold the root, then syncs until nothing is pending or `CCTING_FRESH_TIMEOUT_MS` passes, retrying a held writer lock to that bound; a sync still running then is waited for after the checkpoint is printed, up to `CCTING_FRESH_SETTLE_TIMEOUT_MS`. No builder or a failed sync exits 1; nothing syncs in process. The text ends with the `Index:` lines (no `Stale:` lines); `-j` ends with `indexState`. |
| `ccting explore <query...> [-p] [--max-files <n>]` | The fork's `explore` (server-cli-explore, fork 4fdda779 `codegraph.ts:1586`): `cli_nav::explore_commands::explore_command` sends `explore` (`ccting/cliToolCall`) and prints the server's answer (no session, so `node` is not offered as a follow-up, as the fork's default surface); exit 1 on an error answer; from a partial folder a non-error answer ends with `PARTIAL_INDEX_SIGN` after a blank line. A NaN `--max-files` is left out (the handler's default). `--fresh`/`--checkpoint` are not served (unknown option), as for `query`. |
| `ccting symbol <symbol>` / `symbols-in <file>` / `changed <paths...>` [-p] [--json] | Xiu Part A (spec rules 32, 38, 57). The machine server answers `symbol`, `symbols_in` and `changed` (`ccting/cliToolCall`). `--json` is the tool's object plus a newline. Text: the symbol's place, hash and source as the file's lines; a file's symbols one per line; `Accepted:`, `Refused:` and `Changed:` lines. Then a `Stale:` line per stale file, then, for a symbol answer that carries `folderRevision` (rule 55: read before the folder's catch-up finished, misses included), one `Folder: <revision>` line (`Folder: no revision` when null), then the `Index:` lines, read from the answer's `indexState` and `staleFiles`, which the tools add to every JSON answer (spec rule 53); `changed`'s plain-words answers (no builder, or a builder failure) name no state. A miss or a refused path exits 0; bad arguments exit 1 before the server is asked. |
| `ccting references <symbol>` / `reachable <symbol>` / `orphaned-by <symbols...>` / `module-path <file> <language>` / `imports <file>` / `inline-check <symbol>` [-p] [--json] | Xiu Parts B and C (spec rules 57-64), answered by the machine server through `ccting/cliToolCall`. `--json` is the tool's object. Text gives the facts as lines; an empty list says what was searched (rule 47: `No places found in the index`, `No uses found in the index`, `No orphaned symbols found in the index`, `No call sites found in the index`, `No import statements found in <file>`); then, for `references`, `reachable`, `orphaned-by` and `inline-check`, a `Files:` block (`  <file>  hash <hash>` per file) when the answer lists files; then the completeness line when the answer carries one, and the `Stale:` and `Index:` lines. A miss exits 0; bad arguments (a missing operand, an extra one, an unknown option) exit 1 before the server is asked. |
| `ccting parse-check [-p] [--json] <path>` | The CLI form of `parse_check` (`cli_host::tool_forms::parse_check_command`, routed by `crates/cli/src/stdin_route.rs`). It reads all of stdin (invalid UTF-8 bytes as U+FFFD) and sends it as `content` with `path` as typed, as `ccting/cliToolCall` from `--path` (default the working directory); the server answers from the nearest initialized index at or above it, and with none there the CLI prints `✗ no Ting index at <start>` with the advice to run init, exit 1. `--json` is the tool's object: `{"parses":true}`, `{"parses":false,"errors":[{line,col,message}]}`, or `{"parses":false,"errors":[],"unsupported":"<words>"}`. Text: `<path>  parses`, `<path>  does not parse` then `  <line>:<col>  <message>` per error, or `<path>  no check: <words>`; no `Stale:` or `Index:` lines, since the answer names no index state. `-h`/`--help` prints parse-check's help on stdout, exit 0, before stdin is read. Bad arguments or an unreadable stdin exit 1 before the server is asked; every answer exits 0. |
| `ccting context <task...> [-p] [-f markdown\|json] [-n <max-nodes>] [--no-code]` | The fork's `context` (fork `codegraph.ts:1631`, `ContextBuilder.buildContext` `context/index.ts:284`): the server's `ContextCliCommand` (`ccting/cliCommand`) composes tools' `find_relevant_context`, `build_task_context` (code from `node_code`) and the markdown or JSON formatter, with the call-paths section and, on low confidence, the low-confidence note. The markdown ends with a blank line, a `Stale:` line per stale file and the `Index:` lines; `-f json` adds `indexState` and, when any file is stale, `staleFiles`. |
| `ccting affected [files...] [-p] [--stdin] [-d <depth>] [-f <glob>] [-j] [-q]` | The fork's `affected` (fork `codegraph.ts:3018`): `affected_command` (takes stdin for `--stdin`) sends `ccting/cliCommand`; the server's `AffectedCliCommand` normalizes the paths, walks graph's `get_file_dependents` breadth-first to `--depth` (default 5; NaN unbounded), and keeps `shared::is_test_path` files or the `--filter` glob's (globset, with picomatch's rewriting; extglobs and `!` negation are not supported). Text opens with `Tests reached through the code graph, not tests shown to cover the change.` and ends with the completeness, `Stale:` and `Index:` lines; `--json` carries `basis`, `completeness`, `indexState`, `staleFiles` (when any) and `uncertainTests` beside `affectedTests` when any entry was reached only through uncertain edges; `--quiet` keeps stdout to the entries and sends the uncertain marks, the completeness line, `Stale:` lines and `Index:` lines to stderr. |

`init` accepts `-f`/`--force`, `-v`/`--verbose`, `-y`/`--yes` and legacy `-i`/`--index`.
`index` accepts `-f`/`--force`, `-q`/`--quiet` and `-v`/`--verbose`; quiet wins over verbose
but does not hide admission/release refusals. Init and index refuse a filesystem root, home or a parent
of home unless forced. Init repairs an empty or schema-less database but leaves proven foreign bytes alone.
Bare `index`, `sync` and `uninit` walk upward through the schema-aware shared root helper; init and
explicit index paths never do; bare `status` and `checkpoint` walk upward the same way.
`--color`/`--no-color` are stripped from any argv position for every command before dispatch (fork `codegraph.ts:176`); no
ANSI is written and `NO_COLOR`/`FORCE_COLOR` are ignored.

`query` is dispatched (server-cli-nav-entries, fork `codegraph.ts` 4fdda779:1493):
- **The search.** It runs `search_nodes_js_limit(search, kinds, parseInt(--limit || 10) + 1)`. Generated files come last, and the list is cut at the limit.
- **State lines.** The text ends with a blank line, the completeness line when there is one (rule 56), a `Stale:` line per stale result file and the `Index:` lines (spec rule 53).
- **`--json`.** It prints one object on stdout: `results` (`search_results_json`'s array, entries unchanged), then `completeness` (rule 56's `incomplete-index` alone, only from an unfinished or unrecorded index), `indexState`, then `staleFiles` when a result file is stale; the truncation line goes on stderr. A search error prints `Search failed: <msg>` and exits 1.
- **An unknown `--kind`** searches the text's `kind:` filters when it has any. Otherwise it answers no results (S-68).
- **A refused limit with an unknown `--kind`.** With no text kind, a NaN or Infinity limit is an ignored test carrying the fork's `Search failed: datatype mismatch` until tools-search-raw-kind.

`node --offset` passes `parseInt` to `handle_node_js_offset`, Infinity included (`offset Infinity is past the end`).

An MCP number beyond f64 (an `offset` of `1e400`) is a JSON-RPC parse error, known difference 16 (S-70). server-node-offset-wire is dropped. The offline proxy's silence on an unparsable line is server-offline-proxy-parse-reply (#5887).

`ccting callers` lists each caller at its call-site lines (server-cli-callers-call-sites, fork 4fdda779
`codegraph.ts:2642-2690`):
- **Text rows.** Up to 10 call-site lines, then `, +N more` (`format_call_site_lines(&call_site_lines(..), 10)` over the row's own edges from `GraphTraverser::get_call_sites`). A row shows the declaration line when no edge has a line.
- **Self-calls.** A symbol that calls itself is a row of its own, marked ` (calls itself)` before any ` [kinds]` bracket.
- **Callees.** `ccting callees` keeps each callee's declaration line.
- **`--json` rows.** Every row, in `definitions[].<direction>` and in the top-level union, is the cliNode fields plus `relationships`, `lines` (every call-site line, uncapped) and `recursive`.
- **Edges.** Rows carry no `edges`. Each site's edge is in `definitions[].edges`, filtered to the rows shown (K-40).
- **The union.** Its `lines` and `recursive` combine every definition.
- **Unlinked callers.** When a definition shows no callers, the text answer ends with a blank line and the MCP
  callers answer's note on failed references with the definitions' name (`unlinked_reference_sites`,
  `unlinked_callers_note` from tool-support); none when no failed reference carries it. Not in `--json`.
- **State lines.** The text ends with the completeness, `Stale:` and `Index:` lines (spec rules 45, 53);
  `--json` ends with `completeness`, `indexState` and, when any, `staleFiles`. `callers -j` on a symbol not found
  answers `{message, completeness, indexState}`.

Full index (`index`) is a request to the machine server's builder (`request_project_index`, `ccting/indexWrite`
op `index`, with the CLI's `CCTING_DIR` as `folder`, and `quiet`). The server holds the root in that folder fenced
(`release_fenced_in`) until the builder answers; the builder takes `writer.pid`, discards and rebuilds, and, unless
quiet, writes `errors.log`. Init (`request_project_init`) and uninit (`request_project_uninit`, also fenced) are the
same kind of request. The CLI takes no lock; a refusal (rebuild in progress, held writer) is the returned failure and
nothing is deleted. Sync takes no lock either: it is a request to the builder in the CLI's folder
(`request_project_sync`). No server is
stopped.

Init and index print the build's progress as the server streams it (`control_request_with_progress`). `init` prints
the "Initialized in" header, a dim rail line and the fork's phase lines (`Scanning files...`, `Parsing code...`,
`Resolving refs...`, `Linking dynamic dispatch...`; `phase_line`). `init --verbose` and `index --verbose` print the
fork's timestamped progress instead (`verbose_progress`). Plain `index` prints no progress lines, as it never has
(spec rule 39 keeps each command's text). `index --quiet` prints nothing on stdout.

Init calls watch fallback in both new and already-initialized paths. When watching is disabled it offers
owner-installed git sync hooks; `--yes` chooses hooks without prompting. Uninit removes only owned hook
blocks and preserves unrelated user content. The noninteractive uninit confirmation cancels at EOF.

`serve` accepts `--mcp`, `-p`/`--path`, repeatable `--focus`, and `--no-watch`.
Relative launch paths resolve against the process working directory; absent `-p`, that directory
is the launch directory. Invalid options or focus fail before a session starts.
Interactive stdin prints an explanation rather than waiting for MCP traffic.
`--no-watch` is accepted but has no effect; it does not disable sync's builder-side watchers.

The real environment selects `ServeMode::Server` for truthy `CCTING_DAEMON_INTERNAL` (nonempty, not `0`, and
not case-insensitive `false`), otherwise `ServeMode::Proxy`. `CCTING_NO_DAEMON` set to any value, empty
included, changes nothing: one stderr line says it is ignored, except prompt-hook, which writes nothing on stderr
but a refused argument's error line, and botlink, which writes nothing on stderr at all (SPEC rules 23, 42 and 44).
The machine server is detached and serves multiple sessions over its local socket (a Unix socket on unix, a named
pipe on Windows) and, on the port recorded in
`<state>/http-port`, over MCP streamable HTTP on 127.0.0.1; its lock scopes
uniqueness to the user state directory, not globally across all possible state directories.

### Environment knobs

`crates/cli-support/src/serve_env_from_process.rs` records the serving inputs; `crates/cli-support/src/glyphs_for_terminal.rs`
reads terminal inputs separately through `crates/cli-support/src/supports_unicode.rs`. Timing parsers own their defaults and bounds.

| Input | Purpose |
|---|---|
| `CCTING_STATE_DIR`, `XDG_STATE_HOME`, `HOME` | Explicit state directory; else `$XDG_STATE_HOME/ccting` when absolute; else `~/.local/state/ccting`. |
| `CCTING_MCP_TOOLS` | Launcher's tool allowlist, carried in the client hello. |
| `CCTING_PROJECT_IDLE_TIMEOUT_MS` | Project idle close; default 10 minutes, zero disables idle close. The machine server never idle-closes a pinned root (`ccting project pin`). |
| `CCTING_HOUSEKEEPING_INTERVAL_MS` | Machine server's housekeeping pass; default 60 s, zero runs no timer pass (fork `resolveHousekeepingIntervalMs`, teardown.ts:162-168). Read from the process env in `Daemon::start`, not through `ServeEnv`. With a builder, the start-up pinned-open pass still runs; a later pin waits for the next start. |
| `CCTING_HOST_PPID`, `CCTING_PPID_POLL_MS` | Host identity and parent-watch interval; zero interval disables it. |
| `CCTING_DAEMON_CLIENT_SWEEP_MS` | Dead-client sweep interval; zero disables it. |
| `CCTING_DAEMON_INSTALL_CHECK_MS` | Install check interval; default 30 s, zero disables it (fork `resolveInstallCheckMs`, `daemon.ts:992-997`). |
| `CCTING_STARTUP_HANDSHAKE_TIMEOUT_MS` | First-byte alarm; zero disables it. |
| `CCTING_NO_WATCHDOG`, `CCTING_WATCHDOG_TIMEOUT_MS` | Liveness-watchdog disable and stall timeout. |
| `CCTING_DAEMON_RETRY_MS`, `CCTING_DAEMON_RETRY_MAX_MS` | Proxy reconnection backoff; zero base disables retry. |
| `CCTING_ASCII=1`, `CCTING_UNICODE=1` | Terminal glyph selection; ASCII takes precedence. |
| `CCTING_NO_PROMPT_HOOK=1`, `CCTING_PROMPT_HOOK=0` | Turn `prompt-hook` into a no-op (read by the CLI command itself before it reads stdin or asks the server, not `ServeEnv`). |

## Session, anchor, focus and handle lifecycle

- `initialize` resolves no project and opens no database; client `rootUri` does not select a default.
  The protocol handles `tools/list`, `tools/call`, `ping`, empty resource/prompt probes and the
  separate `ccting/releaseProject`, `ccting/indexWrite`, `ccting/projectRegister`, `ccting/cliToolCall`
  and `ccting/cliCommand` control methods, none in `tools/list`; the last four are answered only on the ccting
  CLI's control connection (hello `control: 1`, no `launchDir`). The server hello's key is `ccting` and the client hello's is `ccting_client` (spec rule 0); a 0.1 server, whose hello says `codegraph`, is not recognised and reads unreachable. Notifications receive no reply.
  `ccting/cliToolCall {name, arguments, start, folder?}`: the server picks the nearest index at or above `start`
  initialized in the data folder `folder` names (the CLI's raw `CCTING_DIR`; absent when unset, which resolves per
  root as the CLI does and never from the server's environment), and hands it to the tool as
  `SessionCall.cli_index_root`, with `folder` as `SessionCall.cli_folder` (rule 39); that root stands as the launch
  directory and the default `projectPath`, goes to the seed gate in place of the server's own selection, and comes
  back as the result's `indexRoot`. The call takes the tools/call path. Every builder call works in the call's
  folder, keyed by `folder_key` at the root: the seed gate (`seed_worktree_index_in`) holds the root there, under
  the root's own repository anchor, and the tool's fresh-sync handle holds and syncs there
  (`BuilderFreshSync::new_in`).
  On a root whose first build is in progress (a live `rebuild.pid` and no finished job, spec rules 39 and 52), the call
  and `ccting/cliCommand` below print the building note the MCP tools give for that root, exit 0, with no rebuild
  warning; the gate looks for a first build before it picks a root, so nested roots are included.
  `ccting/cliCommand {command, args, launchDir, start, startIsRoot, folder?, glyphs, env, stdin}` answers
  `{stdout, stderr, exitCode}`: the server picks the index from `start` (`start` itself when `startIsRoot`, as for
  `grep --path`), initialized in `folder`, and renders with the command's own renderers; the CLI prints the reply.
  Every builder call works in the request's folder, keyed by `folder_key` at the picked root. When the engine has a
  builder, the server asks it to hold the picked root in that folder before the command answers, anchored by the
  root's own repository anchor (`seed_worktree_index_in`), and gives the command a fresh-sync handle in that folder
  (`BuilderFreshSync::new_in`). A root already open and held in that folder with no rebuild fence is not asked again.
  So the first open of an index through a CLI-only command queues its one sync (spec rule 56). A command that picks
  its own index (`picks_its_own_index`; only prompt-hook) skips the first-build gate and the server's pick (rule 44) and is never answered
  `notInitialized`: it gets the root `own_index_root` returns, held and given a handle the same way. With none,
  nothing is held, `index_root` is `start`, the key is judged at `start`, and the command still gets the handle. No initialized index (for
  `cliToolCall`, also a blast/orphans start in an uncovered nested repository) is an error with `data.errorName`
  `notInitialized`, and the CLI prints its own not-initialized text.
  `ccting/projectRegister {root, base, kind}`: the result is the builder's `RegisteredProject` record; an error
  carries the builder's message.
  `ccting/indexWrite` is a control request, CLI hello only: it is answered only on the ccting CLI's control
  connection (a hello with `control: 1` and no `launchDir`); any other session gets InvalidRequest
  "ccting/indexWrite is only for the ccting CLI". `ccting/indexWrite {op, root, folder?, quiet?}` routes
  `sync`, `seed`, `init`, `index` and `uninit` to the engine's builder (`reindex` and `release` answer `routed:false`).
  `index` and `uninit` run inside the server's fence on that root and folder. `init` answers an `InitAnswer`, `index` a
  `BuildAnswer`, `uninit` `{removed}`. For `init` and `index`, the server sends one `ccting/indexWriteEvent`
  notification per progress report before the reply, the fork's form:
  `{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase","current","total","currentFile"?}}}}`.
  The CLI reads them with `control_request_with_progress`; other ops send none. A sync answers
  `{routed:true, result:{filesChanged, sync}}`, `filesChanged` the files the sync added, modified or removed and
  `sync` the builder's whole result (`SyncAnswer`). A root the builder does not hold is held (`ensure`) and synced
  again. A root another writer owns is a `LockUnavailableError` worded by `writer_lock_held_message`. A seed answers
  `{routed:true, result:<SeedOutcome>}` (a failed seed too). `{routed:false, reason}` means another op, no builder,
  a builder not running, or a root still not held after that; any other sync failure is an error whose
  `data.errorName` is `LockUnavailableError` for a held lock and `Error` otherwise; invalid params and the control
  refusal carry no `data`.
- Every tool call requires nonblank string `projectPath`. Missing/invalid paths and outside-anchor
  paths produce guidance as tool text rather than throwing an access-control exception.
  Unknown tool names (looked up by bare name with `ToolRegistry::get`) are rejected before this guard, so the rule does not invent missing handlers.
- Relative call paths resolve against the session's launch directory, never the detached server's cwd.
  Git sessions admit their repository and its linked worktrees; outside git, the launch directory
  and descendants form the boundary. An unrelated or nested repository is not admitted as that repo.
- Focus entries are repo-relative, normalized and checked before launch; absolute paths and escapes
  are refused. Stored focus deduplicates entries, and `.` means no restriction. `ToolCall` carries it
  to the handler; finding/impact-specific filtering and presentation belong to the tools lane.
  An index still covers its whole worktree. Focus is not a smaller index or another repo anchor.
- Wire arguments cannot supply the internal session focus/tools/explore-state values: the session strips
  `__cgSessionFocus`, `__cgSessionTools` and `_cgExploreSession`, and substitutes its guarded absolute
  `projectPath` before dispatch. Trusted session state and builder presence do not come from wire arguments.
- Without an explicit allowlist, default tools are listed and every registered tool is callable.
  An explicit allowlist replaces the listing and restricts calls to named bare tool names.
  A proxy sends its own launcher's value, not the environment of whichever client started the server.
- `OpenProjects` keys rows by canonical root and data folder. `open` and `release` act on the server's own
  folder's row, `open_in` and `release_in` on a named folder's row. Opens serialize first opens. Calls share
  handles across sessions. Idle close skips handles still used by calls and, once `set_pin_check` is set (`serve_engine`
  sets it in every engine with a state dir), pinned roots; the check runs outside the table lock and its answer is recorded on the
  row for `next_due`. No fixed open-project count cap is applied.
- `OpenProjects::release` removes the table entry, waits for existing users of that handle, then
  tells its release hook the released root with its folder key, even when the table did not hold it. Another call
  may open a new handle.
  `ccting/releaseProject` replies after release returns and is not checked against a session anchor.
  `ccting/indexWrite`, on the CLI's control connection, replies when the builder's sync, seed, init, index or
  uninit is done (init and index stream their `ccting/indexWriteEvent` progress first), and its root is not
  checked against an anchor either.

### Trusted tool-session context

`server::protocol::SessionCall` is a borrowed, in-process context, separate from the unchanged `ToolCall`:

```rust
pub struct SessionCall<'a> {
    pub session_state: &'a std::sync::Mutex<Option<Box<dyn std::any::Any + Send + Sync>>>,
    pub has_builder: bool,
    pub allowlist: &'a ToolAllowlist,
    pub fresh_sync: Option<&'a dyn FreshSync>,
    pub cli_index_root: Option<&'a std::path::Path>,
    pub cli_folder: Option<&'a str>,
    pub savings: Option<&'a dyn SavingsSession>,
}
```

`Session::shared` initializes its owned slot once with `session_state: std::sync::Mutex::new(None)`.
All session constructors flow through `shared`. Calls borrow that same slot; sessions sharing an engine
or project table still have distinct slots. The slot is not persisted, and dropping the session drops
its stored value. The borrow prevents a context or slot reference from outliving the session.

Tools choose the stored type, lock the mutex and downcast its boxed `Any` value to read or mutate it.
The server neither knows that type nor implements explore state, eviction, recording or deduplication.
Mutex poisoning has standard-library semantics; tools choose how to handle a failed lock.

After the guard, allowlist and builder gate pass, dispatch invokes the object-safe trait method:

```rust
fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String>
```

Its default implementation returns `self.call(call)`, preserving existing tools and every `ToolCall`
struct literal without migration. Tools needing session state, builder presence, the session's allowlist, the
fresh-sync handle or the CLI's index root and folder, or the savings session override this method.
`has_builder` is set only from `self.engine.builder.is_some()`; it reports configuration, not readiness,
and a wire argument named `has_builder` has no influence on it. `allowlist` borrows the session's own
`ToolAllowlist`, the one `tools/list` and the call guard use, never a client key or the shared registry; a tool
asks `allowlist.is_listed(name)`, the fork's `isToolServed` (S-25). `fresh_sync` is `None` from `SessionCall::new`;
`Session::tools_call` sets it with `with_fresh_sync` when the engine has a builder: a `BuilderFreshSync` over the
server's own folder for an MCP call (`new`), or over the call's `folder_key` for a CLI call (`new_in`). `FreshSync::sync_now(root)` returns the changed-file count or a
`FreshSyncError` (`LockContended`, `Failed`, `NoBuilder`). A count of 0 is not proof the root is fresh: it also
comes back, with nothing synced here, when another writer process holds the root (that process syncs it).
`sync_paths(root, paths)` returns the builder's `PathsSync` or the same errors.
`cli_index_root` is `None` from `SessionCall::new` and is set with `with_cli_index_root`. It is the index root the
server picks for a `ccting` command's tool call (server spec rule 39: the nearest initialized index at or above its
start; `blast` and `orphans` also apply their nested-repo check). It is `Some` only on the CLI's control connection,
set by the server's control handler, never on an MCP session and never taken from wire arguments. A tool that finds
it `Some` answers from that root. `cli_folder: Option<&str>` is set beside it (`with_cli_folder`): the CLI's raw
`CCTING_DIR` for a CLI tool call, `None` on MCP. `answer_call` and grep open `cli_index_root` in it through
tool-support's `call_data_folder`; no other tool reads it (`admit_call_root` picks in the server's own folder when
the CLI chose no root).
`savings` is `None` from `SessionCall::new` and is set with `with_savings`; nothing in server-host sets it in 1.0.0, so a tool
always sees `None`, which behaves as no session key.
The tools lane owns production consumers of this context; providing the seam does not itself enable explore behavior.

The worktree hook matches `mcp__ccting__` tools, preserves original tool-input keys and replaces
`projectPath` with the git root of the payload's `cwd`. Unexpected payloads or git failures give no
output. The command clears inherited `GIT_*` variables except `GIT_EXEC_PATH`, as settled decision
S-2 requires. It does not install hook settings or change the user's permission rules.

## Maintenance window (spec items 15-18)

`server_host::maintenance` runs the daily window.
- **When:** it falls due 24 h after the last window finished, read from `maintenance.jsonl` in the state dir at start. It runs at the first 30-minute quiet spell, or after 48 h without one (R-15).
- **What it calls:** `ProjectBuilder::run_maintenance`, which `BuilderOnDemand` sends to sync's `BuilderClient::run_maintenance`.
- **The record:** one JSON line per window in `maintenance.jsonl`, keeping the last 30, including each step's result. A failed step is recorded and the window goes on. A failed record write loses that window's line but still advances the last finish in memory, so the steps don't rerun after each quiet spell. The record never appears in tool answers.
- **Activity:** `Engine::last_call` holds the latest client activity. `serve_connection` stamps it once at connect if the client sent a hello or bytes, then on each client line (read on its own thread); replies are never stamped.
- **Lifecycle:** `Daemon::start` starts the `MaintenanceTimer` only when the engine has a builder. `Daemon::stop` stops it first: it joins an idle timer, or abandons a running builder call without writing a record.

## Housekeeping and pinned projects (server-project-pinned)

- **Pass:** release-only (fork teardown.ts:533-537 with `releaseOnly`): each held root whose directory or
  `store::location::database_path` is gone is released; then, with a builder, the idle release runs and a
  pinned-opener pass starts on its own thread (fork engine.ts:197-201). The registry sweep that tears down
  removed worktrees is sync's and is not run here.
- **Timer:** `HousekeepingTimer`, every `CCTING_HOUSEKEEPING_INTERVAL_MS`; a panic in the after-pass hook
  does not end it (teardown.ts:536). `Daemon::housekeeping_tick` runs one pass on demand.
- **Opener:** `pinned_open::PinnedOpener` (fork pinned-open.ts) opens each registry-pinned root that has an
  index, one at a time, the way a call does (`Engine::open_pinned`: builder `ensure`, then a read-only open),
  at start and after each pass; a root counts as open only when it is open and held
  (`Engine::is_pinned_open`). It never cold-builds. Pins are read only through `builder::registry`.
  `Daemon::pinned_pass` runs one pass and waits for it.

## Install check (S-83)

The machine server exits when its own binary is removed or replaced, as the fork's `checkInstall` does (fork
`4fdda779`, `src/mcp/daemon.ts:119-146, 562-596`).
- **The stamp:** `run_server_process` reads `InstallStamp::read(current_exe())` at start (device, inode, size,
  mtime, through symlinks). The check is armed only when that read succeeds (the fork's `0.0.0-unknown` guard) and
  `CCTING_DAEMON_INSTALL_CHECK_MS` is not zero.
- **The decision:** `install_changed_reason` gives `Install removed (<path> is gone)` on ENOENT or ENOTDIR, and
  `Install replaced (this daemon is v<version>)` when the stamp differs; any other read error counts as unchanged.
  A single binary cannot read the new install's version without running it, so a changed stamp stands in for the
  fork's version comparison (S-83).
- **The stop:** `Daemon::check_install_every` records the first change, and `wait_for_stop_signal(requested)` returns
  "install changed" with SIGTERM/SIGINT defaults restored; the server stops under the same 8 s backstop and writes
  `install_changed_line`, the fork's
  `[Ting daemon] <reason>; exiting so the next session starts a server from the current install.` The line is
  written only when the install change ended the wait, not for a change recorded just after a signal.
- **Interlock:** `Daemon::stop` sets its stop flag under the install-change lock, and the checker records only under
  that lock with the flag clear, so no change is recorded once stop has begun (the fork's `if (this.stopping)`).

## Module map

Folders below are under `crates/{host-lock,server-core,server-host}/src/`; each bridge declares and re-exports the small-file pieces.

| Module | Responsibility |
|---|---|
| `allowlist/` | Default listing, short-name allowlists and refusal text. |
| `anchor/` | Repo identity, worktree admission and required-path guidance. |
| `builder/` | Server builder trait and lazy sync-client adapter. |
| `control/` | Probe server identity, judge lock holders, stop/replace and request release. |
| `daemon/` | State paths, server lock, local listener, client hellos (the server's key is `ccting`, the client's `ccting_client`; a 0.1 server's `codegraph` hello reads unreachable), sessions and shutdown. |
| `engine/` | Shared registry/project table and optional builder. |
| `focus/` | Normalize launch focus and carry repo-relative session scope. |
| `hook/` | Fail-open PreToolUse payload decision and git-environment cleanup. |
| `instructions/` | MCP instructions supplied by initialization. |
| `local_ipc/` | The local connection: a Unix socket on unix, a named pipe on Windows (`LocalStream`, `LocalListener`, `local_endpoint`, `pipe_name`). |
| `lockfile/` | Exclusive creation, process identity and unchanged-snapshot stale takeover. |
| `owner_only/` | Windows owner-only descriptors: the current user as owner and only ACE, for the pipes, the lock and temp files and the state folders; test readers behind `test-support`. |
| `projects/` | Shared handles, open/release/idle/shutdown, the injected pin check and release-hook notifications. |
| `protocol/` | JSON-RPC envelopes, MCP methods, tool contracts and registry dispatch. |
| `proxy/` | Find/start server, handshake, forwarding, offline errors and reconnection. |
| `supervise/` | Startup-input alarm and liveness-watchdog backstops. |
| `writer/` | Project writer/rebuild lock records and ownership checks used by sync; `process_index_folder`, the process's own index folder; `writer_pid_path_in(root, folder, lock_file)`, where a lock file lives in a request's folder (the process's own for None or a blank name), as the builder places it. |

`crates/{cli,cli-botlink,cli-host,cli-index,cli-nav,cli-support}/src/` holds the command parsers, launch modes, environment and terminal presentation;
`crates/cli-botlink/src/botlink/` holds the single-operation transports (socket and HTTP) and argument handling.
Sibling unit-test files are declared in the bridges. Tests that need unix sockets, symlinks, modes or signals are
gated `#[cfg(unix)]`. `crates/tessera/tests/server/` exercises session policy,
real sockets and indexed-tool serving; `crates/tessera/tests/cli/` exercises the commands through a real server;
`crates/tessera/tests/validation/server/` holds the tests that run the built binary or a real server process (cli-install#17).

## Fork to Rust mapping (Rust only; there is one port)

These are responsibility mappings, not claims that every fork feature is registered or complete.

| Fork responsibility | Rust home |
|---|---|
| MCP session and tool dispatch | `crates/{server-core,server-host}/src/protocol/`, `crates/server-host/src/engine/` |
| Launch-root lifecycle and repo/worktree admission | `crates/server-core/src/anchor/`, `crates/shared/src/git/` |
| Session focus and tool-surface policy | `crates/server-core/src/focus/`, `crates/server-core/src/allowlist/` |
| Machine daemon, client proxy and external control | `crates/server-host/src/daemon/`, `crates/server-host/src/proxy/`, `crates/{host-lock,server-host}/src/control/` |
| Project cache and idle close | `crates/server-core/src/projects/` with the tools lane's opener |
| Housekeeping pass and pinned projects | `crates/server-host/src/housekeeping/`, `crates/server-host/src/pinned_open/`, wired in `crates/server-host/src/daemon/` |
| Lazy builder client and writer ownership | `crates/server-host/src/builder/`, `crates/host-lock/src/writer/`; builder implementation in `crates/{builder,builder-process,index,repo-state,search,watch-sync,watcher}/src/` |
| Worktree PreToolUse hook | `crates/server-host/src/hook/`, `crates/cli-host/src/worktree_hook_command.rs` |
| Prompt front-load hook (`prompt-hook`, `planFrontload` and the prompt gates of `directory.ts`) | `crates/cli-host/src/prompt_hook_command/`: the CLI side (kill switch, forwarding) and the server side (`PromptHookCliCommand`, registered in `crates/cli/src/registry/tool_registry.rs`) |
| Command dispatch and one-operation botLink | `crates/cli/src/run.rs`, `crates/cli-botlink/src/botlink/` |
| CLI forms of grep, blast, suspects and orphans | `crates/cli-host/src/tool_forms/` |
| Xiu CLI forms (Parts A, B, C) | `crates/cli-host/src/tool_forms/xiu/` (parse-check: `parse_check_command.rs`, `render_parse_check_text.rs`; routed by `crates/cli/src/stdin_route.rs`; tools registered in `crates/cli/src/registry/tool_registry.rs`) |

## Known differences and open points

- **No `ccting.lock` around writes (S-73, known difference 17):** `writer.pid` and `rebuild.pid` are Ting's
  fence. `ccting unlock` still repairs `.ccting/ccting.lock` exactly as the fork's does; that, with
  `repairLock` (`repair_lock`), is `crates/cli-index/src/small_commands/` (server-cli-small). The copied-index rule
  (R-18 C4, server-lock-fork-delta) is ported.
- **No query worker pool (S-66):** tool calls run in the server process, so the fork's pool, its idle
  retirement to one worker and its 5-minute trim (query-pool.ts, query-worker.ts at 4fdda779) have no
  counterpart. The per-project idle close (`project_idle_timeout.rs`, 600 s, `CCTING_PROJECT_IDLE_TIMEOUT_MS`)
  stays as it is, except that no engine idle-closes a pinned root.
- **CLI telemetry omitted:** neither `recordIndexTelemetry` nor uninit's lifecycle event is ported, nor
  `prompt-hook`'s gate counters (`prompt-hook-gate-<outcome>`).
- **`prompt-hook`:** a prompt with neither a structural keyword nor a verified code token gets the fork's MEDIUM
  tier: the indexed symbols whose name segments match its prose words (tools' `IndexedProject::segment_matches`,
  at most 6, the fork's `getSegmentMatches` default). The MEDIUM tier reads the segment vocab
  (`segment_vocab_usable`) and never heals it; an empty vocab means no answer. This is a deliberate difference from
  the fork, whose hook runs `healSegmentVocabIfEmpty` itself: under rule 40 the hook writes nothing to the index, so on a legacy
  index the builder has not healed yet, the hook stays silent until the builder does. `isStructuralPrompt` is not ported (the hook never calls
  it). A panic the hook catches prints Rust's panic message on the machine server's stderr (`<state>/server.log`),
  never on the CLI's.
- **CLI decoration, init only:** init prints in clack's frame; the TTY shimmer animation is not ported. Index, sync
  and uninit stay plain.
- **Git sync-hook removal is implemented:** the conditional omission for a product that installs no hooks
  does not apply. Init can install owner hooks, and uninit removes their owned blocks through sync's API.
- **Unsupported-extension breakdown pending:** unsupported-only counts and the inactive guidance are
  printed. Sync's `IndexResult` now carries `files_skipped_unsupported` and `top_unsupported_extensions`
  (sync-unsupported-summary), but the CLI does not print that detail yet: `server-cli-index-summary` does.
- **Ignored-repository offer:** after a build that created no nodes, init and index name the nested git
  repositories the project `.gitignore` keeps out (`source_files::find_unindexed_ignored_repos`), show up to six
  and `(+N more)`, and print the `includeIgnored` hint. On a terminal (init also only without `--yes`) they ask
  `Index {it | these N} now?`, defaulting to yes. Yes adds the patterns through
  `source_files::add_include_ignored_patterns` and re-indexes through `request_project_index`. `index --quiet` makes no offer.
- **Pending-reference-only sync output pending:** this phase treats `pendingRefsProcessed` as zero.
  Sync's orphan-sweep/recovery counts and their CLI lines await the owner implementation and
  `server-cli-index-summary`; ordinary changed-file sync is not a claim of pending-only recovery parity.
- **Project config:** init, index and sync are the builder's builds, which load the project root's
  `ccting.json` (sync-scan-config) as the watcher's syncs do. The CLI reads it only for the ignored-repository
  offer (`source_files::load_scan_config`, read-only) and writes it only through
  `source_files::add_include_ignored_patterns` when the user accepts. cli-index's own `IndexOptions`
  (`index_support/index_options.rs`) holds only the command's flags.
- **Selected database, process folder identity:** index maintenance names its data folder (the CLI's
  `CCTING_DIR`) to the builder, which discards, builds, takes the locks and checks identity on that folder's
  database. `read_index_identity` reads `database_path_in(root, process_index_folder())`, the
  project's `ccting.db` in the process's own folder (`CCTING_DIR`; `.ccting`, or `.ccting-wsl` on a fresh
  WSL Windows-drive project, when unset). The copied-index rule probes that same folder; the `_at_path`/`_in` forms
  judge the folder the caller names. That is not whole-server identity parity, which stays an open point.
  PID-owned cleanup keeps the existing ownership rules, with no stronger replacement-file guarantee. The
  selected-target and cleanup-drift proofs are deterministic tests, not a WSL run.

- **Ensure outcomes and metadata boundary:** the server-owned `ProjectBuilder` outcome propagates
  `Ready`/`Building`/`None` to session dispatch. No ensure is asked when the anchor refuses the selected index, so a
  refused outer index takes no builder hold (the fork's tools.ts:3007-3012). An already-open index held by the builder with cached
  freshness skips ensure IPC when schema-aware selection finds an initialized index, no `rebuild.pid` is present,
  and no `.git` entry intervenes between the requested path and that index's root. `Building`
  returns success-shaped guidance without running the handler, except when the server's selection finds an index
  at the outcome root (an index only above it does not count) or a decoded `rebuild.pid` at the outcome root
  has mode `rebuild`; then the handler answers from the existing index.
  Unbuilt-directory and unseeded-worktree guidance use server-owned outcome metadata and local server
  state, exercised through `RecordingBuilder`. The production adapter
  (`crates/server-host/src/builder/project_ensure_outcome_from_sync.rs`) maps sync's `NoIndex { worktree, unbuilt }`
  to `None` with both optional notes kept: paths as sync spelled them, the unsafe reason verbatim. When
  sync sends neither, `None` can still use a local `.git` stat fallback for worktree guidance. This does
  not establish full index-selection parity or wait until a new index is ready.
- **Builder release waits a bounded time:** `BuilderClient::release`
  (`crates/builder-process/src/builder_process/builder_client_release.rs`) waits for the builder's reply at most the
  client's `stop_wait`, so shutdown does not hang on a builder that never replies; a timeout does not
  confirm that the slot was released. The external `control::request_project_release` takes its own
  timeout and applies read timeouts to server waits.
- **Load-bound tests:** `crates/tessera/tests/validation/server/server_process.rs` (each reply and each wait has a 60 s hang guard, `HANG_GUARD`) waits on a real process, so it runs in the validation group, not at landing (rule 11, R-23).
- **CLI/registry coverage:** the dispatcher implements only the commands listed above, and the production
  registry only the tools `crates/cli/src/registry/tool_registry.rs` registers. Focus infrastructure and the spec do
  not imply unregistered tools.
- **Executable naming and remaining hint coverage:** the executable is `shared::PROGRAM_NAME` (`ccting`); the MCP
  tool names carry no `codegraph_` prefix (spec rule 0). `crates/cli-host/src/serve_info_text.rs` and `crates/cli-host/src/serve_tty_text.rs` use
  `shared::PROGRAM_NAME` for executable hints. The explanatory text preserves the fork's
  tool list and installation/status guidance; those hints do not imply registry or command coverage.
- **Windows (server-windows-portable, server-windows-pipes):** off unix, the lock and temp files take default
  permissions except on Windows, where they are created owned by the user with a DACL allowing only the user (hard
  links and renames keep it). On Windows the state folders `ensure_state_dir` creates carry an inheritable
  owner-only DACL, so files later created in them inherit it; an existing state folder keeps its ACL. Lock snapshots carry no file identity, so a takeover compares bytes alone; writer-lock
  records carry no index or `.ccting` identity and no process start time, so the copied-index and reused-pid
  rules do not apply; the state dir's identity is its lower-cased canonical path; the install check compares size
  and mtime and reads NotFound as removed; the detached server starts detached in its own process group with no
  window and installs no SIGTERM/SIGINT handler (a requested shutdown is graceful, anything else ends it hard); stop
  and the liveness watchdog end a process with `taskkill /PID <pid> /F`.
- **Presentation/identity:** `protocol::server_info` reports name `ccting` and this crate's version,
  not a pinned fork version. Terminal text omits fork color escapes and selects ASCII/Unicode glyphs.
  `Cargo.toml` enables JSON insertion-order preservation; sorted object keys are not a current gap.

## Validation commands

Run narrow commands from the worktree through make. These are reference commands; this guide is not
itself a test receipt. Each completed index-command landing requires the lane's crates, its two landing test folders and `make check`.

```sh
make zone-test-one DIR=crates/<crate>        # each of host-lock, server-core, server-host, cli-support, cli-index, cli-nav, cli-host, cli-botlink
make zone-test-one DIR=crates/tessera/tests/server
make zone-test-one DIR=crates/tessera/tests/cli
make zone-test-one DIR=crates/tessera/tests/validation   # the binary-run tests; Stage 6 runs them after landing
make zone-test-status
make check
```

`crates/tessera/tests/server/serve_real_tools.rs` contains assertions for status/files against a real index and
builder startup/shutdown. `crates/tessera/tests/server/machine_server.rs` covers shared clients, idle/release and
shutdown over a socket. `crates/tessera/tests/validation/server/index_commands.rs` ports the fork's explicit-index-path,
noninteractive init and schema-less CLI/init cases, plus sync/uninit and release/hook lifecycle checks.
CLI ZITs that compare answers first make a tool-form `suspects` call and wait for the builder's
`job end catch-up <root> ok` line in `<state>/builder.log` (`crates/tessera/tests/cli/wait_for_catch_up.rs`).
Sibling unit tests cover root safety, result branches, command parsing, locks and scoped watchdogs.
Their existence is not a receipt. No whole-product suite is run by the server lane.

## Doc drift

Keep the wiring and tool inventory tied to `crates/cli/src/run.rs`, `crates/cli-host/src/serve_engine.rs`,
`crates/cli-host/src/serve_builder.rs` and `crates/cli/src/registry/tool_registry.rs` when those seams change.
Update the two open points only after their owning implementations change, not from a handoff claim.
S-2's hook command and S-3's allowlist/release control request are implemented, not absent features.
S-6's executable-name policy does not make the remaining fork hints accurate.
The server spec describes the target; this guide distinguishes implemented seams from missing tools
and builder-response handling. Do not turn it into a claim of full parity or a catalog of future APIs.
