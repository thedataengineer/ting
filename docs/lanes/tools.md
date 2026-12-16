# Tools lane (`crates/{cli,graph,search,tool-explore,tool-grep,tool-nav,tool-node,tool-symbol,tool-changed,tool-parse-check,tool-blast,tool-orphans,tool-suspects,tool-status,tool-support}/src`, `crates/tessera/tests/tools`)

## Purpose

The tools lane holds each MCP tool's logic and its output text. The agent reads these answers when it calls a
MCP tool. Ting is a Cargo workspace, a rewrite of the CodeGraph fork; the target is the same tools and output
text as the pinned TypeScript fork at commit 4fdda779, codegraph-hub 1.6.2-sm.12 (`docs/MISSION-tessera-2026-10-30.md:39`; every
language, `:46`; a difference due only to the pinned kernel is a known difference, `:100`).

The lane ports these fork areas (`workcrews/tools/ledger/reports/tools-breakdown.md`, `crates/tool-support/src/lib.rs`):

- `src/graph/` into `crates/graph/src/graph/`: traversal, queries, symbol lookup, the graph reader.
- `src/search/` into `crates/search/src/search/`: query parsing, tokenizing, BM25 ranking, node scoring.
- `src/context/` into `crates/tool-explore/src/explore/context/`: context assembly and formatting for explore.
- The tool handlers in `src/mcp/tools.ts` into `crates/{tool-explore,tool-grep,tool-nav,tool-node,tool-symbol,tool-changed,tool-status,tool-support}/src/handlers/`, one folder per tool.

Status in one line: status, files, search, node, callers, callees, impact, explore, grep, blast, orphans and suspects are on main. `symbol`, `symbols_in` (crate `tool-symbol`), `changed` (crate `tool-changed`) and `parse_check` (crate `tool-parse-check`) are registered by `tool_registry()` (`crates/cli/src/registry/tool_registry.rs`). "Tools served" has the table.

`references`, `reachable`, `orphaned_by` and `inline_check` (tool-orphans; the first three are proven by the `xiu_*` ZITs in `crates/tessera/tests/tools`) and `module_path` and `imports` (tool-parse-check) are registered by `tool_registry()` after `parse_check`, in the order `references`, `reachable`, `orphaned_by`, `module_path`, `imports`, `inline_check`.

## Boundary

**Owns:** the crates `search`, `graph`, `tool-support`, `tool-explore`, `tool-grep`, `tool-node`, `tool-symbol`, `tool-changed`, `tool-parse-check` (also `handlers/{xiu_parse_check,xiu_module_path,xiu_imports}`), `tool-nav`, `tool-status`, `tool-blast`, `tool-orphans` (also `orphans/{references,reach,orphaned_by}` and `handlers/{references,reachable,orphaned_by,inline_check}`), `tool-suspects`, and `crates/tessera/tests/tools/` (the team's `rules/product.md`, not in this repo, R-22).

**Consumes, by import (counted with grep over `crates/{cli,graph,search,tool-explore,tool-grep,tool-nav,tool-node,tool-symbol,tool-changed,tool-status,tool-support}/src`, not every use reviewed):**

- `crate::store`: a read-only `Store` (`Store::open_reader`, `crates/graph/src/graph/store_reader/store_graph_open.rs`),
  its reads and `store::location::database_path` and `database_path_in`. Store code is the store lane's.
- `crate::server`: `Tool`, `ToolCall`, `SessionCall`, `ToolRegistry` (`crates/{server-core,server-host}/src/protocol/`); `OpenProjects`
  and `ProjectHandle` (`crates/server-core/src/projects/`); `project_as_any`; `index_root_admission`; `ToolAllowlist`.
- `crate::sync`: `detect_worktree_index_mismatch`, `worktree_mismatch_notice`, `WorktreeIndexMismatch`,
  `SearchSink`, and `changes_since_index`
  with `ChangesSinceIndexOptions` and `PendingChangeCounts` (`handlers/status/read_status_changes.rs`). Sync owns
  the builder, every index write and the change measurement.
- `ccvcslib` (a direct dependency): the `Vcs` trait, `OwnRepository`, `WorkTreeState` and the change and
  checkpoint types. `crates/tool-support/src/folder/is_partial_folder.rs` asks `Vcs::own_repository` and `Vcs::is_sparse`;
  `is_outside_folder.rs` asks `Vcs::own_repository` and `Vcs::tracks_path`; `unheld_path_counts.rs` asks `Vcs::own_repository` and
  `Vcs::tracked_entries`. `queries_shared/` and `checkpoint/` take a `&dyn Vcs`.
- `crate::shared`: `Node`, `Edge`, `NodeKind`, `EdgeKind`, `Language`, `FileRecord`, `is_test_path`,
  `is_generated_file`, `iso_utc`, `PROGRAM_NAME` and the git helpers, including `default_vcs`, the program's `Vcs` choice point
  (SPEC rule 19), which blast, orphans and tool-support's admission, checkpoint, folder and xiu helpers ask.
- `crate::extract` and `crate::resolve`: a few helpers (`stat_of`, `hash_content`, `utf`, `strip_comments`).

**Must not:**

- Own transport, daemon, proxy or session code. Those are the server lane's (`docs/lanes/server.md`).
- Open a writer store or write index data. The server's project handles are read-side only (`docs/lanes/server.md`,
  "Storage seam").
- Change the `Tool` trait or `ToolCall` without asking the orchestrator (`design/Orc-Tessera/ledger/reports/requests/tools-handlers.md`).
- Copy a helper a second lane needs. The helper moves to the lowest shared level (`docs/CHARTER-small-code-files-2026-10-30.md`,
  "Where a function lives").
- Read `_cgExploreSession`, `__cgSessionFocus`, `__cgSessionTools` or `has_builder` from wire arguments. Trusted
  session context comes only from `SessionCall` ("Trusted session context").

## Public surface

One line per item. Paths are under `crates/{cli,graph,search,tool-explore,tool-grep,tool-nav,tool-node,tool-symbol,tool-changed,tool-status,tool-support}/src/` unless shown.

**Registry** (`registry/`)

- `tool_registry()`: `registry/tool_registry.rs`. The tools the CLI's `serve` hands the server.
- `ProjectTool`: `registry/project_tool.rs`. A handler served as the server's `Tool`; shares the admission path in
  `registry/project_tool_answer_call.rs`.
- `ProjectAnswer`: `registry/project_answer.rs`. The answer function a project tool is served by.
- `admit_call_root()`: `registry/admit_call_root.rs`. Picks the call's root (CLI root, `select_index_root_for_call_in` in the server's own data folder (`server_data_folder`), else the caller's
  no-index fallback), then refuses, in order: a root outside the anchor, the named path arguments, a sensitive
  `projectPath` or picked root.
- `refuse_path_argument()`, `not_indexed_text()`: `registry/`. Refusal and not-indexed answers.
- `OPEN_FAILURE_GUIDANCE`: `handlers/open_failure_guidance.rs`. The text appended to the message when a project's
  index cannot be opened, by the admission path and by grep's nearest-root open.

**Project** (`project/`)

- `IndexedProject`: `project/indexed_project.rs`. The open project: root, read-only store, graph, search sidecar.
  It implements `ProjectHandle` (`project/indexed_project_root.rs`).
- `open_indexed_project()`: `project/open_indexed_project.rs`. The opener the server's table is given; it reads the server process's `CCTING_DIR`. `open_indexed_project_in(root, folder)` (`project/open_indexed_project_in.rs`) opens the index in the data folder a request names (SPEC-codegraph-server rule 39; None or blank gives the default folder, as store's `database_path_in` decides) and never reads `CCTING_DIR`.
- `open_indexed_project_over(root, bases)`: `project/open_indexed_project_over.rs`. The opener for a root over its base stack, top first; an empty stack opens `root` as a plain index (`open_indexed_project`'s case). `open_indexed_project_over_in(root, bases, folder)` (`project/open_indexed_project_over_in.rs`) does the same for every layer's index, bases included, in the request's data folder; a layer with no index there is refused as having no index, and no other folder is tried for it.
- `with_indexed_project()`: `project/with_indexed_project.rs`. Reaches the concrete `IndexedProject` from a handle. After `answer` returns it empties the project's graph error slot.
- `IndexStat`, `stat_index()`: `project/index_stat.rs`, `project/stat_index.rs`. Stat of the index files.
- `SegmentMatch`, `IndexedProject::segment_matches()`: `project/segment_match.rs`,
  `project/indexed_project_segment_matches.rs`. Segment-vocabulary names for prompt words, each verified against the
  store with its representative definition, up to a limit.
- `IndexedProject::open_overlay(overlay_root, bases)`: `project/indexed_project_open_overlay.rs`. Opens an overlay over its base stack `bases` (top first; the last is a full index) for reading. Every layer's database is at `database_path` of its root; `IndexedProject::open_overlay_in(overlay_root, bases, folder)` (`project/indexed_project_open_overlay_in.rs`) uses the request's data folder for every layer instead (rule 39). `IndexedProject::open_in(root, folder)` (`project/indexed_project_open_in.rs`) does the same for a plain index. The bottom index opens with `Store::open_reader`, each base above it and then the overlay with `LayeredStore::open_reader` over the layer below, so the graph's store answers merged reads. Search uses the bottom index's sidecar plus the ids of the nodes the layers hold over it. An empty `bases` opens `overlay_root` as a plain index (`open`). Failures take `open`'s message form (`database_open_error`): a layer with no index file (`StoreError::NoIndex`), a bottom entry that is itself an overlay (`StoreError::OverlayNeedsBase`), an overlay or upper base that is not an overlay (`StoreError::NotAnOverlay`), or a layer of another format (`StoreError::SchemaVersion`). A read through a layer whose pin no longer matches the layer below fails with `StoreError::StaleLayer`, whose text asks to rebuild the overlay. A tool's one-state read (`read_one_state`, `explore_parts`, `orphans_text`) asks `IndexedProject::stale_layer_states` after the read, through `stale_layer_read`, and answers the catch-up guidance (`stale_layer_answer`) in place of entries (SPEC-codegraph-server rule 11). The guidance names the folder of the layer that is behind and the commit recorded by the layer directly under it; with none recorded it ends at 'new revision'. The guidance carries `not-run` completeness for the answers rule 45 names (callers, impact, orphans, references, reachable, orphaned-by) and for inline-check, and none for the others. A library read such as `IndexedProject::search_nodes` still fails with the `StaleLayer` text.
- `IndexedProject::has_base()`: `project/indexed_project_has_base.rs`. True on an overlay opened over its base (`open_overlay`), false on a plain index; `reachable` reads it for `from_outside`.

**Xiu helpers** (`handlers/xiu/`, exported as `::tool_support::handlers::xiu`)

- `handlers/xiu` holds the Xiu helpers and the symbol lookup the answers share: `id_file`, `root_relative`, `symbol_lookup`, `file_stale`, `indexes_path` (with `NOT_INDEXED`: for a file on disk, whether discovery's `would_index` accepts it over the project's scan config; for a path not on disk, whether it is a source file by name and the project's ignore rules and scan config do not drop it), `symbol_answer_of`, `not_found`, `behind`, `answer_of`, `lookup_target` (the one symbol a Part B argument names, or the `candidates`/`not_found` object) and `files_json` (the `files` array of a Part B and Part C answer, rule 57; a file on disk with no record that `indexes_path` rejects is never stale, rule 35), beside `is_stale`, `catch_up`, `byte_range`, `bytes_hash`, `candidates_json` and `SymbolId`. Explore's revision check uses `revision_moved(vcs, root, states) -> Option<RevisionMove>` (`RevisionMove { recorded: String, head: Option<String> }`; `head` is `None` when the folder has no revision) and `moved_files(vcs, root, recorded, used)`, asked of the program's `Vcs` by `folder_revision_moved` and `folder_moved_files`.
- `bytes_hash(bytes: &[u8]) -> String`: the lowercase hex SHA-256 of a file's raw disk bytes, the answers' `hash`.
- `is_stale(record: Option<&FileRecord>, path) -> bool`: the file is behind its index record, or, with a record, gone
  from disk (`NotFound`, or `NotADirectory` where a folder became a file; a dangling symlink is not gone); tool-node's
  `is_file_stale_on_disk` calls it through `stale_files`.
- `catch_up(project, fresh_sync)`: one bounded sync of the root (the fresh wait's bound); used by symbol, explore and node.
- `byte_range(bytes: &[u8], start_line, start_col_utf16, end_line, end_col_utf16) -> (usize, usize)`: the byte span in
  the file's raw disk bytes; each invalid UTF-8 run counts as one UTF-16 unit (one U+FFFD).
- `SymbolId { file, qualified_name }`: `SymbolId::parse(&str) -> Option<SymbolId>` splits at the first `::`; `Display`
  writes `file::qualified_name`.
- `SymbolAnswer` (start/end line and byte are `None` when absent; a stale answer has no lines, bytes or source) and
  `SymbolsInAnswer` (`not_indexed`: plain words for a file Ting does not index): `to_json`;
  `candidates_json(&[SymbolAnswer])` for the several-matches answer.

**Xiu answers** (`crates/tool-symbol/src/handlers/xiu_symbol/`, A1 `symbol` and A2 `symbols_in`;
server spec rules 33-36)

- `SymbolTool`, `SymbolsInTool`: the server's tools; a session call lends the fresh-sync handle for the catch-up.
- `symbol_definition()`, `symbols_in_definition()`: the MCP definitions.
- `handle_symbol`, `handle_symbols_in`: the `ProjectAnswer` form, with no catch-up.
- `answer_symbol(project, args, fresh_sync)`, `answer_symbols_in(project, args, fresh_sync)`: the answers; a stale
  or unrecorded file is caught up within the fresh bound first, and an id in a file Ting does not index answers
  `not_indexed` (rule 35).

**Xiu changed** (`crates/tool-changed/src/handlers/xiu_changed/`, A4 `changed`; server spec rule 38)

- `ChangedTool`, `changed_definition()`, `handle_changed`, `answer_changed(project, args, fresh_sync)`: asks the lent
  builder to re-read the `paths` argument and answers `{"accepted", "refused", "changed"}`. With no builder, or when
  another process holds the writer lock, nothing is accepted.

**Xiu parse check** (`crates/tool-parse-check/src/handlers/xiu_parse_check/`, A3 `parse_check`; server spec rule 37)

- `ParseCheckTool` (plain and session calls), `parse_check_definition()`, `handle_parse_check(args, root)`,
  `parse_check_json(answer)`: admit the call's root with tool-support's `admit_call_root` as the other tools do (no index: `projectPath`; a root
  outside the repository gets the admission guidance, a sensitive path an error) and check
  the `content` argument as the text of `path` with extract's `parse_check`, with the language picked as the indexer
  picks it, the root's ccting.json extension mappings included (`source_files::load_extension_overrides(root)`).
  Answers `{"parses": true}`, or `{"parses": false, "errors": [{"line", "col", "message"}]}` (1-based line, 0-based
  UTF-16 col); a file with no tree to check answers `parses: false`, `errors: []` and `unsupported` in plain words.
  It opens no project, answers from no index and writes nothing of its own.

**Xiu module path and imports** (`crates/tool-parse-check/src/handlers/xiu_module_path/` and `xiu_imports/`, C1 and C2)

- `module_path` (`handlers::xiu_module_path`, rules 35, 54, 57 and 62): `::resolve::module_path` over a `StoreContext` of the project's index, answered in one state; `hash` null for a path not yet on disk; `not_found` for a path outside the root, no module path, or a file read as another language; `unsupported` (built by `unsupported_json`, with `indexState` and no other key) for languages other than Rust and Python; a file with no record that Ting does not index also carries `not_indexed`, a path not on disk judged by the project's ignore rules and scan config. With a sync lent, a stale file is caught up once before the read (a record that differs from the disk or whose file is gone, or no record and a file on disk that Ting indexes). A file whose record is still stale after that gives completeness `stale` and `staleFiles`. An answer that read the file's bytes (a file on disk) carries `files: [{file, hash, stale}]`, one entry for the file, last among its own keys; the `unsupported`, outside-root and not-on-disk answers carry no `files`.
- `imports` (`handlers::xiu_imports`, rules 35, 54, 57 and 63): a path that leaves the root, or is on disk but no readable file, is the `not_found` miss. A file Ting does not index answers `not_indexed`; otherwise the language, from the file's index record or its name, is checked before any catch-up: any but Rust or Python answers `{"unsupported", "indexState"}` with no catch-up and no `files`. A file on disk answers `::extract::imports` over its disk bytes; a stale file (an unrecorded file Ting indexes counts as stale) is caught up once when a sync is lent and read again, and still stale answers `stale: true` with no imports. The `not_indexed`, stale and fresh answers carry `files: [{file, hash, stale}]`, one entry for the file, last among its own keys. A path inside the root that is not on disk answers `hash: null` and `imports: []` with no `files`: `not_indexed` or `unsupported` as above (a path with no record judged by the project's ignore rules and scan config), else `stale: true` while the index still holds a record for it, after one catch-up when a sync is lent. Every store read is in one state of the index, after the catch-up; a file whose record is still stale then gives completeness `stale` and `staleFiles`.

**Graph** (`graph/`)

- `GraphReader` (trait): `graph/reader/`. The read surface every graph algorithm uses.
- `InMemoryGraph`: `graph/reader/`. A `GraphReader` over shared nodes and edges, for tests.
- `StoreGraph`: `graph/store_reader/`. A `GraphReader` over the index database.
- `SymbolLookupHost` (trait), `lookup_symbol_nodes()`, `qualified_symbol_matches()`: `graph/symbol_lookup/`.
- Traversal (callers, callees, impact, paths): `graph/traversal/`.
- Call sites (tools-callers-call-sites, fork 4fdda779 `src/graph/call-sites.ts`): `GraphTraverser::get_call_sites(node_id,
  CallSiteDirection)` gives `CallSiteRow { node, edges, recursive }`; `call_site_lines` (positive, ascending, once each)
  and `format_call_site_lines(lines, max)` (`4, 5, ..., 13, +20 more`): `graph/call_sites/`. `callers` lists each
  caller at its call-site lines, up to 10 then `+N more`, or the declaration line when no edge has a line; callers and
  callees mark a self-call ` — calls itself`; the "Outside focus" lines keep the declaration line. The
  `node` trail lists callers at their call sites (up to 3) and shows a recursive symbol once among its callers
  with `, calls itself`. `get_callers` and `get_callees` are unchanged, so explore, blast and impact read as before. The
  CLI half is server's (`--json` rows carry `lines` and `recursive`; the edges are `definitions[].edges`, K-40).
- Unlinked callers (tools-callers-unlinked, Ting's own, a known difference from the fork): a `callers`
  answer that prints no callers for a definition (`No callers found in the index for "X"`, or a section's `- (no callers found in the index)`) ends,
  after a blank line, with `unlinked_callers_note(name, sites)`: `> 1 reference named "X" was not linked to any
  definition; it may be a caller:` or `> N references named "X" were not linked to any definition; callers may be
  among them:`, then up to five `> - path:line` sites and `> - … +N more` (`handlers/symbols/unlinked_callers_note.rs`).
  The name is the definition's own (`Foo::is_match` asks for `is_match`); the sites are
  `unlinked_reference_sites(project, names)`: the failed references whose name tail (`failed_references_named`) or
  full name (`Store::failed_references_with_full_name`) is one of the names, each row once, sorted by path then line.
  The MCP answer and the CLI graph printer (`nav_commands/graph/unlinked_callers_text.rs`) both build the note with
  `::tool_support::handlers::symbols::unlinked_names_note(project, nodes)` -> `Result<String, StoreError>`
  (`handlers/symbols/unlinked_names_note.rs`): the definitions' distinct names in first-seen order, joined with
  `, `, then the bare note (no leading blank line), empty when no failed reference carries them.
  `unlinked_callers_note` and `unlinked_reference_sites` stay public. A failed read fails the call. The body is cut at the fork's cap
  (`truncate_output`), and the unlinked-callers note and the completeness line follow the cut whole. Every callers text answer that
  reads the index then ends, after a blank line, with its completeness line (`Complete.` or `May be missing edges:
  ...`; `callers_completeness` for a found symbol, `not_found_completeness` for a symbol not found), then a `Stale:
  <path>` line for each used file that differs on disk (`stale_file_lines`), then the `Index:` lines. A `format: json`
  callers answer is a JSON object (`callers_json_answer`), not text with trailing lines: it carries `completeness`,
  `indexState` and `staleFiles` as keys. Callees never
  read the note and carry no completeness line of their own (from an incomplete index they carry the `incomplete-index`
  line alone), but end with the same `Stale:` and `Index:` lines. A symbol not found
  uses no files, so it has no `Stale:` lines.
- Completeness (SPEC-codegraph-server rules 45-47; `::tool_support::completeness`): `Completeness`, `CompletenessReason`,
  `ReasonKind`, `reason_details`, `completeness_line` and `completeness_json` (`{"complete", "reasons": [{"kind",
  "detail"}], "dataFiles"}`, in rule 46's order; `dataFiles` is carried as `ReasonKind::DataFiles`, never listed in `reasons`, and left out at 0). `nodes_completeness(project, nodes, name_only, cut_short)` judges an answer over
  a set of nodes: `unresolved`, `name-only`, `dynamic` (`dispatch_reachable`, rule 46's dispatch set), `not-indexed`
  (source files only: store's failed-parse and needs-reindex files (`FileReads::failed_parse_count`), the files no extractor reads (`FileReads::no_extractor_counts_by_extension`) and the files read only by the fallback walker (`FileReads::fallback_only_counts_by_extension`) whose extension is a source file's (`is_counted_source`; `stored_not_indexed_counts`), the last whole-tree walk's passed-over source files (the metadata key `not_indexed_passed_over`), the over-size source files (`size_exceeded_not_indexed_count`: `FileReads::size_exceeded_paths` classed by `is_counted_source` with the project's overrides and root), and `unheld_paths`, the source paths a sparse folder with no base does not hold. Data files and ignored paths (the other no-extractor and fallback-only files, the walk's keys `not_indexed_passed_over_data` and `not_indexed_ignored_data`, the unheld data paths) are in the JSON's `completeness.dataFiles` only. The walk's keys are read through `SyncReads::metadata` (the topmost layer that holds a key, else the base; a key that is absent or not a whole number adds 0, a read error is a `StoreError`); `stored_not_indexed_counts` and `unheld_paths` return `NotIndexedCounts { code, data }`)
  and, when given, `cut-short`. It does not judge `incomplete-index` (any layer whose last job did not finish) or
  `stale` (used files whose content hash differs from the index, rule 33): `Completeness::add_state` adds both when
  the answer finishes, so a shown answer has judged both. `not-run` (detail `query not run: <why>`; the index was
  read but the query did not run) comes after `stale`; orphans' `ReadGuidance` and the stale-layer guidance (`stale_layer_answer`) are its only sources. A body cut by the output cap gets `cut-short` too, in every
  `one_state_text` answer that carries a completeness line.
  `callers_completeness(project, definitions, shown, edges, cut_at)` (name-only over the callers shown) and
  `::tool_nav::handlers::impact::impact_completeness(project, traverser, radii, depth)` are public for a CLI form;
  the MCP callers and impact answers call them. `not_found_completeness(project, symbol)` judges a symbol not found (callers and impact); `add_state` adds `incomplete-index`. An empty callers or impact answer names what was searched
  (`No callers found in the index for "X"`, `No impact found in the index for "X"`, rule 47) and still ends with the
  completeness line. A callers or impact answer for a symbol not found says `No symbol "X" found in the index` (rule 47, node too) and carries `not_found_completeness`: `unresolved` (the failed references named the asked symbol or its name tail, `unlinked_reference_sites`), then `not-indexed` (`stored_not_indexed_counts`, `size_exceeded_not_indexed_count` and `unheld_paths`); then its `Index:` lines. `orphans` ends its text with the line and its JSON carries a `completeness` key; its
  headings read `symbols with no callers found (N)` and `symbols with no callers found unless the guess is right (N)`.
- Index state (rules 53-56; `::tool_support::completeness`, `::tool_support::handlers`):
  `IndexedProject::read_state` runs a read in one state of the index. `answer_in_one_state` ends a text answer, after a blank line, with the
  completeness line when it has one (an answer with none of its own gets, from an incomplete index, the `incomplete-index`
  line alone, `state_completeness`, rule 56, and never `Complete.`), a `Stale: <path>` line for each used file that fails rule 33's hash test or is gone from disk
  (`stale_files`, `stale_file_lines`), then one `Index: <revision> write <count>` line per layer, top first, `no
  revision` when none is recorded (`index_state_line`). The callers, callees, impact, orphans, files, search, grep,
  suspects, blast, node and explore text answers do this; impact reads through `answer_judged_in_one_state`, and callers (judged), callees and search through `tokens_saved::answer_noting_in_one_state`, which also takes the files the settled answer shows for the tokens-saved estimate. A refusal before any read (a missing query, symbol or pattern, a bad
  `strict`, an invalid regex) carry no `Index:` line; not-found, no-match and outside-folder
  answers come after a read and have them. A read that never settled has no rows: `unsettled_state_completeness`'s line
  (`cut-short`, and `incomplete-index` when a layer of the last states is not complete) and the last states' `Index:` lines, after a `Folder:` line in explore and node text while the folder's revision moved. In JSON, `indexState` (`index_state_json`) is followed by
  `staleFiles`, left out when no file is stale; orphans, callers (`format: json`), impact, grep (`json: true`), suspects
  (`format: json`) and blast (`format: json`) JSON have them. The answers other than orphans are read by
  `answer_json_in_one_state` (`read_state` + `one_state_json`), which splices the keys into the object as text and
  never cuts it; impact reads through `answer_json_judged_in_one_state`, callers through `tokens_saved::answer_noting_in_one_state`, and references, reachable,
  orphaned-by and inline-check through `answer_json_in_one_state_caught_up`; JSON answered with guidance, such as grep's `in` naming
  nothing indexed, is one object: `message`, then `indexState`, then `staleFiles` when a used file is stale. It has
  `completeness` only from an incomplete index (`incomplete-index` alone). The catch-up guidance (`stale_layer_answer`)
  is one object: `message`, `completeness` (judged answers only), `indexState`, no `staleFiles`. Orphans' guidance given after the read is, in JSON, the object of `message`, `completeness` (complete
  false, reason `not-run`) and `indexState`, plus `staleFiles` when a file is stale. `symbol`, `symbols_in`
  and `changed` carry `completeness` only from an incomplete index and end their JSON with `indexState`, then `staleFiles` when a file they used is stale (symbol's `folderRevision` follows `indexState`); `changed` names the state
  after the builder's write. `status` ends its text with its `Index:` lines, after the `incomplete-index` line when the index is incomplete. A checkpoint on an index that does not read
  complete (cut short, or never finished) prints `pending=unknown` and is never fresh.
  Explore answers through `explore_parts`, which reads in one state, catches up once when a used file is stale or the folder's revision moved and a
  sync is lent, guidance and unsettled answers included, and re-reads (`catch_up`); it names the folder's revision on every answer while it is still moved (rule 55). Node with `includeCode` or on a file without `symbolsOnly`, and symbol, catch up and name the folder's revision the same way; a node request with `includeCode`, or on a file without `symbolsOnly`, goes through `read_moved_caught_up` and `one_state_text_with_folder`, even when the read shows no source; the others read through `read_caught_up` and `one_state_text` (its `handle_file_view` keeps
  `answer_in_one_state`, with no catch-up). Node and explore on the session route catch a stale used file up once
  (`catch_up`, bounded by the fresh wait) and re-read; a file still behind after that has its source left out and is
  listed stale (rule 55's fallback). A bare call (no sync lent) leaves it out and lists it stale at once.
  `tool_registry` registers node as `NodeTool`, so a session call gets node's catch-up. Explore also catches up a folder whose checked-out revision moved from the one the index recorded, an
  empty recorded revision included, and a folder with no revision (unborn branch, `HEAD` unreadable) beside a recorded one
  (`folder_revision_moved`, rule 55). A used source file gone from disk counts as stale (`stale_files`, shared by explore, node, callers
  and every answer that lists stale files): in explore it triggers the catch-up, has its source left out and is listed `Stale:`; it is not an error. When explore cannot catch
  up, it lists the used files that differ from the recorded revision as `Stale:` too (`folder_moved_files`) and ends,
  after the `Stale:` lines, with one `Folder: <revision>` line (`one_state_text_with_folder`) naming the asked folder's
  own revision (`Folder: no revision` when it has none), then the `Index:` lines. A caught-up answer has no `Folder:`
  line; a layered answer has one, for the asked (top) folder. An index copied in from a sibling (its copied-in mark set; SPEC rule 55) keeps the sibling's state until its catch-up finishes: explore reads the mark in the same state as the revision (`Store::copied_in`), treats the folder as not moved, and gives no `Folder:` line, no moved files and no revision catch-up. An index read while a sync is unfinished, whose used file is already re-indexed, lists nothing stale for that file and ends with rule 56's completeness line. Node with code and symbol catch up a folder whose revision moved (`read_moved_caught_up`); an answer that cannot wait names the folder's revision (`Folder:` in node text, `folderRevision` right after `indexState` in symbol JSON, null when the folder has none) and lists the files that differ as stale.
- Edge marks (rules 49-51; `::tool_support::queries_shared`): `mark_edge(kind, metadata, source_file, target_file) ->
  EdgeMarks { name_only, low_confidence, confidence }`: name-only is `is_candidate_edge`; low-confidence is
  `edge_confidence` strictly below `SUSPECT_CONFIDENCE_CUTOFF` (0.8; absent confidence is 1, a NaN is not low), on any
  edge kind. `edge_marks_text` writes `[name only]` and `[low confidence <n>]`; `edge_marks_json` writes
  `"confidence"` and `"nameOnly"` on a marked edge and `None` otherwise; `confidence_json(f64)`. Suspects, explore's
  Relationships, Flow hop and dynamic-dispatch link lines (`flow_edge_marks`) and impact use them. Impact marks an
  entry reached from the symbol only through marked edges `[reached only through uncertain edges]`
  (`uncertain_entries`). `impact` takes `format` (`text` or `json`, default text; any other string is refused
  as `✗ format must be text or json, got "<format>"`, any other value as `✗ format must be text or json.`). Its JSON
  is the CLI's `impact --json` object plus `completeness`, `indexState` and `staleFiles` (when any). Marked edges
  carry `confidence` and `nameOnly`; every affected entry carries `uncertainPath`. The explore, impact, orphans and
  suspects MCP tool descriptions say confidence ranks how an edge was bound and is not a probability (rule 51). So
  does the CLI's program help line for `suspects` (`crates/cli-support/src/program_help.rs`), after naming the suspect
  kinds: "Edge confidence is a ranking of how the edge was bound, not a probability."

**Tokens saved** (`::tool_support::tokens_saved`; server spec rules 24-29)

- `count_tokens_saved(root: &Path, files: &[String], output: &str, verb: &str, savings: Option<&dyn SavingsSession>) -> TokensSaved`: `tokens_saved/count_tokens_saved.rs`. The one public computation of an answer's estimate, called once per answer (server's CLI calls it too). `TokensSaved { line: Option<String>, saved: Value }`: `line` is `[ccting] saved ≈ N tokens (estimate)` when the session's switch is on and the baseline is at least one token, a text answer puts it first, joined by a newline; `saved` is rule 26's object. `files` are the answer's index-relative paths in rank order; the first 8 distinct ones are read from disk and offered to `SavingsSession::credit`, and the newly credited ones are the baseline (characters / 4). With `savings` `None` it reads, credits and records nothing and gives a `saved` of zeros.
- `with_tokens_saved(result, root, files, verb, json, savings) -> ToolResult`: `tokens_saved/with_tokens_saved.rs`. Puts the line on a text result's first item, or `saved` as the last key of a JSON object result; an error result counts no files.
- `answer_noting_in_one_state(project, judged, json, files: &RefCell<Vec<String>>, read)`: `tokens_saved/answer_noting_in_one_state.rs`. A one-state read (`read_one_state`) whose `read` notes the files its answer shows; `files` is replaced with them only when the read settled on an answer and no layer is behind its base (text: those whose path the body shows after the output cap), else with none. Search, callers and callees read through it (callees drop the files).
- `settled_files(project, outcome, take) -> Vec<String>`: `tokens_saved/settled_files.rs`. The files `take` gives from a settled answer's body and used records, else none; node reads through it.
- `TOKENS_SAVED_HELP`: `tokens_saved/tokens_saved_help.rs`. The sentences the search, callers, node and explore descriptions carry about the line.
- `handlers::read_caught_up(project, judged, fresh_sync, read)`: public, the one-state read caught up once when a used file is stale (node, `answer_json_in_one_state_caught_up`).
- `SearchTool` and `CallersTool` (`crates/tool-nav/src/handlers/{search,callers}/`) serve `search` and `callers` and carry the estimate on a session call (`ProjectTool::call_with_saved_answer`); `tool_registry()` registers `search` and `callers` as plain `ProjectTool`s.

**Handlers** (`handlers/`)

- `handle_search()`, `search_definition()`: `handlers/search/`.
- `handle_node()`, `node_definition()`, `NodeArgs`: `handlers/node/`. `NodeTool` (`handlers/node/node_tool.rs`) serves
  `node` through project admission and lends a session call's fresh-sync handle to `handle_node_in_session`
  (`handle_node_in_session.rs`, `handle_node` plus the catch-up); `tool_registry` registers it.
  `render_definitions` returns `(String, Vec<&Node>)`, the text and the definitions it lists. `node` keeps `offset` as a JS number end to end
  (tools-cli-nav-entries, S-48): an MCP `offset` is floored, never saturated; a `:N` or `#LN` suffix is read as a JS
  `Number` and kept when finite and above 0; the past-end sentence prints the offset with `crate::shared::js_number_string`
  (`18446744073709552000`, `1e+300`). `handle_node_js_offset(project, args, offset, mismatch)` is the CLI's entry for a
  parseInt offset, Infinity included; `handle_node` delegates to it. An MCP number beyond f64 (`1e400`) never reaches
  it: serde_json refuses the whole line, known difference 16 (S-70).
- `file_symbol_nodes(graph, path)` -> `Vec<Node>`: tool-support's `handlers/node/`, exported at tool-support's crate root as
  `::tool_support::file_symbol_nodes` (generic over `G: GraphReader + ?Sized`). `nodes_by_file(path)` less file, import and
  export nodes, stable-sorted by start line. Its callers are tool-node's `file_view_parts` and tool-symbol's
  `symbol_lookup` and `answer_symbols_in`; server's CLI `node --symbols-only` reads `Store::nodes_by_file` itself.
- `search_results_json(&[SearchResult])`: `search/rank/`. The fork's `query --json` text, `JSON.stringify(results, null, 2)`
  (codegraph.ts:1413), node fields in rowToNode order; its caller is server's CLI `query`.
- `handle_callers()`, `callers_definition()`: `handlers/callers/`. `callers_definition` declares `format`
  (`text` or `json`, default text) and `handle_callers` reads it by `read_impact_args`; `json` is `callers_json_answer`
  over `callers_json`, with `limit` clamped to 1..100 (default 20).
- `handle_callees()`, `callees_definition()`: `handlers/callees/`.
- `handle_impact()`, `impact_definition()`, `impact_completeness()`: `handlers/impact/`. `format` is read by
  `read_impact_args`; `json` is `impact_json_answer` over `impact_json`.
- `handle_files()`, `files_definition()`: `handlers/files/`.
- `handle_status()`, `status_definition()`: `handlers/status/`.
- `find_all_symbols()`, `SymbolMatches`: `handlers/symbols/`. The definitions a name names, with the did-you-mean
  and the aggregation notes.
- `file_filter_note_text(symbol, file) -> String`: `handlers/symbols/file_filter_note_text.rs`. The bare note for a
  `file` argument that matched no definition, with no prefix; `file_filter_note` adds the quoted-note prefix. It is
  module-private; `file_miss_note_text` returns it.
- `file_miss_note_text(symbol, file, outside) -> String`: `handlers/symbols/file_miss_note_text.rs`. The bare note
  for a `file` hint that matched no definition, both branches, with no prefix: the outside-folder wording when
  `outside`, else `file_filter_note_text`'s; `file_filter_note` adds the quoted-note prefix. Exported as
  `::tool_support::handlers::symbols::file_miss_note_text`.
- `handle_explore()`, `build_explore()`, `explore_definition()`: `handlers/explore/`. Explore's plain entry.
  `ExploreAnswer` holds the text, the emission, `section_paths` (the paths of its file sections) and the call's
  diagnostics, not yet written: `ExploreDiagnostics::finish` and `finish_empty` return the report and write nothing,
  `emit` (public) writes it, and `explore_parts` calls it once for the read it answers from.
- Explore's Relationships, Flow hop and dynamic-dispatch link lines end with the edge's marks (`flow_edge_marks`
  for the Flow lines; "Edge marks" above).
- `handle_explore_with_capabilities()` (crate-visible): `handlers/explore/`. Explore with the trusted
  `node_listed` flag.
- `one_state_json(outcome: StateRead<OneStateAnswer>, stale: &[String]) -> ToolResult`,
  `answer_json_in_one_state(project, read: impl FnMut(&IndexedProject) -> OneStateAnswer) -> ToolResult`:
  `::tool_support::handlers`. The JSON sibling of `one_state_text` and `answer_in_one_state`: the answer gets
  `completeness` when it has one, `indexState`, then `staleFiles` when `stale` names a file; an `Answer` with an empty
  body is the object `{"message": tail}`, which then gets those keys; a store error is a tool failure.
- `one_state_text_with_folder(outcome, stale, moved: Option<&RevisionMove>) -> ToolResult`: `::tool_support::handlers`.
  `one_state_text` (which calls it with no folder) with the `Folder:` line after the `Stale:` lines and before the `Index:` lines when `moved` is given; explore and node (with source) answer through it.
- `one_state_json_with_folder(outcome, stale, moved)`: the JSON sibling, with `folderRevision` (`RevisionMove::head`, null when none) right after `indexState` when `moved` is given; `answer_json_in_one_state_with_folder(project, read)` reads through `read_one_state_moved` (no catch-up) and answers through it; symbol answers through it.
- `folder_move(project, states, copied_in: Option<bool>) -> Option<RevisionMove>`: `::tool_support::handlers`. The folder's revision move from the states read, none while the index is copied in; with `None` it reads the mark itself, and a stale-layer error reads as not marked.
- `stale_with_moved(root, stale, moved, used)`: `stale` plus the used files that differ since the revision `moved` records. `read_one_state_moved(project, judged, read)` (crate-visible): the one-state read with those stale files, and the folder's move on every read it answers (an answer, an unsettled read, or a layer's catch-up guidance) through `folder_move`. `read_moved_caught_up(project, judged, fresh_sync, read)`: reads through it, catches up once when a used file is stale or the folder's revision moved, whatever the read gave, and reads again; node (with source) and symbol's revision check use it.
- `answer_json_in_one_state_caught_up(project, fresh_sync, read)`: `::tool_support::handlers`. A tool's JSON answer read in one state of the index, caught up once first when the read used a stale file and a fresh-sync handle is lent (rules 54, 55). It reads through `read_caught_up`, as node's answer without source does for text.
- `answer_judged_in_one_state(project, read)`, `answer_json_judged_in_one_state(project, read)`: `::tool_support::handlers`. The text and JSON forms of `answer_in_one_state` and `answer_json_in_one_state` for the answers rule 45 names: over a layer not caught up they answer the catch-up guidance with its `not-run` completeness. `stale_layer_answer(behind: &LayerId, states: Vec<LayerState>, judged: bool) -> StateRead<OneStateAnswer>` builds it, rendered by `one_state_text` or `one_state_json`; `stale_layer_read(project, judged) -> Option<StateRead<OneStateAnswer>>` asks `IndexedProject::stale_layer_states() -> Option<(LayerId, Vec<LayerState>)>`, the layer that is behind (from `StoreError::StaleLayer.layer`) and the stack's states, top first, and gives the guidance when a layer is behind.
- tool-support helpers of those answers: `format_refusal(got: Option<&str>) -> String` (`::tool_support::handlers`; the
  `format` refusal text, "Edge marks" above); `stale_block(stale)` (the `Stale:` lines with a closing newline, or
  empty), `unsettled_text(states)` and `unsettled_json(states)` (the answers of a read that never settled, judged by `unsettled_state_completeness(states)`: `cut-short`, and `incomplete-index` when a layer of `states` is not complete; `unsettled_completeness()` is the `cut-short` reason alone), all three in
  `::tool_support::completeness`; `js_pattern_error(pattern, ignore_case) -> Option<String>`
  (`::tool_support::text_search`, public; grep's JS pattern check).
- tool-nav's impact and callers parts (`crates/tool-nav/src/handlers/`): `impact/look_up_impact.rs` reads a
  symbol's definitions and impact radii once for either answer form into `impact/impact_lookup.rs`'s `ImpactLookup`;
  `cli_json/` holds the CLI's JSON projections of nodes and edges that the callers and impact answers share
  (`cli_node`, `definition_node`, `edge_with_provenance`), which are also public at
  `::tool_nav::handlers::cli_json::{cli_node, definition_node, edge_with_provenance}` for the server's CLI; `callers/caller_rows_merge.rs` holds `CallerRows::merge`.
- `tool_suspects::handlers::suspects::run_suspects(reads, context, args: &SuspectsArgs) -> Result<(Vec<Suspect>, String),
  StoreError>`: `crates/tool-suspects`. The ranked suspects and their report in `args.format`, built once from the
  options; `suspects_parts` runs it inside one state.
- `blast` (`crates/tool-blast`): `read_blast_args` and `check_blast` (which also does the git reads, base ref
  and diff) refuse wrong-type, bad-format, bad-depth, unknown-base and no-diff calls before any read, with no state. The report (`blast_parts`, over
  `run_blast`) is read in one state and never cut. Text and markdown end, after a blank line, with a `Stale: <path>` line
  for each file the report names that differs on disk, then the `Index:` lines; JSON carries `indexState`, then
  `staleFiles`. `run_blast`, `check_blast`, `CheckedBlast` and `blast_parts` are crate-private.
- `orphans` (`crates/tool-orphans`): the text ends with `completeness_line`, a `Stale: <path>` line for each
  listed file that differs on disk, then the `Index:` lines. The JSON carries `completeness` after `searchUnread`, then
  `indexState`, then `staleFiles`, the last two left out when empty. `orphans_completeness` judges `unresolved`,
  `name-only`, `dynamic` and `not-indexed` (as under "Completeness" above, with the `dataFiles` count), and takes `metadata: &dyn SyncReads` after `files`, then `overrides` and `root`; `render_orphans_answer` adds `incomplete-index` and `stale` when the answer
  finishes; `cut-short` applies only to a read that never settled. Guidance given after the index was read
  (`OrphansAnswer::ReadGuidance`, with `why`, the reason its query did not run) is, as text, its text, a blank line, its
  completeness line (`May be missing edges: ... query not run: <why>`, with `add_state`'s reasons), the `Stale:` lines
  and the `Index:` lines; in JSON it is the object of `message`, `completeness` (complete false, reason `not-run` with
  its detail), `indexState`, and `staleFiles` when a file is stale; guidance
  given before any read (`Guidance`) has none, in either format.
- tool-orphans also holds Xiu's B1 `references` (`handlers/references`, rules 57 and 59, rules in `orphans/references`), B2 `reachable` (`handlers/reachable`, rules 57 and 60, rules in `orphans/reach`) and B3 `orphaned_by` (`handlers/orphaned_by`, rules 57 and 61, rules in `orphans/orphaned_by`). `from_outside` includes rule 60's workspace boundary: a use in another `::resolve::workspace_unit` than the symbol's file (`orphans/reach/crosses_unit.rs`). They read through `ProjectIo`, which is `OrphansIo` with no diff. `orphans/exclusion.rs` holds the exclusion chain; `classify` runs the orphan rule after it.
- tool-orphans also holds Xiu's C3 `inline_check` (`handlers/inline_check`, rule 64): extract's `inline_facts` gives reasons 1-4 and 6, and `inline_verdict` slots side-effect-arg between multi-return and not-single-statement. Call sites are B1's `use` places from `calls` edges (`Place.call`), stale files' left out, each `{file, line, col, end_col, kind: "use", verified, side_effects}` (rule 59's place fields, then `side_effects` from `arg_side_effects`; no call found or unsupported counts as true). Both answers carry `call_sites`, `files` and completeness (`nodes_completeness` with the name-only call sites counted). A body-less function or method (a trait method declaration) answers `inlinable: false`, reason `not-single-statement` (`defer` when it applies), with its call sites and completeness (reason 6). A position where no function or method starts answers `unsupported` in plain words.
- `tool_orphans::orphans::base_required(base: Option<&str>) -> Option<&'static str>`: `crates/tool-orphans`. The
  orphans CLI line `✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and
  HEAD` when `base` is missing or empty, else `None`. `run_orphans` makes its first check with it, so the text lives in
  one place; it is there for a CLI to call before it opens an index (fork index.ts:72-74); no CLI calls it yet. The MCP missing-base answer stays
  `read_orphans_args`'s own wording (`✗ base is required: ...`), as in the fork.
- `tool_orphans::handlers::orphans::orphans_text(project: &IndexedProject, args: &OrphansArgs) -> Result<String,
  StoreError>`: `crates/tool-orphans`. `run_orphans` (taking `metadata: &dyn SyncReads` after `files`, returning `Result<OrphansAnswer, StoreError>`, given `unheld_paths`, its counts by class, as `unheld`) inside
  `IndexedProject::read_state`, its `OrphansAnswer` rendered by `render_orphans_answer` with the state's `Stale:` lines,
  `Index:` lines and `indexState`; the text includes any guidance (`ReadGuidance` with its completeness line and its
  `Stale:` and `Index:` lines), and the only `Err` is a failed store read. `handle_orphans` calls it after reading its arguments; it is
  there for a CLI, which would print `✗ <message>` on the `Err` as the fork's CLI does (extension.ts:58-60); no CLI
  calls it yet.

**Explore** (`explore/`)

- `ExploreSessionState`, `EXPLORE_SESSION_LIMITS`: `explore/session/`. Bounded per-session history; production
  explore records into it ("Trusted session context").
- `explore_dedup_enabled()`: `explore/dedup/`. The fork's `exploreDedupEnabled`, the host's opt-in for cross-call
  source suppression ("Trusted session context").
- `with_explore_dedup(value: Option<&OsStr>, body)`: `explore/dedup/`. Runs `body` with the dedup setting `value` for
  one call on one thread, ahead of the environment, and restores the thread's previous setting after.
- `ExploreLineRange`, `ExploreEmission`, `ExploreCallRecord`, `ExploreSessionView`, `ExploreProjectState`:
  `explore/session/`.
- `symbols_in_spans()`: `explore/dedup/`. `symbols_not_in_ranges()`, `symbols_between_ranges()`: `explore/source/`.

**Search, disk and text**

- `SearchReader`, `SearchWriter`: `search/corpus/`. The search sidecar's reader (server side) and writer (builder side).
  Sidecar format 4 (its format 3, tools-kit-recheck, R-13): index, term map and match sets come from CorpusKit (`build_index`,
  `query_pairs` with `exhaustive_scan`); no `search_terms` table and no padding documents; prefix expansion is a range
  over the tiers' term maps; formats 1 to 3 migrate to 4 on the writer's first write, with the same answers. Format 4 adds `search_meta.stamp_basis` (1 names `Store::content_revision`, null names no basis). MOOT-KIT-ISSUES 7, 8, 11 closed.
  A base build (`build_base`) writes under `<base>.tmp`, posting the documents in shards of 2,500 (`BASE_SHARD_DOCS`),
  each merged into it by `merge_shard` and removed before the next; after closing the CorpusKit connection it folds the building
  WAL through `store::checkpoint_wal_only` (checkpoint only, no VACUUM; S-63, moved from `shared` by S-86), and after the last connection
  closes a stat of `<base>.tmp-wal` refuses a nonempty WAL or a failed stat before the rename (K-23, S-49 rule 2). A
  refused build tries to remove its shard and temporary store.
  `SearchWriter::open` keeps the sidecar path and opens no connection; it creates no file and refuses a sidecar a newer
  Ting wrote. The first call that writes (`begin`, `rebuild`, `stamp` outside a batch) opens the sidecar,
  creating it and migrating an older format. The first `commit` creates the delta tier's file; a rebuild empties the
  delta only when one exists. `stamped`, `stamped_content_revision` and `needs_compact` read the sidecar read-only while no connection is open. `stamp_content_revision` writes the stamp and its basis marker, and `stamp` writes a stamp with no basis named; `stamped_content_revision` answers only a marked stamp, and `SearchSink::keeps_stamp` tells a stamp-keeping sink from `NoSearchSink`. Readers take a stamp whatever its basis.
  The writer takes both write locks, the sidecar's and the delta tier's, at `commit` (S-180; CorpusKit EE has no open
  batch): `commit` writes the delta tier in one transaction nested inside the sidecar's, so a sync batch's database
  failures surface at `commit`, and the delta commits just before the sidecar. `begin` locks neither file. `commit` refuses a batch whose sidecar meta another writer
  changed since `begin` ("…changed under the batch…") and keeps nothing (tools-search-kit-transaction-closure).
- `search_nodes_js_limit`: `search/rank/` and `IndexedProject::search_nodes_js_limit(query, kinds, limit: f64)`. The
  fork's `searchNodes` for any JS-number limit (S-45 rule 3; caller: server's CLI `query`). It ports `queries.ts:1777,
  1934, 1973, 2169` with SQLite's LIMIT coercion: an integer in [-2^63, 2^63) is a limit (negative is none, 0 returns
  nothing); NaN, infinities and fractions are `Err("datatype mismatch")` where the fork throws. The `usize` entries
  share its core and are unchanged.
- `IndexedProject::search_nodes_js_limit_raw_kind(query, kind: Option<&str>, limit: f64)` (tools-search-raw-kind, S-68)
  takes the CLI's raw `--kind`. An unknown kind answers as a known kind with no rows: it still merges with the text's
  `kind:` filters, and limit errors keep the fork's order. `None` or `""` means no kind (codegraph.ts:1520). Server's
  CLI moves to it in server-cli-query-kind.
- `rank`, `scoring`, `query`, `paths`, `segments`: `search/`. Pure functions (`search/mod.rs` header). The FTS5
  tokenizer (`fts_tokens`, `FtsToken`) is in the leaf crate `crates/fts-tokens` (S-90).
- `path_within_root()`: `disk/path_within_root.rs`. The containment check for reading project files.
- `truncate_output()`, `megabytes_fixed_two()`, `number_source_lines()`, `follow_up_name()`: `text/`. Formatting
  shared by several answers. Names and paths are sorted with `crate::shared::locale_compare` (S-35).

## Tools served

Source: `crates/cli/src/registry/tool_registry.rs`. It registers twenty-two MCP tools, one row each below. Tool names carry no prefix (server spec rule 0).

| MCP name | Handler file | State |
|---|---|---|
| `explore` | `handlers/explore/handle_explore.rs`, `handle_explore_with_capabilities.rs`; `registry/explore_tool.rs`, `explore_tool_call.rs`, `handle_explore_in_session.rs` | On main (tools-explore with tools-explore-split; per-session history with tools-explore-session and tools-explore-dedup-optin, 2026-11-03). |
| `node` | `handlers/node/handle_node.rs`, `node_tool.rs`, `handle_node_in_session.rs` | On main. Registered as `NodeTool`. |
| `search` | `handlers/search/handle_search.rs` | On main. |
| `callers` | `handlers/callers/handle_callers.rs` | On main. |
| `callees` | `handlers/callees/handle_callees.rs` | On main. |
| `impact` | `handlers/impact/handle_impact.rs`, `read_impact_args.rs`, `impact_json.rs`, `impact_json_answer.rs` | On main. |
| `files` | `handlers/files/handle_files.rs` | On main. |
| `status` | `handlers/status/handle_status.rs` | On main. |
| `grep` | `handlers/grep/grep_tool.rs`, `grep/` | On main (tools-grep). Explore-only surface, listed after `files`. |
| `blast` | `crates/tool-blast`: `handlers/blast/handle_blast.rs`, `blast_tool.rs`; `blast/`, `focus/`, `render/` | On main (tools-blast). Registered after `grep`, as the fork registers its blast extension after the core tools; listed only when `CCTING_MCP_TOOLS` names it. |
| `orphans` | `crates/tool-orphans`: `handlers/orphans/handle_orphans.rs`, `orphans_tool.rs`; `orphans/`, `parse/`, `io/`, `store/`, `freshness/`, `report/`, `render/` | On main (tools-orphans). Registered after `blast` and before `suspects`, as the third of the `queries` extension's tools. |
| `suspects` | `crates/tool-suspects`: `handlers/suspects/handle_suspects.rs`, `suspects_tool.rs`; `suspects/` | On main (tools-suspects). Registered after `blast`: the fork loads its extension folders in name order, and suspects is the `resolution` extension's, after `queries`' grep, blast and orphans. |
| `symbol` | `crates/tool-symbol`: `handlers/xiu_symbol/handle_symbol.rs`, `answer_symbol.rs`, `symbol_tool.rs` | Registered after `suspects`, with no worktree notice (its answer is JSON). |
| `symbols_in` | `crates/tool-symbol`: `handlers/xiu_symbol/handle_symbols_in.rs`, `answer_symbols_in.rs`, `symbols_in_tool.rs` | Registered after `symbol`, with no worktree notice. |
| `changed` | `crates/tool-changed`: `handlers/xiu_changed/handle_changed.rs`, `answer_changed.rs`, `changed_tool.rs` | Registered after `symbols_in`, with no worktree notice. |
| `parse_check` | `crates/tool-parse-check`: `handlers/xiu_parse_check/handle_parse_check.rs`, `parse_check_tool.rs` | Registered after `changed`, as `ParseCheckTool`; it opens no project. |
| `references` | `crates/tool-orphans`: `handlers/references/handle_references.rs`, `answer_references.rs`, `references_tool.rs` | Registered after `parse_check`, with no worktree notice. |
| `reachable` | `crates/tool-orphans`: `handlers/reachable/handle_reachable.rs`, `answer_reachable.rs`, `reachable_tool.rs` | Registered after `references`, with no worktree notice. |
| `orphaned_by` | `crates/tool-orphans`: `handlers/orphaned_by/handle_orphaned_by.rs`, `answer_orphaned_by.rs`, `orphaned_by_tool.rs` | Registered after `reachable`, with no worktree notice. |
| `module_path` | `crates/tool-parse-check`: `handlers/xiu_module_path/handle_module_path.rs`, `answer_module_path.rs`, `module_path_tool.rs` | Registered after `orphaned_by`, with no worktree notice. |
| `imports` | `crates/tool-parse-check`: `handlers/xiu_imports/handle_imports.rs`, `answer_imports.rs`, `imports_tool.rs` | Registered after `module_path`, with no worktree notice. |
| `inline_check` | `crates/tool-orphans`: `handlers/inline_check/handle_inline_check.rs`, `answer_inline_check.rs`, `inline_check_tool.rs` | Registered last, with no worktree notice. |

`checkpoint` is served on every tool (S-112): `ProjectTool::definition` adds the `fresh` and `checkpoint` properties
(`checkpoint/with_answer_checkpoint_properties.rs`), and `checkpoint: true` ends the answer with the fork's footer,
`Checkpoint: head=<sha> dirty=<..> pending=<n> fresh=<..>` (`checkpoint/`, fork checkpoint.ts:415-423). A dirty tree
prints the fork's content hash (`checkpoint/read_dirty.rs`, `uncommitted_hash.rs`: sha256 hex over each path
`vcs::Vcs::uncommitted_paths` reports, in its order, as the raw path bytes then `\0<blob>\n`, fork computeUncommittedHash);
a clean tree, or any git failure, prints `none`. `fresh: true` is served (tools-fresh): before
the answer, `checkpoint/fresh_checkpoint.rs` waits until nothing is pending, bounded by `CCTING_FRESH_TIMEOUT_MS`
(default 30000, cap 600000; `resolve_fresh_timeout_ms.rs`), syncing through the session's `SessionCall` fresh-sync
handle and polling every 250 ms (`wait_for_fresh.rs`, fork checkpoint.ts:320-376). Each sync is passed the time left
(`FreshSync::sync_within`); a handle that races its sync (the server's builder) answers by then, and a sync that
answers at or after the deadline ends the wait timed out. A handle on the trait's default `sync_within` (`sync_now`)
still runs its sync to the end. A bare `call` has no handle and only measures; with files pending it reports
"this session holds the index read-only" (`read_only_sync_error.rs`). A `fresh: true` answer ends with the
Checkpoint footer even without `checkpoint: true` (`append_checkpoint_footer.rs`).

Each registered project tool passes the same admission path (`registry/project_tool_answer_call.rs`, behind
`call_with_answer` and `call_with_session_answer`): index root (the CLI-chosen root on the CLI's control
connection, else `select_index_root_for_call_in` in the server's own data folder (`server_data_folder`)), path-argument refusal, open, worktree-mismatch detection, the trusted
focus argument, the fresh wait when `fresh: true`, the answer, the worktree notice (not on a CLI-chosen root), and the
Checkpoint footer. `status` sets its worktree notice off because it prints its own warning from the
mismatch, so it keeps that warning on a CLI-chosen root. A CLI call opens its root with
`OpenProjects::open_in(root, cli_folder)`; MCP and bare calls use the server's own folder (spec rule 39 :163).

## Trusted session context

The server gives a tool two trusted inputs, separate from wire arguments (`docs/lanes/server.md`, "Trusted
tool-session context").

- **Listing policy (S-25).** `SessionCall.allowlist` (`crates/server-core/src/protocol/session_call.rs`) is the session's own
  `ToolAllowlist`. `registry/explore_tool_call.rs` calls
  `session.allowlist.is_listed("node")` and passes the result to
  `registry/handle_explore_in_session.rs`. That result decides whether explore's follow-up text names
  `node`. The plain `call` path passes `false` (`handlers/explore/handle_explore.rs`).
- **Explore session state (S-13).** `SessionCall.session_state` is one slot per session. After project admission,
  `registry/handle_explore_in_session.rs` fills it with an `ExploreSessionState`
  (`explore/session/explore_session_state.rs`). It holds the slot's lock through the view, the build and the
  recording, so two calls never build against the same old view. Every completed answer is recorded, empty ones
  included; a validation or build failure records nothing. A slot holding another type, or a poisoned slot, is
  left as it is and the call answers untracked. A bare `call` is untracked (tools-explore-session, 2026-11-03).
- **Source dedup is opt-in** (the fork's `exploreDedupEnabled`, `src/mcp/explore-dedup.ts:71-84`).
  `explore/dedup/explore_dedup_requested.rs` decides it on every call: the thread's `with_explore_dedup` setting when
  one is in force, else `CCTING_EXPLORE_DEDUP`; `explore_dedup_enabled` parses the value. It is on only for `1`,
  `true`, `on` or `yes` after JavaScript's trim and lowercase, and off when unset or anything else. Off, explore
  re-serves source and the history keeps recording; on, a later call withholds source the session already
  received. A connection is not a conversation boundary (subagents, compaction; fork #1620), so a host turns it
  on only when one connection holds one durable context (tools-explore-dedup-optin, 2026-11-03; Kong K-15).
- **Builder presence.** `SessionCall.has_builder` reports the engine's configuration, not readiness. It is set
  only from the engine. Tools pass it, through `call_in_session`, to the server's
  `select_index_root_for_call_in`, called from `admit_call_root` (`registry/admit_call_root.rs`) in the server's own data folder (`server_data_folder`) for every project tool and
  explore (through `registry/project_tool_answer_call.rs`) and for `parse_check`, unless the
  session carries a CLI-chosen root (`SessionCall.cli_index_root`), which replaces that selection; `grep`
  applies the same root in place of its nearest-index rule; a bare `call` uses the no-builder rules. The plain `ToolCall` carries no such flag.

The server strips `__cgSessionFocus`, `__cgSessionTools` and `_cgExploreSession` from wire arguments, and a wire
argument named `has_builder` has no influence on `SessionCall.has_builder` (`docs/lanes/server.md`).

## Module map

Folders under `crates/{cli,graph,search,tool-explore,tool-grep,tool-nav,tool-node,tool-symbol,tool-changed,tool-status,tool-support}/src/`. Each folder's `mod.rs` is the export map. The `explore/` folders and `handlers/explore/`
come with tools-explore.

| Folder | Holds |
|---|---|
| `disk/` | `path_within_root`, the containment check for every project file read. |
| `explore/context/` | Context assembly after retrieval: expansion, code blocks, call paths, formatting (fork `src/context/`). |
| `explore/dedup/` | The dedup opt-in (`explore_dedup_enabled`, `explore_dedup_requested`, the per-thread `with_explore_dedup`) and the symbols that overlap withheld spans. |
| `explore/diagnostics/` | Explore's diagnostics (fork `explore-diagnostics`). |
| `explore/dynamic/` | Dynamic-boundary scanning for explore. |
| `explore/session/` | `ExploreSessionState` and its bounds, view and recording (wired per session; "Trusted session context"). |
| `explore/source/` | Source accounting: symbols between and outside delivered ranges, header symbols. |
| `folder/` | Partial folders (a sparse working copy): `is_partial_folder` (partial when the folder has a repository entry of its own and some tracked path is left out of the working tree, skip-worktree; or, for jj, its sparse prefixes), `is_partial_index` (that answer for an open project, kept per root and index state, SPEC-codegraph-server rule 52; tool answers use it; `is_partial_index` reads the index state through the store and leaves the graph's error slot alone, while `with_indexed_project` (which `ProjectTool::answer_call` answers through) empties the slot after every answer, so a caller of `is_partial_index` outside `with_indexed_project` on a cached project takes the error itself), `is_outside_folder` (a path not on disk that the folder's own repository tracks, as a file or as a folder), the partial-index sign and the outside-folder text, and `unheld_path_counts` (the repository's paths a sparse folder does not hold, by class; `not-indexed` counts the source paths and `dataFiles` the rest). |
| `completeness/` | The completeness judge: reasons, `Completeness`, its line and JSON, `nodes_completeness`, `callers_completeness`, `state_completeness` (the `incomplete-index` reason alone, rule 56), `unsettled_state_completeness`, `stored_not_indexed_counts`, `size_exceeded_not_indexed_count`, `unheld_paths`. |
| `graph/reader/` | `GraphReader` and `InMemoryGraph`. |
| `graph/store_reader/` | `StoreGraph`, the reader over the index database, and its symbol host. |
| `graph/symbol_lookup/` | Exact and qualified name lookup, arity and scope text rules. |
| `graph/traversal/` | Callers, callees, impact radius, paths, subgraphs. |
| `graph/queries/` | Graph-level queries (fork `queries.ts`). |
| `graph/go_package/`, `graph/cobol_copybooks/` | Go package qualifiers; COBOL copybook includes. |
| `graph/synthesized_hop/`, `graph/type_hierarchy/` | Synthesized hop text (`describe_synthesized_hop`); type hierarchy. |
| `graph/test_support/` | Test-only fixtures (`cfg(test)`). |
| `handlers/` | Shared handler helpers: read-only annotations, `projectPath` property, error answers, argument readers, number clamps. |
| `handlers/callees/`, `callers/`, `impact/` | Those tools' definitions, handlers and text. |
| `handlers/explore/` | Explore's definition, entry points, builder, and the `flow/`, `gather/`, `rank/`, `rendering/` steps. |
| `handlers/files/` | `files`: argument reading, glob matching, flat, grouped and tree formats. |
| `handlers/focus/` | Session focus: prefixes, in-focus tests, nothing-in-focus text. |
| `handlers/node/` | `node`: file and symbol modes, trail, container outline, stale-file notice (the source is left out; the notice points to Read). |
| `handlers/xiu_symbol/` (`tool-symbol`) | A1 `symbol` and A2 `symbols_in`, their definitions, answers and tools. The lookup, staleness and not-indexed helpers come from tool-support `handlers/xiu`. Reads tool-support, server-core, graph, repo-state and serde_json. |
| `handlers/xiu_changed/` (`tool-changed`) | `changed`: the accepted and refused paths, re-read through the lent builder. |
| `handlers/xiu_parse_check/` (`tool-parse-check`) | `parse_check`: a file's given text checked with the grammar the indexer would use, project mappings included; errors, or why there is no tree. |
| `handlers/xiu_module_path/` (`tool-parse-check`) | `module_path`: its definition, answer and tool. |
| `handlers/xiu_imports/` (`tool-parse-check`) | `imports`: its definition, answer and tool. |
| `handlers/search/` | `search`: hits and their formatting. |
| `handlers/status/` | `status`: facts, the changes since the index (measured by sync), rendering. |
| `handlers/symbols/` | `find_all_symbols` and the did-you-mean and aggregation notes; shared neighbour and node-list text. |
| `project/` | `IndexedProject`, its opener, the handle downcast, index stat, and verified segment matches (`SegmentMatch`). |
| `registry/` | `tool_registry`, `ProjectTool`, `ExploreTool`, index-root and refusal text. |
| `search/corpus/` | The search sidecar: `SearchReader` and `SearchWriter`. |
| `search/paths/`, `query/`, `scoring/`, `segments/` | Path, query, node-scoring and identifier-segment functions. |
| `search/rank/` | BM25 ranking over corpus statistics; the FTS5-compatible tokenizer it uses is `crates/fts-tokens` (S-90). |
| `text/` | Ordering and formatting helpers several answers share. |

## Fork to Rust mapping

Fork paths are from the lane's breakdown (`workcrews/tools/ledger/reports/tools-breakdown.md`).

| Fork file or area | Rust folder | State |
|---|---|---|
| `src/graph/traversal.ts` and `queries.ts` | `graph/traversal/`, `graph/queries/` | On main. |
| `src/graph/` symbol lookup | `graph/symbol_lookup/` | On main. |
| `src/graph/dead-code.ts` | none | Not ported. Port when a handler first needs it (`tools-handlers.md` item 6). |
| `src/graph/branch-guards.ts` | `handlers/explore/flow/` (branch guard files) | On main, for explore. |
| `named-symbol-flow.ts` (findAllSymbols) | `handlers/symbols/find_all_symbols.rs` | On main. |
| `src/search/` | `search/` | On main. |
| `src/context/` | `explore/context/` | On main. |
| `src/mcp/tools.ts` status and files | `handlers/status/`, `handlers/files/` | On main. |
| `src/mcp/tools.ts` node, search, callers, callees, impact | `handlers/node/` and the others | On main. |
| `src/mcp/tools.ts` explore | `handlers/explore/` | On main. |
| `src/mcp/explore-session-state.ts` | `explore/session/` | On main, wired per session ("Trusted session context"). |
| `explore-dedup`, `explore-diagnostics`, `dynamic-boundaries` | `explore/dedup/`, `explore/diagnostics/`, `explore/dynamic/` | On main. |
| `queries-shared` (the part grep uses), `grep` | `queries_shared/`, `grep/` | On main (tools-grep). |
| grep's text stage (indexed files in scope, in-process regex search, hit cap, JS pattern check) | tool-support `text_search/` | On main: moved down from tool-grep for grep and orphans (S-129). |
| `blast` (blast, diff, focus, render) | `crates/tool-blast` (`blast/`, `focus/`, `render/`); the diff in `queries_shared/changed_files.rs` over `Vcs` | On main (tools-blast). |
| `suspects` (`findSuspectsInDb`, the suspects report) | `crates/tool-suspects` (`suspects/`, `handlers/suspects/`) | On main (tools-suspects). |
| `orphans` | `crates/tool-orphans` (`orphans/` with `references/`, `reach/` and `orphaned_by/`, `parse/`, `io/`, `store/`, `freshness/`, `report/`, `render/`, `handlers/{orphans,references,reachable,orphaned_by,inline_check}/`) | On main (tools-orphans); its text search goes through tool-support `text_search/` (S-129) and its pre-images through `Vcs::file_at_revision` (S-121). |
| `fresh` (answer and index freshness) | `checkpoint/` | On main: the checkpoint footer (S-112) with the fork's dirty hash, and the bounded fresh wait (tools-fresh). |
| `project-config.ts` (deprioritize) | `extract/project_config/` (extract's loader) | Wired (tools-deprioritize): `IndexedProject::deprioritized_paths` reads it on every call. |
| `db/queries.ts` (dominant file, name substring) | store lane | Store's, not tools'. |

## Known differences and open points

Each item says where the difference is recorded.

1. **Explore history.** Closed by tools-explore-session and tools-explore-dedup-optin: production explore keeps
   the fork's per-session history, and source dedup is opt-in as the fork's ("Trusted session context").
2. **Status text.** The Backend line says PersistenceKit (SQLite) with the search sidecar. The journal mode always
   reads `wal`. There is no update notice. The command hints name `shared::PROGRAM_NAME` (`ccting`). The database-open error is
   ours. These are kept on purpose and listed as parity known differences. "Changes since index" is measured by
   `::repo_state::changes_since_index` against the open project's own root and reader (tools-status-changes), with the
   project's ccting.json scan (`load_scan_config(root)`, read for each measurement; S-130) and that function's
   default bound and clock (tools-status-scan-config). Zero counts print as counts; only a measurement that is unavailable or fails prints the
   fork's unknown text. Auto-sync and Pending sync come with `tools-fresh`. Status prints the `Running Ting` line
   with Ting's own workspace version (`v<CARGO_PKG_VERSION> (extraction N)`, S-132; parity maps the version,
   known-differences row 18, and compares the extraction number as is), and each language line carries the fork's
   `(N with symbols)` when its files with symbols differ from its files. The fork's `Index built with` and `Re-index
   recommended` lines print from the light index-status read (`index::read_index_build_facts`); its `No symbols from`
   section is not printed.
3. **Latest index time.** Closed by tools-index-root: status reads `Store::last_indexed_at`
   (`handlers/status/read_status_facts.rs`), the fork's aggregate.
4. **Index root.** Closed by tools-index-root: each tool call selects its index root with the server's
   `select_index_root_for_call_in` in the server's own data folder (`server_data_folder`) (the fork's `selectIndexRoot` rules, `crates/server-core/src/anchor/`) and the session's trusted
   `has_builder`.
5. **Shared helpers.** Tools use `crate::shared::is_test_file` and `crate::shared::locale_compare`; the tools copies
   are gone (tools-index-root). `locale_compare` orders printable ASCII as ICU does and other characters by code
   point (S-35, parity known difference 12).
6. **Golden form.** Tools follow the MCP text form of the goldens (`**Files (46)**` items). The CLI forms are a
   later CLI feature. Ruled 2026-10-31 (the same ANSWER, item 4).
7. **Deprioritize patterns.** Wired by tools-deprioritize: `crate::extract::load_deprioritize_patterns(root)` on every
   call (S-10), matched with the shared `GitignoreRules`, feeds the scoring in `search_nodes_limited` (so `search_nodes`
   and `search_nodes_js_limit`, as the fork's one `searchNodes` path, `index.ts:289`, `queries.ts:1887-1904`),
   `context_search_nodes` and `context_camel_matches`. No group-level explore penalty.
8. **Line limit.** A file is one objective at roughly 150 lines of code (`docs/CHARTER-small-code-files-2026-10-30.md:34-36`): comments and
   blank lines do not count, a wrapped statement counts once, and packing code onto long lines does not meet it.
   `make lines DIR=crates/<crate>` lists the files past it.
9. **Not ported.** Dead-code. The fresh wait is bounded only for
   a handle that races its sync against the time left, as the fork does (checkpoint.ts:355-366); a handle on the
   trait's default `sync_within` is not cut off. See "Tools served".
10. **Did-you-mean and aggregation notes.** `handlers/symbols/find_all_symbols.rs` follows the fork's
    `findAllSymbols` by its own file comment. No golden comparison is recorded for it here.

## Validation commands

Run through make from the lane's worktree (the team's `rules/product.md`, not in this repo; `.claude/skills/zone-tests`).

```sh
make zone-test-one DIR=crates/<crate>        # each crate the lane owns: lib and integration tests
make zone-test-one DIR=crates/tessera/tests/tools
make check
make lines DIR=crates/<crate>
make fmt-one DIR=crates/<crate>/src/<folder>
make zone-test-status
```

`tool-symbol`, `tool-changed` and `tool-parse-check` declare their own `jin.toml` checks: `tool-symbol-unit`, `tool-symbol-zone-lib` and
`tool-symbol-zone` (`--test tool_symbol`); `tool-changed-unit` and `tool-changed-zone` (`--test changed`); `tool-parse-check-unit` and `tool-parse-check-zone` (`--test parse_check`).

`make lines` lists source files over roughly 150 lines of code, test files left out, counted as R-10 counts them
(`scripts/code_lines.py`). A test-support file such as `graph/test_support/graph_fixture.rs` would be listed if it
grew past the ceiling, and still counts as a test file. `make fmt-one` formats one folder under
`src/` or `tests/`. Lanes never run `make fmt`: it also rewrites `kernel/` through `src/lib.rs`'s `#[path]` lines. `zone-test-one` comes from codeteam's
`zone.mk`, not from this repo's Makefile.

Status tests (tools-status-tests-parallel, K-16): a `crates/tessera/tests/tools` test that calls `status` through the registry (`tool_registry()`) first binds
`let _status = status_calls();` (one process-wide lock; dropping the guard runs
`crate::sync::end_freshness_measurements()`, as the fork's `mcp-status-freshness.test.ts:31-38`). That binding is a
code convention, not a test, and no test reads source to audit it (Bob's ruling, Designer-Model #6617). It has no
rule home yet: tools sent it to Designer-Model for the Code conventions list in the team's rules/product.md (not in this repo), which does not list it. Tests that count changes call `handle_status_with_measure` (`cfg(test)` or the `test-support` feature) with an in-place
count (`count_changes_since_index`) and take no `status_calls()`; unit tests also read through the module-private
`read_status_facts_with_measure`. `status_calls()` also sets
`crate::sync::set_default_measurement_timeout` to `Duration::MAX` (capped at u64::MAX ns) while held
(tools-status-test-bound, tools-status-load-flake), so load cannot turn a measured status line into unknown; production
keeps 8 s. A test that needs the timeout to answer unknown is a `src` unit test with an injected measurement. Never set that default from a `src`
unit test: the lib test binary would race sync's two 8 s default assertions.

## grep (tools-grep)
- **The search.** `grep_index(project, pattern, &GrepOptions) -> Result<GrepResult, GrepError>` (`crates/tool-grep/src/grep/group/grep_index.rs`). Its text stage is tool-support's `text_search/` (S-129; `GrepOptions`, `GrepError`, the hit cap and the JS pattern check live there too).
  Its text stage reads the indexed files and searches them in process with the regex crate; no process is spawned.
- **Options.** `in`, `fixed`, `ignore_case` and `strict`, a 300-hit cap, `json`, and session focus.
- **Each hit** carries its enclosing symbol and in-degree. There is a stale-file group.
- **Renderers.** `format::{format_grep_result, zero_hit_note, grep_result_json}`.
- **Search root.** grep searches `nearest_index_root_in(projectPath, folder)` (`folder` from `call_data_folder`), as the fork's handler does.
- **Shared predicate.** `queries_shared::is_candidate_edge` and `DECLARED_INSTANCE_CONFIDENCE`; tool-suspects' `candidate_rows` calls `is_candidate_edge` (`crates/tool-suspects/src/suspects/candidate_rows.rs:19`, `:32`).
  `queries_shared` also holds the uncertainty marks (rules 49-50; "Edge marks" above): `mark_edge` takes name-only from
  `is_candidate_edge` and low confidence from `SUSPECT_CONFIDENCE_CUTOFF`, the two tests suspects uses (`edge_flags`).
- **Known differences.**
  - Non-ASCII path order (S-35, known difference 12).
  - The 160-unit cut on an astral character gives U+FFFD in MCP text (S-69, known difference 15).
  - The search runs in process, not through rg; three shapes answer differently from rg 15.2.0:
    - A class that negation or a set operation reduces to only `\n` (`[^\x00-\x09\x0B-\x{10FFFF}]`, `[\n&&\n]`): rg
      refuses with its literal-newline error; Ting answers zero hits, no error.
    - An alternation of single characters including `\n` (`a|\n`, `(?:\n|a)b`): rg searches it, matching the other
      branch; Ting refuses with the literal-newline error.
    - A line feed under a zero-count repeat (`\n{0}`, `[\n]{0}`): rg searches every line; Ting refuses.
  - The fork's win32 path branch is not ported.
- **Sensitive paths.** The fork's sensitive-directory refusal at grep's two checks (grep-mcp.ts:45, 50) landed with
  tools-sensitive-path (7e310da1). The checks live in `shared::sensitive_path` (S-71 step 2): `validate_project_path`,
  `validate_project_path_with_home`, `sensitive_directory_refusal` and `sensitive_directory_refusal_with_home`. Callers
  pass `shared`'s `validate_project_path` to the registry's `refuse_sensitive_path`: `admit_call_root`
  (`registry/admit_call_root.rs`), which `project_tool_answer_call.rs` and `parse_check` call, and grep's
  nearest-root check (`grep_tool_call.rs`); tool-support's own
  `sensitive_path/` copy is gone. The tests stay beside the code in
  `shared` (S-75: no fixture above it).

## Queue as of 2026-11-03

In build order, as the orchestrator set it (tools channel #4869, #4908; `requests/tools-explore-split.md`,
`tools-index-root.md`). tools-explore and tools-explore-split integrated together on 2026-11-03, then
tools-index-root, then tools-explore-session with tools-explore-dedup-optin, then tools-status-changes, then (2026-11-04)
tools-search-js-limit, tools-kit-recheck, tools-deprioritize and tools-status-test-tidy.

1. **tools-cli-nav-entries** (S-48): done, integrated 2026-11-05 (122f2e2b); server wires the CLI half.
2. **The remaining handlers** (`tools-handlers.md`, items 4 and 5): `tools-grep` (on main, 2026-11-05), `tools-blast` (on main, 2026-11-13: blast, diff,
   focus, render), `tools-suspects` (on main, 2026-11-14), `tools-orphans` (on main, 2026-11-14), and `tools-fresh` (on main, 2026-11-14: the checkpoint footer and the bounded fresh wait; the dirty hash follows `Vcs::uncommitted_paths`).
