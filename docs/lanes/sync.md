# Sync lane (`crates/{builder,builder-process,index,repo-state,vcs,watch-sync,watcher}/src`, `crates/tessera/tests/sync`, `crates/tessera/tests/validation/sync`)

## Purpose

The sync lane keeps a code index in step with its worktree. It owns:

- the live file watcher and the syncs it triggers (`crates/watcher/src/watcher/`, `crates/watch-sync/src/watch_sync/`);
- incremental sync, whole tree or named paths (`crates/{index,repo-state}/src/engine/`);
- the cold build of a root (`crates/index/src/index/`) and the shared build, sync and discard operations callers use
  (`crates/{index,watcher}/src/project_index/`);
- the builder: its job queue on a QueueKit file (`crates/builder/src/queue/`), its in-process service (`crates/builder/src/builder/`),
  and the process and client that run it (`crates/builder-process/src/builder_process/`);
- the worktree pieces that are ported: listing, borrowed-index detection, the nearest indexed sibling
  (`crates/repo-state/src/worktree/`), the git seam (`crates/repo-state/src/git/`), and commit and dirty-path state (`crates/index/src/git_state/`);
- git sync hooks (`crates/index/src/hooks/`) and the watch policy (`crates/watcher/src/policy/`).

Fork areas it ports: the fork's `src/sync/` at 4fdda779 (R-18; the same five files: `git-hooks.ts`, `index.ts`, `watch-policy.ts`,
`watcher.ts`, `worktree.ts`) and Ting's host additions under `src/extensions/host/builder/` and
`src/extensions/host/worktree-lifecycle/` (`workcrews/sync/ledger/reports/sync-breakdown.md`).
The fork is at `/Users/bob/devlop/team-codegraph/design/codegraph-ours`, pinned at 4fdda779 (codegraph-hub 1.6.2-sm.12, R-18).
Citations naming `f2b04c92` lines stay true for that commit; the changes are in `workcrews/sync/ledger/reports/sync-r18-catchup.md`.

Status in one line: the engine, watcher, builder, queue, hooks, policy and scan-config wiring are on main;
the worktree seed and the project registry are ported (`crates/builder` `seed` and `registry`), and the registry
records a folder registered over a base (server spec rule 11; see "registry/" below). Ensure seeds a
worktree with no index, unless it has a layer record, from its nearest indexed sibling whose index is not an overlay (server spec rule 11;
`builder/seed_or_build.rs`, worktree-seed U3), else queues the
root's cold build after the fork's admission (`builder/cold_build_root.rs`, `admit_cold_build.rs`), and replaces a
worktree's own abandoned index. Worktree teardown and the builder's housekeeping pass run as the maintenance window's remove-gone step
(`registry/sweep_worktrees.rs`, `tear_down_root.rs`); the fork's
`cold-build.ts` subprocess runner is not ported, since Ting builds in process (`builder/cold_build_job.rs`). The
lifecycle CLI (`ccting project`) is the server lane's (`crates/cli-host/src/project_command/`), and the fresh check is
tools' (tool-support `checkpoint/`).
Checked against integration 6601d02 (sync-scan-config integrated), 2026-11-03; ensure, seed, cold build and the list of
what is not ported against develop 5979393bd, 2026-11-27.

## Boundary

**Owns:** the crates `repo-state`, `watcher`, `index`, `watch-sync`, `builder`, `builder-process` and `vcs`, `crates/tessera/tests/sync/` and `crates/tessera/tests/validation/sync/` (the team manifest's sync lane; `rules/product.md`, R-22).

**Consumes, by import.** Counted with `rg -n "crate::<module>\b" crates/{builder,builder-process,index,repo-state,search,watch-sync,watcher}/src`. The first number counts lines, test files
included; the bracketed number leaves test files out. These are line counts, not distinct uses.

- `crate::store`: 87 [44]. `Store` and its opens, `store::location::database_path`, `remove_database_files`
  (`crates/index/src/project_index/build_project_index.rs:8`).
- `crate::extract`: 54 [26]. `ScanConfig`, `load_scan_config`, `scan_directory`, `build_scope_ignore`
  (`crates/watcher/src/project_index/scan_policy/project_scan_config.rs:5`, `crates/repo-state/src/engine/whole_tree_candidates.rs:7`).
- `crate::resolve`: 6 [6]. The resolution step and dropped-edge resurrection (`crates/index/src/index/resolve_step.rs:8-10`,
  `crates/index/src/engine/reattach_edges.rs:5`). A sync first reopens the languages whose module configs moved
  (`crates/index/src/engine/module_config_step.rs`, over `resolve_base::module_config`), its first pass resolves
  only the changed files' pending references (`crates/index/src/index/resolve_scoped_step.rs`), the rebind only
  reopens (`crates/index/src/engine/rebind_step.rs`), and the sweep then resolves every reference still pending
  (`crates/index/src/engine/sweep_step.rs`). A run over every pending reference (`resolve_step`: a cold build's, and
  the sweep's) goes to `resolve::store_driver::resolve_store_references_parallel` when `IndexOptions.parallel_resolve`
  and `IndexOptions.resolve_workers` give a pool size (`crates/index/src/index/parallel_resolve_for.rs`), otherwise to
  `resolve_store_references_with_progress`; the first pass is always sequential
  (`resolve_store_references_in_files_with_progress`). A cold build runs `resolve_step` then callback synthesis
  (`resolve::synthesis::synthesize_store`, from `crates/index/src/index/synthesis_step.rs`). A sync reruns synthesis
  after the sweep when it is pending (`crates/index/src/engine/refresh_step.rs`, `resolve::synthesis::refresh_synthesis`).
- `crate::shared`: 82 [38]. `ExtractionError`, `PROGRAM_NAME` (`crates/watch-sync/src/watch_sync/sync_failure_reason.rs:3`), and the
  git helpers `canonical_path` and `nearest_existing_directory` (`crates/repo-state/src/worktree/detect_worktree_index_mismatch.rs:7`,
  `crates/repo-state/src/worktree/list_git_worktrees.rs:7`).
- `crate::server`: 29 [13]. The writer and rebuild lock files and their checks come from the server lane's
  `host-lock` crate, through `::host_lock::writer` and `::host_lock::lockfile`
  (`crates/builder/src/builder/cold_build_job.rs:13-16`, `crates/builder/src/builder/open_job.rs:13-16`,
  `crates/builder-process/src/builder_process/take_state_lock.rs:6-11`). The lock record format is the server's
  (`docs/lanes/server.md:421`, "Lazy builder client and writer ownership").
- `crate::tools`: 21 [8]. The search sidecar `SearchWriter`, `search_sidecar_path`, `SearchReader`
  (`crates/index/src/project_index/build_project_index.rs:13`). Sync calls the writer through its `SearchSink` seam
  (`crates/search/src/search/search_sink.rs`), which the tools lane implements
  (`crates/search/src/search/corpus/writer/search_writer_sink.rs:11`).

**Must not:**

- Own transport, the CLI or the server's session and lock-record code. Those are the server lane's
  (`docs/lanes/server.md`). `ccting builder` wiring is server's (server.md, "Current serve wiring").
- Own schema, SQL or store policy (`docs/lanes/store.md`, "Not here"). Sync calls `Store` methods and writes no SQL.
- Parse or extract. Extraction is `crate::extract`'s; sync runs it on a pool (`crates/index/src/index/watched/` for a cold build,
  `crates/index/src/index/run_extraction_pool.rs` for sync re-extraction).
- Write tool text, search ranking or notices (`docs/lanes/tools.md`).
- Load `ccting.json` itself. The only loader call is `load_scan_config`, inside `project_scan_config`
  (`crates/watcher/src/project_index/scan_policy/project_scan_config.rs:18`); the CLI's ignored-repo offer
  (`crates/cli-index/src/index_commands/offer_index_ignored_repos.rs`) also calls it, read-only.
- Take or release a writer or rebuild lock in `build_project_index`, `sync_project_index` or
  `discard_project_index`. Lock policy is the caller's (`sync_project_index.rs:22-23`,
  `discard_project_index.rs:14-15`).
- Copy a helper another lane needs. It moves to the lowest level covering its callers (`docs/CHARTER-small-code-files-2026-10-30.md`, "Where a function lives").

## Public surface

Re-exported from `crates/index/src/lib.rs` (`pub use <folder>::*`). The file is the module the folder's `mod.rs` names.
Test-only items are not listed.

- **project_index/:** `build_project_index`, `sync_project_index`, `discard_project_index`
  (`build_project_index.rs`, `sync_project_index.rs`, `discard_project_index.rs`); `ProjectIndexError`
  (`project_index_error.rs`), the store error with the warnings gathered before it.
- **index/:** `index_repo` (`index_repo.rs`), the cold-build engine; `IndexOptions` (`index_options.rs`; its
  `parallel_resolve` and `resolve_workers` default from `CCTING_NO_PARALLEL_RESOLVE` and
  `CCTING_RESOLVE_WORKERS`; `job_step` makes a sync one step of a job its caller begins and finishes (it sets no mark of its own, calls `step_begin` before its first row write and writes its closing metadata advisory); `scope_digest` is read at a job's start, before its scan reads scope
  (`sync_project_with_store` before it loads `ccting.json`, `sync_repo` for any whole-tree sync that owns its job,
  has git and arrives without one); a cold build and every owned whole-tree sync record it; one with git off empties a
  stored digest);
  `IndexProgress`, `IndexPhase` (`index_progress.rs`, `index_phase.rs`); `IndexResult`, `IndexTimings`,
  `ResolutionOutcome`; `UnsupportedExtensionCount { ext, count }` (`unsupported_extension_count.rs`);
  `FileBundle`, `FileOutcome`; `extract_one` (the never-cancelled wrapper over `extract_one_with`), `run_extraction_pool`,
  `write_bundles`, `kernel_error_entry`; `new_index_result` (`new_index_result.rs`), the result a build or a sync's
  re-extraction starts from; `now_ms` (`now_ms.rs`), the clock reading rows are stamped with (`with_cancel_mirror`
  is crate-internal); `index_state_value` (`index_state_value.rs`, public at the crate root: `index/mod.rs` re-exports it and `lib.rs` re-exports `index::*`), the name
  stored under `INDEX_STATE_KEY` for an `IndexState` (indexing, complete, partial, failed); the inverse of the
  status reader's crate-private `parse_index_state`.
  `FileOutcome` follows the fork's per-file count (sync-files-errored-count, fork 4fdda779 index.ts:2702-2720): a
  `parser_error` is `Errored`; a `KernelError::Cancelled` is `Failed` with code `kernel_cancelled` (S-123,
  `kernel_error_outcome.rs`, `kernel_error_entry.rs`); nodes > 0 is `Indexed`; zero nodes with an error-severity entry is `Errored`
  (`files_errored`); zero nodes in yaml, twig or properties (tracked at file level) is `Indexed`; otherwise `Empty`
  (recorded, counted in `files_skipped`). Sync re-extracts a `parser_error` or `kernel_cancelled` row even when its bytes
  match, and the stat pre-filter never skips it (K-48, fork index.ts:3972-3977, S-123; `crates/index/src/engine/never_parsed.rs`,
  `SyncCandidate.never_parsed`); other error rows are not retried. Still open (R-11 gaps, sync follow-ups): `SyncResult.failed` omits
  error-bearing files (index.ts:4081), and a grammar-unavailable file stores a zero-node row where the fork stores
  none (index.ts:2671).
- **overlay/:** `overlay_changes` (`overlay_changes.rs`), an overlay's change set from version control (diff since the
  base's revision plus uncommitted paths). `build_overlay` (`build_overlay.rs`): builds an overlay of a working copy's
  changed files over its base through the overlay write handle. The pin and the build-under-way mark are written in
  one write before any row; resolution follows the caller's `resolve` (the builder's resolves), on the handle over the merged view, and there is no search sink. `finish_overlay` (`finish_overlay.rs`):
  finishes a build its mark shows stopped, by syncing again; `None` when no build is under way. `OVERLAY_BUILD_KEY`
  (`overlay_build_key.rs`): the overlay's mark of a build under way. A sync of an overlay layer that is cancelled
  partway leaves its marks. A catch-up leaves both the layer's incomplete mark and `OVERLAY_BUILD_KEY`; a direct
  `sync_paths` leaves the incomplete mark only. The next catch-up or sync finishes the work and clears them
  (`crates/tessera/tests/sync/overlay_wire.rs` cancel rows). `fold_in` (`fold_in.rs`): folds the paths changed
  between the base's recorded commit and HEAD, the uncommitted paths it held, those dirty now and the paths of the zero-node rows it heals, into the base (a whole-tree
  reconcile when a scope file is among them);
  `None` when no fold is under way and HEAD is the base's recorded commit, the scope digest differs, or no path changed and none is dirty or held. Before its first row write, and only for a fold that writes one, it begins its job and marks the fold (`FOLD_IN_KEY`)
  under the incomplete mark, and keeps naming its last finished revision; a resumed fold, or one that heals a zero-node row, is begun at its start. A fold that writes no row
  records the moved revision in one unmarked write, with no mark and no raised write count (rules 52, 56). Paths inside an index data folder
  are in none of its path sets and are never a scope file. `fold_stamp` records the landed revision last; an unfinished fold is folded again.
  `base_claim` (`base_claim.rs`) returns `ClaimedBase` (`claimed_base.rs`: `pin`, `commit`, `job_under_way`). It refuses a base with no
  settled revision (empty commit, fold under way, moving revision) as `BaseMoving`, and reports the incomplete mark as `job_under_way`, which
  `catch_up_overlay` refuses wherever it takes a new pin and ignores for an existing pin that still matches. A layer's currency and job mark read its own
  completion (`LayeredStore::own_completion`); the stack's completion labels answers `incomplete-index`.
  A fold re-walks the whole tree when a scope file is among its paths, or when a resumed fold finds the digest
  changed. With no fold under way, a changed or missing digest skips the fold: `sync_base`'s whole-tree sync records the
  new digest, in one unmarked write when it writes no row (rules 52, 56). A named sync keeps the stored digest. When
  version control cannot name its rule files, the digest carries a stable `unknown` marker: the catch-up walks once when
  the list first becomes unreadable, and again when it is readable.
  A request layer read after its base moves and before its catch-up answers `StaleLayer`. A layer's `ccting.json`,
  root `.gitignore` and `info/exclude` edits each rebuild it on the next catch-up.
  Each layer records `LAYER_SCOPE_DIGEST_KEY` (`layer_scope_digest_key.rs`) with its revision; it is emptied at build
  start. A layer whose digest is missing, empty or changed is rebuilt. A layer's own scope digest and own commit are
  read with `LayeredStore::own_metadata`, so a layer that recorded none reads as changed (rebuilt) or Stale, never
  current from its base's values; the fold key stays a merged read, so a folding base is seen. Every build syncs the version-control changes
  plus the paths whose scope differs from the base (`scope_changes`); paths now out of scope are hidden by a
  deleted-path marker, and absent paths in a sparse folder are left to the base.
  A catch-up that finds HEAD moved but no file changed (an empty commit or an amend that changes no file) records the new
  commit and dirty set in one write, sets no incomplete mark and leaves the write count as it was (SPEC rule 56, bullet 3).
  `FOLD_IN_KEY` (`fold_in_key.rs`) and `OverlayError` (`overlay_error.rs`).
- **resolve_pool/:** `effective_resolve_workers` (`effective_resolve_workers.rs`), how many resolver workers a run gets,
  `None` for sequential (the fork's `resolvePoolSize`: none with parallel resolution off; an explicit count, 0 for
  none, capped at 16; else the machine's parallelism less one, at most 4 and within its memory budget, and no pool
  below 2); `PoolMachine` (`pool_machine.rs`), the parallelism, memory budget and database size it sizes against;
  `read_pool_machine` (`read_pool_machine.rs`), which reads them.
- **status_facts/:** `read_index_status_facts` (`read_index_status_facts.rs`), the facts `status` reports about an
  index, read from a `&Store` and the project root; it writes nothing (fork 4fdda779 index.ts:1097-1117, 2184-2215,
  2992-3013). `IndexStatusFacts` (`index_status_facts.rs`): `state`, `built_with_version`,
  `built_with_extraction_version`, `stale` (the fork's `isIndexStale`, behind the text hint), `frameworks_changed`,
  `reindex_recommended` (`stale` or frameworks changed, the JSON field; codegraph.ts:1322) and `health`
  (`shared::IndexHealth`); `IndexState` (`index_state.rs`: `Indexing`, `Complete`, `Partial`, `Failed`);
  `FrameworkChanges { added, removed }` (`framework_changes.rs`, sorted, each name once); the metadata keys
  `INDEX_STATE_KEY`, `FRAMEWORKS_SINCE_INDEX_KEY`, `RESOLVER_FRAMEWORKS_AT_INDEX_KEY` and `FRAMEWORKS_AT_INDEX_KEY`
  (the fork's names; the last is also exported at the crate root). A full index sets `INDEX_STATE_KEY` to "indexing",
  then to how the build ended (`stamp_index_state`; a build that returns an error first leaves "indexing",
  `index_repo`), and a successful one stamps the module-config snapshot under `MODULE_CONFIG_METADATA_KEY`, nested
  configs resolution read included (`stamp_module_config_snapshot`, fork `src/index.ts`:1020-1025) and the three
  framework keys
  (`stamp_indexed_frameworks`), with the git state, the build stamp and the state itself, in one `Store::finish_index_job`
  (`finish_index_build`; a failed finish fails the build); a sync follows the
  frameworks (`follow_sync_frameworks`). Health (`index_health.rs`) sorts each file into its two lists by
  `shared::missing_symbols`, the rule the store's `failed_parse_count` also counts by (fork index.ts:2992-3013): a
  `parser_error` row needs a re-index; a zero-node row in a file-level-only language is in neither list; a zero-node
  row with a parse error, `kernel_cancelled` included, has parse errors; a zero-node row with no error needs a
  re-index; a row with nodes has parse errors when one of its errors is a `parse_error`. Both lists are sorted by path.
  Called by cli-index's `status`, in both output formats (`with_index_facts.rs`, under `status_cli_command.rs`, answered by the machine server); tool-status does not read it yet (S-134).
  A whole-tree walk's closing write (a cold build, a whole-tree sync, a fold that walks the whole tree, a layer that walks its whole folder) records three not-indexed counts from discovery's `ScanSkipStats` (server spec rule 46), each a decimal string, `0` when none:
  - `NOT_INDEXED_PASSED_OVER_KEY` (`not_indexed_passed_over`): source files passed over for their extension (`passed_over_code`: a Linguist programming extension Ting does not parse).
  - `NOT_INDEXED_PASSED_OVER_DATA_KEY` (`not_indexed_passed_over_data`): data, config, markup and prose files passed over (`passed_over_data`).
  - `NOT_INDEXED_IGNORED_DATA_KEY` (`not_indexed_ignored_data`): every path the walk left out because something ignores it (`ignored_paths`; a folder ignored whole counts once). An ignored path is never not-indexed; it counts as data (ADR 0078).

  `NOT_INDEXED_IGNORED_PATHS_KEY` (`not_indexed_ignored_paths`) is retired. Nothing writes it, and every closing write that finishes a job removes it (`Store::finish_index_job_removing`). A write that touches no rows can't remove a key, so the key stays until the next such finish. A pass over named paths leaves the counts as they were. A layer cleared for a rebuild loses all four with its rows.
  A layer's counts follow what version control says of its folder (`folder_is_sparse`,
  `crates/index/src/overlay/folder_is_sparse.rs`, through `layer_count_changes`): a folder holding the whole tree (or with no
  version control) writes its own counts; a sparse folder's walk writes none of the counts and removes all four from its own layer, so reads fall back to the base; when version control cannot tell, the layer's own counts are left as they were.
  Readers take them with `Store::metadata`. Files stored with failed parses or no symbols are counted live from rows,
  not here (server spec rule 46).
- **engine/:** `sync_repo` (`sync_repo.rs`, whole-tree reconcile); `sync_paths` (`sync_paths.rs`, named paths);
  `SyncResult` (`sync_result.rs`); `changes_since_index` (`changes_since_index.rs`, read-only bounded count,
  shared per root); `count_changes_since_index` (`count_changes_since_index.rs`, the same count inline, unbounded);
  `end_freshness_measurements` (`end_freshness_measurements.rs`, stop and join every live count, S-40);
  `ChangesSinceIndexOptions` (`changes_since_index_options.rs`); `PendingChangeCounts`
  (`pending_change_counts.rs`). Crate-internal: `heal_zero_node_rows` and `refresh_stats` (`heal_zero_node_rows.rs`,
  `refresh_stats.rs`). In repo-state's `engine/`: `merge_candidates` (`merge_candidates.rs`, pub, called by index);
  `SyncCandidate` carries `tracked_stat` (stored size and whole-ms mtime) and `never_parsed`; `PathChange::Restat`
  (same content hash under a new stat: keep the rows, refresh the record's stat).
- **watcher/:** `FileWatcher` (`file_watcher.rs`), the live handle; `WatchOptions` (`watch_options.rs`); `ChangeSet`
  (`change_set.rs`); `WatchStartError` (`watch_start_error.rs`); `is_scope_file` (`is_scope_file.rs`): scope files by name, which the fold
  reads to choose a whole-tree reconcile; with `is_in_data_folder` and `is_always_ignored` it names the index folders as
  `source_files::is_index_folder` does: `.ccting`, `.ccting-*`, `.codegraph`, `.codegraph-*`, and the index folder itself when it is a plain name.
- **watch_sync/:** `WatchSync` (`watch_sync.rs`), the watcher joined to the engine; `WatchSyncOptions`,
  `WatchSyncError`; `SyncRunner` (`sync_runner.rs`), the seam a host or test gives the driver; `sync_with_store`;
  `PendingFile` (`pending_file.rs`, the stale-result banners); `is_file_state_current`, `classify_store_error`.
- **builder/:** `BuilderService`, `BuilderServiceOptions` (`builder_service.rs`, `builder_service_options.rs`);
  `BuilderRequest`, `BuilderToServer`, `BuilderReply`, `BuilderPush` (the JSON-line messages); `init` and `index` also
  push their build's progress before the reply: op `progress`, `request` (the request id), `progress` with `phase`,
  `current`, `total`, and `currentFile` when there is one (`BuildProgress`, `build_progress.rs`). It carries every phase
  change, whole-percent steps and the last item, scan counts at 1 and every 1000, the build's first pulse, and any
  report a second or more after the last one pushed (`ProgressThinning::keep`, `progress_thinning_keep.rs`); `EnsureOutcome`,
  `CatchUpOutcome` (`catch_up_outcome.rs`, the `catchUpLayer` answer); `BuildAnswer`, `InitAnswer`, `SyncAnswer` (`build_answer.rs`, `init_answer.rs`,
  `sync_answer.rs`, the `init`, `index` and `sync` answers);
  `UnbuiltDirectory` (a plain root refused for being inside git answers a bare `none`, with no `unbuilt`; a first-open catch-up that fails for good is owed, and the next `ensure` queues it again); `BuilderFreshness`, `BuilderTimings`, `JobEvent`; `format_job_line`; `HousekeepingHook`
  (`housekeeping_hook.rs`, kept but not called yet); `PathsSync`, `RefusedPath`, `RefusalReason` (`sync_paths`'s answer).
- **registry/ (`builder::registry`):** each registered root has a record under `<state>/projects/` (`RegisteredProject`,
  the fork's fields; `register_project`, `registered_project_of`, `list_registered_projects`, `unregister_project`). A
  root registered over a base (server spec rule 11) also has a layer record, `ProjectLayer { root, kind, base }`, at
  `<state>/project-layers/<record file name>` (`layer_path`, read by `project_layer_of`). It sits outside `projects/`,
  so the record and the projects list keep the fork's shape and neither the fork nor `list_registered_projects` reads
  it. `kind` is a `ProjectKind`, spelled as the store's layer kinds: `overlay`, a layer over the base's index; or
  `index`, the root's own index, which has a layer record `{kind: index, base}`. Kind and base are chosen at registration through
  `RegisterOptions::kind` and `RegisterOptions::base`; the caller passes the base's canonical root. They are fixed from
  then on: re-registering with the same kind and base changes nothing; another kind or base is refused
  (`InvalidInput`, nothing written), with a message naming the folder's current kind and base; an overlay with no
  base, and a base for a root that is not an overlay, are refused the same way; a layer record that cannot be read is
  left in place, and a registration that names a kind or base over it is refused. `register_project` writes the layer
  before the record and removes the layer it wrote when dropping the replaced index fails. `unregister_project` removes the record, then the layer. `copy_in_applies`
  answers false whenever a root has a layer file, read or not, so a folder registered over a base never takes the
  copy-in path. `register_project_over` registers a folder over a base after checking the base through the
  version-control seam. It refuses the base (`InvalidInput`, nothing written) when the base is the folder itself, does
  not exist, is not a working copy of the folder's repository (not the root of a working copy, or one with another
  shared store), when the base's chain of recorded bases leads back to the folder, or when a layer record on that
  chain exists but cannot be read. A folder that already has a layer is not checked again: it keeps its base and
  refuses another. A version-control failure other than "not a working copy", or a failure to tell whether the base
  exists, is returned as an error with nothing written. `register_project` takes the base as given.
- **builder_process/:** `run_builder` (`run_builder.rs`); `BuilderProcessOptions` (`builder_process_options.rs`);
  `BuilderClient`, `BuilderClientOptions`, `BuilderClientTimings` (the server's side); `BuilderClient::sync_paths`;
  `BuilderClient::register(root, base, kind)`: registers `root` over `base` as a `kind` layer in the builder and answers
  the `RegisteredProject`; refusals carry the registry's message.
- **index (path scope):** `path_scope_in` (the index folder named or the default), `ScopeVerdict`
  (`ScopeVerdict::of`): whether sync takes one named path.
- **queue/:** `BuilderQueue`, `BuilderQueueError`, `BUILDER_QUEUE_FILENAME` (`builder_queue.rs` and siblings);
  `JobKind`, `QueuedJob`, `QueueState`; `QueueClock`, `SystemClock`; `BUILDER_LEASE_TTL` (3 s,
  `builder_lease_ttl.rs`, re-exported for `builder_process`).
- **worktree/:** `detect_worktree_index_mismatch`, `WorktreeIndexMismatch`, `worktree_mismatch_notice`,
  `worktree_mismatch_warning`; `git_worktree_root`, `git_common_dir`; `list_git_worktrees`, `GitWorktreeEntry`;
  `pick_nearest_indexed_sibling`, `SiblingIndex`; `GitCommitDistance`, `CommitDistance`;
  `classify_nested_repository_vcs`, `nested_repository_below`, `NestedRepository`, `NestedVerdict`.
- **git/:** `Vcs`, `GitVcs` and `CallControl` (re-exported from `::vcs`), and, for tests, `FakeVcs`, `TestDir` and `temp_dir`. The
  worktree functions that ask git take a `&dyn Vcs`; the notice, the warning and `pick_nearest_indexed_sibling` take
  none. Calls through `GitVcs` are ccvcslib's bounded reads (10 s without progress, 60 s in all); its copy, write and
  build-id calls, its stored-object read and `remote_refs` are unbounded (ccvcslib's `Vcs` doc names them). Sync's production callers get their
  `Vcs` from `shared::git::default_vcs()`.
- **crate `vcs`** (sync's): its `src/` holds only `lib.rs`, one `pub use` that re-exports the part of ccvcslib
  v0.6.8's public surface (the workspace pins tag `v0.6.8`) this workspace uses: `Vcs`, `GitVcs`, `GitEnvPolicy`,
  `VcsError`, `VcsFailure`, the ignore-rule answer types `IgnoreRuleFile` and `IgnoreRole`, the other answer types,
  and `CallControl`, the deadline and cancel handle a `GitVcs::under` call runs under. It spawns nothing
  itself. Tools' version-control calls go through ccvcslib:
  tool-support calls it directly (as do the `shared::git` helpers it uses), tool-blast and tool-orphans through
  `default_vcs`. Every sync read of version-control state goes through ccvcslib v0.6.8 (`locate_repository` through
  `Vcs::worktree_link` and `Vcs::shared_store`, `judged_worktree` through `Vcs::worktree_link`, the scope digest
  through `ignore_rule_files_by_role`).
  The watcher's `.git` name tests are path filters, not version-control reads. `VcsError::Failed`
  carries a `VcsFailure` (message, and git's exit status when git exited with one); `VcsError::Stopped` says a call
  passed its `CallControl` deadline or was cancelled before it answered. The checkpoint dirty hash's
  byte-faithful read is ccvcslib's `Vcs::uncommitted_paths` (tools' `checkpoint/read_dirty.rs` is its caller): the
  paths `git status --porcelain=v1 -z --untracked-files=all --no-renames -- .` lists, as raw bytes relative to the top
  level, each with its content (`PathContent`), sorted as the fork hashes them: lossy UTF-8 decode compared by UTF-16
  code units, ties by bytes. The top level is read as the fork's `gitTopLevel` reads it, with one LF dropped (on
  Windows, then one CR). `working_copy_root` and `shared_store` strip exactly one trailing line feed. ccvcslib finds
  git on absolute `PATH` entries only.
- **git_state/:** `begin_git_index_state` (`resumes`: a job cut short leaves a stored dirty set that is not trusted), `clear_git_index_state` (its caller must hold the incomplete mark), `finish_git_index_state`, `git_changed_paths`, `GitIndexSnapshot`,
  `indexed_dirty_paths`, `INDEXED_AT_COMMIT_KEY`, `INDEXED_DIRTY_PATHS_KEY`, `INDEXED_WITH_VERSION_KEY`,
  `INDEXED_WITH_EXTRACTION_VERSION_KEY`, `SCOPE_DIGEST_KEY`: the digest of the scope files (`ccting.json`, root
  `.gitignore`, the files `Vcs::ignore_rule_files` names, and in a linked worktree the common dir's `info/exclude` when
  it differs from the worktree's own), recorded with the revision.
- **hooks/:** `install_git_sync_hook_vcs`, `remove_git_sync_hook_vcs`, `is_sync_hook_installed_vcs` (over `GitVcs`),
  `is_git_repo_vcs` (over a `&dyn Vcs`); `install_sync_hook_in`, `remove_sync_hook_in`, `sync_hook_installed_in`;
  `GitHookName`, `GitHookResult`, `DEFAULT_SYNC_HOOKS`.
- **policy/:** `watch_disabled_reason` (`watch_disabled_reason.rs`), `WatchProbe` (`watch_probe.rs`), `detect_wsl`,
  `is_windows_drive_mount`, `parse_debounce_env`.
- **search/:** `SearchSink` (`search_sink.rs`), the seam; `NoSearchSink`, `RecordingSearchSink`, `SinkCall`;
  `discard_index` (`discard_index.rs`).

**Entry points other lanes call, with their current signatures:**

`build_project_index` (`crates/index/src/project_index/build_project_index.rs:37-44`):

```rust
pub fn build_project_index(
    root: &Path,
    db_path: &Path,
    options: &IndexOptions<'_>,
    store_busy_timeout: Duration,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<IndexResult, ProjectIndexError>
```

`sync_project_index` (`sync_project_index.rs:25-32`) takes the same parameters and returns
`Result<SyncResult, ProjectIndexError>`.

`discard_project_index` (`discard_project_index.rs:19`):

```rust
pub fn discard_project_index(db_path: &Path) -> io::Result<Option<String>>
```

`changes_since_index` (`crates/repo-state/src/engine/changes_since_index.rs:31-35`), the status tool's count. It is the fork's
`measurePendingChanges`. It runs in a worker, with at most two live workers and a default bound of 8 s (the fork's
`MEASURE_TIMEOUT_MS`), and `None` means unknown. A test process can set the default bound with
`set_default_measurement_timeout(Duration)` (`set_default_measurement_timeout.rs:11`), the fork's `timeoutMs`. It is
process-wide, options already built keep their timeout, and production never calls it. Don't call it in the crate's
unit-test binary; serialise it with `end_freshness_measurements()` callers. Overlapping calls on one lexically resolved root share the first call's worker and answer (K-17).
Admission takes the registry with a blocking, poison-recovering lock, so a same-root caller always joins and lock
contention never answers unknown (S-44). The 8 s bound starts after admission: it does not count the wait for the
registry lock. The caller's clock is sampled once, by the owner, after the lock is released; joiners never sample.
A clock that re-enters measurement on the same root is unsupported (it deadlocks); another root is fine.
Only one sharer gets a store error as it was. The others get `StoreError::Unreadable`, with the index path and the
original message (S-40).

```rust
pub fn changes_since_index(
    root: &Path,
    store: &Store,
    options: &ChangesSinceIndexOptions<'_>,
) -> Result<Option<PendingChangeCounts>, StoreError>
```

`count_changes_since_index` (`count_changes_since_index.rs:16-20`) is the same count, as the CLI's `status` calls
`getChangedFiles`. It runs on the caller's thread and connection, with no worker, bound or slot. Both share one
core (`count_change_core.rs`).

```rust
pub fn count_changes_since_index(root: &Path, store: &Store, scan: &ScanConfig) -> Result<PendingChangeCounts, StoreError>
```

`end_freshness_measurements()` (`end_freshness_measurements.rs:8`) is the fork's `endFreshnessMeasurements`, for a
server about to exit and for tests. It asks every live worker to stop, then waits until each has exited. A worker
inside a native store or file call finishes that call first, so there is no total time bound (S-40). New calls
answer unknown while it runs.

`measurement_test_lock()` (`probe` in `crates/repo-state/src/engine/measurement_test_lock.rs`, compiled under
`#[cfg(any(test, feature = "test-support"))]`, re-exported as `engine::measurement_test_lock` and
`::repo_state::measurement_test_lock`): the poison-recovering guard serializing tests that share the measurement
registry; tests in server-host, cli-host and cli-botlink hold it, server-host's daemon-stop tests while `Engine::stop`
calls `end_freshness_measurements` (#5308).

`run_builder` (`crates/builder-process/src/builder_process/run_builder.rs:36-40`):

```rust
pub fn run_builder<R, W>(stdin: R, stdout: W, options: BuilderProcessOptions) -> i32
where
    R: Read + Send + 'static,
    W: Write + Send + 'static,
```

`BuilderProcessOptions` (`builder_process_options.rs:10-20`) has the fields `service: BuilderServiceOptions`,
`exit_grace: Duration`, `queue_busy_wait: Duration` and `queue_retry: Duration`. With `queue_busy_wait`, a dead
builder's lease is waited out for its 3 s TTL plus 1 s (4 s); the client's up wait is the fork's 8 s (S-52).
`builder_process::stand_in_builder` (compiled for tests and under the `test-support` feature) is test support: it runs a
`/bin/sh` stand-in builder through a client, for other crates' tests too.

The builder's shutdown follows the fork (S-64, sync-builder-ends-with-server; fork 4fdda779
`builder/main.ts:148-175`, `service.ts:190-206`):
- **Signals.** On unix, SIGTERM and SIGINT handlers are installed before `builder.pid` and give grace 0; off unix none are installed, so the builder stops through its stop request or a closed stdin, with the `exit_grace`. `builder.pid` keeps `serverPid`: the parent pid on unix, `null` elsewhere. A closed pipe gives the 30 s `exit_grace`, unless a signal was already recorded. The first shutdown wins, so a SIGTERM after the pipe closed is ignored and the grace runs: the parity adapter signals the builder after the server, as the fork's harness does.
- **Every path.** Shutdown is idempotent: stop, remove `builder.pid`, exit 0.
- **The queue.** It closes at once and refuses enqueue, retry and lease (`BuilderQueue::close`, `BuilderQueueError::Stopping`). Waiting rows stay in the durable QueueKit file (R-13), where the fork's in-memory queue drops them; their waiters still fail with the stopping error.
- **Holds.** Hold teardown is bounded at 2 s (`builder_service_stop.rs:13`). A root still busy is left held, with one "left held" line, which is Ting's own text.
- **API.** `BuilderService::stop(&self, Duration) -> Instant` and `BuilderProcessOptions.stop_signal`.
- **Fences.** None: the fork's rebuild fences (`fence`, `drain`, `unfence`, `fences.releaseAll()`) are not ported. A rebuild by another live process is seen through `is_rebuild_in_progress` (host-lock; for a named folder, builder `is_rebuild_in_progress_in` calls host-lock `is_rebuild_in_progress_at_path` on that folder's `rebuild.pid`, judged against that folder's database identity) wherever the fork checked `rebuild_held`.

The queue's lease is 3 s. Once that lease lapses, `builder.pid` is what keeps a second builder process off a live
builder's jobs. So a caller of `BuilderQueue::open` or `BuilderService::start` outside `run_builder` must hold the
state folder's `builder.pid` (a residual risk, accepted by the coordinator, 2026-11-04). A second open of one queue
file in one process is `Busy`.

Finished jobs stay in the queue file (S-53, R-14): QueueKit's `purge_completed` exists (v1.1.8) but is
not wired in, and the clean-up seam stays a no-op.
`BuilderClient::clean_up_queue(&self) -> Result<usize, WatchSyncError>` asks the builder to run its queue clean-up
(op `cleanUpQueue`, Ting's own, answered `{ "removed": n }`). It is a no-op that returns 0. Sync does
not schedule it: the server's maintenance window does (R-15).

`BuilderClient::sync_paths(&self, root: &str, paths: &[String]) -> Result<PathsSync, WatchSyncError>` sends
`syncPaths` (`root`, `paths`). Each named path is refused with `outsideRoot` (absolute, a `..` component, or a symlink,
dangling or not, that leads outside the root), `ignored` (the scope ignores it) or `notIndexable` (not a source file).
The accepted paths, normalized, sorted and de-duplicated, are synced as one watch-sync job before the reply. The answer
is `PathsSync { accepted, refused: [{path, reason}], changed }`. No accepted path queues nothing and answers
`changed: 0`. A root another process owns fails with `LockUnavailable`, with nothing accepted; one the builder doesn't
hold fails with `NotHeld`. A refused path that was indexed keeps its rows.

`register` (`root`, `base`, `kind`), Ting's own op: the builder runs the registration with the base checked
(`register_root`). When the root has an index and no layer yet, it closes that index while keeping its `writer.pid`,
drops it without taking a lock and opens the root again: an overlay builds through catch-up, and an index layer
cold-builds, unless `CCTING_NO_AUTO_SEED` is `1`: then rehold builds neither, queues nothing, frees `writer.pid` and
`rebuild.pid`, and leaves the root out of `building`, unheld. The reply is the `RegisteredProject`, or `Failed` with the registry's reason unchanged.

`catchUpLayer` (`root`, `timeoutMs`): catches up a held root (for a layer, its no-refresh catch-up over its base) and waits up
to `timeoutMs`. It answers `ok:true` with `{"kind":"caughtUp"}` when the catch-up finished, or `{"kind":"timedOut"}` when the
bound passed first, including another writer's lock held past it. A timed-out catch-up keeps going, so a later call answers
`caughtUp`. A call while a catch-up of the root waits joins it; a running one is not joined. Failures: `NotHeldError` for a root the
builder does not hold, `LockUnavailableError` for a root another process owns when the request starts, and `Error` for a
release, a stop (contention included), a queue refusal, a contended job the queue did not retry, or the job's own failure.
`BuilderClient::catch_up_layer(root, timeout)` sends it with no client-side timeout.

`init`, `index` and `removeIndex` (`root`), Ting's own ops, and `sync`, answer when their work is done, with no timeout. `init`
(`init_root.rs`) answers an `InitAnswer`, `{"outcome":"alreadyInitialized","root"}` or `{"outcome":"built","build":<BuildAnswer>}`;
`index` (`index_root.rs`) rebuilds an initialized root from nothing and answers the `BuildAnswer`; `removeIndex`
(`remove_index_root.rs`) lets go of the root, deletes its data folder and answers `{"removed":bool}`; `sync` answers
`{"filesChanged":n,"sync":<SyncAnswer>}`. The clients are `BuilderClient::init`, `index`, `remove_index` and `sync_result` (the whole
`SyncAnswer` for a sync; there is no `usize` form). An explicit build skips `admit_cold_build`; the server keeps the unsafe-root refusal.
`BuilderClient::index` forgets the root client-side (held, building, freshness) before it asks, since the builder lets go of the
root to rebuild it; the next `ensure` holds it again. The builder's `init` claims the root in `building` before it makes the
data folder or discards a database left without its schema, so no seed or cold build of the root starts until init's own build
has ended. An already-indexed root answers `alreadyInitialized` before it is claimed, so an `ensure` meanwhile answers `ready`.
A database file there that is neither an index nor left without its schema (`store::location::has_schemaless_db`: zero-length,
or SQLite with no schema) answers `Error` naming its path, and nothing is touched: no data folder, no `.gitignore`, no discard.
The remedy text is the server's (`cli-index foreign_db_remedy`), given before routing. A schemaless file is discarded and the
root builds as a new one.
The `index` request takes an optional `quiet` (absent means false); the clients are `BuilderClient::index(root, quiet)` and
`index_in(root, folder, quiet)`. `init_in_with_progress` and `index_in_with_progress` hand the build's progress reports to a
callback on the calling thread, in order, before the call returns.
`init` and `index` hold the folder's `writer.pid` from before the build until after `errors.log` is written. After a build
with errors they write `errors.log`, and after a clean one they remove it, as the CLI does; `index` with `quiet: true` leaves
`errors.log` untouched. `removeIndex` refuses with 'Another index rebuild is already in progress.' (`REBUILD_IN_PROGRESS_MESSAGE`, also the answer of `seedWorktree` and `init`; `index` is not answered with it: a root it cannot close is refused as "the index of <root> is in use", `close_held_root.rs`) when another process holds
`rebuild.pid`, and with the held-writer message when another live process holds `writer.pid`; in both cases nothing is
deleted. Otherwise it holds `writer.pid` through the deletion.
A builder job that panics is caught: it ends as Failed with the panic's message, its End line is logged, it is finished in
the queue, and the runner goes on to the next job. A cold build that panics also frees `rebuild.pid` and counts as a failed
build. The builder's `init` takes the folder's `writer.pid` right after it claims the root and before it readies it, so it
discards a schemaless database only under that lock; another live writer refuses `init` with nothing touched.

The maintenance window (R-15, R-19, sync-maintenance-job). The server's entry is
`BuilderClient::run_maintenance(&self) -> Result<MaintenanceReport, WatchSyncError>` (op `runMaintenance`). It has
no reply deadline, because a window waits behind syncs and cold builds; a builder exit or stop still ends the wait.
`run_maintenance` (`crates/builder/src/builder/maintenance/run_maintenance.rs`) queues every step under one lock as its own
lowest-class job, in this order:
1. `MaintainCleanUp`;
2. one `MaintainTruncateWal` per root the builder holds and owns (open, not closed);
3. `MaintainRemoveGone`;
4. `MaintainPins`.

A sync or cold build queued meanwhile runs before any step still waiting (R-19: a client waits at most for the
step running). The reply is `MaintenanceReport { steps: Vec<MaintenanceStep> }`, in execution order. Each
`MaintenanceStep { step, root, outcome }` has the job kind's wire name, the root (truncate steps only) and a
`StepOutcome`: `Done(text)`, `Failed(text)` or `NotAvailable(reason)`. A failed or unavailable step does not stop
the ones after it; a stop or an enqueue failure ends the window with an error. With no held root, the report still
carries one truncate entry, `Done("no index is held by the builder")`.

What runs today:
- Clean-up calls the queue's clean-up, the same no-op seam as `clean_up_queue`.
- Maintenance makes no network call and reads no Kit checkout path recorded at build time (SPEC rule 17).
- Truncate calls `Store::truncate_wal` on each held root (R-13: never PersistenceKit directly): `Checkpointed` gives
  `Done("TRUNCATE checkpoint ran")`; `Refused` or a root this builder does not hold gives `Failed`. It is never
  `NotAvailable`.
- Remove-gone runs `sweep_worktrees` over the registry and releases vanished held roots (`remove_gone_step`); it is `Done` with both counts, and never fails. Pins is `NotAvailable` too: the step reads no registry
  and does nothing (`maintenance/maintenance_job.rs:24-31`); the builder has no pinned-root step, and the server host opens
  pinned roots (`crates/server-host/src/pinned_open/`).

The truncate set is the roots this builder holds, not a registry-wide inventory. The server's timer and persisted
window record are server-maintenance-window's work, not this feature's.

`detect_worktree_index_mismatch` (`crates/repo-state/src/worktree/detect_worktree_index_mismatch.rs:18-22`):

```rust
pub fn detect_worktree_index_mismatch(
    vcs: &dyn Vcs,
    start_path: &Path,
    index_root: &Path,
) -> Option<WorktreeIndexMismatch>
```

**`IndexOptions.scan`** (`crates/index/src/index/index_options.rs:15-17`) is `pub scan: Option<ScanConfig>`. Per its doc,
`None` loads `ccting.json` at the project entry points, and `Some`, even empty, is authoritative. Low-level
`index_repo`, `sync_repo` and `sync_paths` use zero-config settings without loading. The resolution is
`project_scan_config` (`project_scan_config.rs:12-20`): `Some` is cloned, `None` calls `load_scan_config(root)` once
per operation, with `root` the scan root, not the database's parent. Called from `build_project_index.rs:62` and
`sync_project_with_store.rs:45`.

**`WatchOptions.scan_config`** (`crates/watcher/src/watcher/watch_options.rs:15-17`) is
`pub scan_config: Option<Arc<dyn Fn() -> ScanConfig + Send + Sync>>`. `None` falls back to
`project_scan_config(&root, None)` (`crates/watcher/src/watcher/watch_state_new.rs:26-28`). The source is called at start and
again when a scope file changes (`watch_options.rs:15-16`).

## Module map

| Folder | Holds |
|---|---|
| `builder/` | The in-process builder: held roots, job runner, JSON-line messages, service and threads. |
| `builder_process/` | The builder as a process (`run_builder`) and the server's `BuilderClient`. |
| `engine/` | Incremental sync: whole-tree and by-path reconcile, removal, resurrection, the bounded status count. |
| `git/` | `Vcs` and `GitVcs` (from `::vcs`), and the test support: `FakeVcs`, `TestDir`, `temp_dir`. |
| `git_state/` | Commit and dirty-path state, and the build stamp's version keys, kept in the store's metadata. |
| `hooks/` | Git sync hooks: install, remove, detect, marker blocks. |
| `index/` | Cold build: `index_repo`, extraction pool, bundle writes, resolution step, synthesis step, progress and results. |
| `policy/` | Watch policy: whether the watcher runs, WSL and Windows-drive checks, debounce override. |
| `project_index/` | Shared build, sync and discard; scan policy; search settlement; project errors. |
| `queue/` | The job queue on a QueueKit file: job kinds, coalescing, retry, status. |
| `search/` | The `SearchSink` seam, its no-op and recording sinks, the sidecar call points. |
| `watch_sync/` | The watcher joined to the engine: sync scheduling, retry and degrade, re-arm, pending files. |
| `watcher/` | The live watcher: `notify` setup, debounce, scope filter, git-operation holds, degrade. |
| `worktree/` | Worktree listing, borrowed index, nested repositories, nearest indexed sibling. |

## Fork to Rust mapping

This mapping was made at f2b04c92 in `/Users/bob/devlop/team-codegraph/design/codegraph-ours`, from
`git ls-tree -r --name-only f2b04c92 crates/{builder,builder-process,index,repo-state,search,watch-sync,watcher}/src`. R-18 moved the reference to 4fdda779; what changed is in
`workcrews/sync/ledger/reports/sync-r18-catchup.md`. The lane breakdown is `workcrews/sync/ledger/reports/sync-breakdown.md`.

| Fork file or area | Rust folder | State |
|---|---|---|
| `src/sync/index.ts` (33 lines; its header lists the components) | `index/`, `engine/`, `project_index/`, `git_state/` | Ported in pieces; `index/mod.rs` and `engine/mod.rs` cite the fork's `src/extraction/index.ts`. |
| `src/sync/watcher.ts` (1238 lines): `FileWatcher` | `watcher/` | On main. |
| `src/sync/watcher.ts`: scheduling, retry, degrade | `watch_sync/` | On main (`watch_sync/mod.rs` header). |
| `src/sync/watch-policy.ts` (145 lines) | `policy/` | On main. |
| `src/sync/git-hooks.ts` (333 lines) | `hooks/` | On main. Texts: "Known differences", item 9. |
| `src/sync/worktree.ts` (286 lines) | `worktree/`, and `git/` | On main. |
| `src/extensions/host/builder/queue.ts` | `queue/` | On main (`queue/mod.rs` header). |
| `builder/service.ts`, `holder.ts`, `protocol.ts` | `builder/` | On main: the service, held roots and the JSON-line messages (`builder/mod.rs` header). |
| `builder/main.ts`, `client.ts` | `builder_process/` | On main (`builder_process/mod.rs` header cites both). |
| `worktree-lifecycle/git.ts`, listing half | `worktree/list_git_worktrees.rs` | On main (`worktree/mod.rs` header). |
| `builder/seed-host.ts`; `worktree-lifecycle/seed.ts`, `seed-check.ts` | `crates/builder/src/seed/` | Ported (worktree-seed); copies the search sidecar with the database when it can (below); ensure calls it through `builder/seed_or_build.rs` (U3) and replaces a worktree's own abandoned index (`seed/is_abandoned_index.rs`, `seed/discard_abandoned_index.rs`, `builder/discard_abandoned_root.rs`). |
| `worktree-lifecycle/cold-build.ts`, `teardown.ts` | `builder/cold_build_job.rs` (admission), `builder/run_cold_build.rs` (the cold build, in process); `registry/tear_down_root.rs`, `registry/sweep_worktrees.rs` (teardown) | `cold-build.ts`'s subprocess runner is not ported: `cold_build_job.rs` builds in process (through `run_cold_build.rs`), queued by ensure after the fork's admission (`builder/admit_cold_build.rs`, seed.ts:781-811). Teardown runs as the maintenance window's remove-gone step (`builder/maintenance/remove_gone_step.rs`); the user's explicit removal of a root's index is `builder/remove_index_root.rs`. |
| `worktree-lifecycle/project-registry.ts`, `housekeeping.ts`, `cli.ts` | `crates/builder/src/registry/` | The registry is ported (worktree-seed), with layer records for a folder registered over a base (sync-overlay-registry). The builder's housekeeping pass is the maintenance window's remove-gone step (`HousekeepingHook` is kept, not called). The CLI is the server lane's (`crates/cli-host/src/project_command/`, item 10), as is a release-only housekeeping pass (`crates/server-host/src/housekeeping/`). |
| fresh check (`fresh/checkpoint.ts`) | none in sync (tools': `crates/tool-support/src/checkpoint/`) | On main (tools-fresh, f9727d24); see `docs/lanes/tools.md`. |

## Framework wiring (sync-frameworks-wiring, S-62, S-77)

- **Per file.** `extract_one_with` calls `extract_from_source` (`crates/index/src/index/extract_from_source.rs`): extract's
  `extract_language_source_with` (kernel or markup route, Swift, Rust, C, C++, C#, TypeScript, TSX, JavaScript, JSX, Kotlin, Dart, Lua, Luau and Python walker fallback, stopped by the run's
  `ExtractCancel`), then `append_frameworks`, which
  runs resolve's `extract_frameworks` for the detected frameworks in registry order and appends their nodes and
  references (`framework_reference`). A language error returns before any framework runs (fork `4fdda779`,
  `tree-sitter.ts:10238-10284`).
- **Failures.** Each framework that panics becomes one warning, `Framework extractor '<name>' failed: <message>`, with
  the file path and no line, column or code (S-62 item 2); the other frameworks' output is kept.
- **Cancel** (S-123 step 3). `index_repo_with` and `reextract` run their extraction pool under `with_cancel_mirror`,
  which sets one `ExtractCancel` per run once the run's stop flag is set (checked before the pool, every 50 ms while
  it runs, and after it). A file being extracted stops at its next check point and is recorded `Failed` with
  `kernel_cancelled`; the next sync re-extracts it (`never_parsed`).
- **Segment vocabulary (S-162).** A cold build into a store with no nodes clears the name-segment vocabulary first
  (`Store::clear_name_segment_vocab`); one over a store that already has nodes prunes it once after a successful run
  (`Store::prune_name_segment_vocab`), before the build's finish, so the search stamp is the revision the finish leaves
  (`index_repo_with.rs`; fork index.ts:681, :715-722, :858-865). Every owned sync heals an empty vocabulary under its
  incomplete mark, before its own node writes (`Store::heal_segment_vocab_if_empty_before`, the mark set right before
  the first vocabulary row, never when none is written; `sync_paths` after routing and opening its mark, `sync_repo`,
  which also heals for the syncs `sync_paths` routes to it, before healing zero-node rows; under the index lock every
  caller holds; fork index.ts:1205-1212, :1852-1860). With `job_step` the sync sets no mark of its own: at its first row write it calls its caller's `IndexOptions::step_begin` hook, if given (the fold begins its job there). A failed mark ends the sync
  with its error; other heal errors are ignored. While a server runs its builder holds that lock, so this is where an
  empty vocabulary gets filled. Names a sync deletes keep their vocabulary rows until the next prune, as in the fork.
  Errors from the clear and the prune are ignored.
- **Cold build.** `index_repo` detects once over the sorted discovery paths before extraction (`DetectionContext::framework_names`, through `detect_framework_names_stamped`,
  fork `index.ts:2302-2309, 2505-2515`); workers rebuild the resolvers from those names (`frameworks_named`).
- **Sync.** `sync_framework_names` (`crates/index/src/engine/`) detects nothing for a cancelled sync or one that extracts
  no file. A whole-tree sync detects over discovery's paths; a named-path sync over the stored paths after removals plus
  the additions, sorted and each once (fork `index.ts:2424, 4054-4058`).
- **Detection context.** `DetectionContext` mirrors the fork's (`index.ts:2214-2293`): empty graph queries, a bounded
  lossy `read_file`, every probe contained under the root with symlinks resolved, sorted directory names;
  `file_exists` accepts a contained file or directory (`detection_context_resolution_context.rs:43`).
- **Not ported yet** (Kong, `exchange/Kong/ledger/reports/review-2026-11-09-sync-frameworks-wiring.md`, risks): the
  fork's per-file `frameworksForFile` gate (needed with the first JS framework that declares `appDependencies`); the
  detection staleness cache (a sync re-detects whenever it extracts; same set, more cost); one shared framework set for
  extraction and resolution (`resolve_step` still detects on its own).

## Known differences and open points

1. **The per-file extraction is split** (sync-frameworks-wiring, S-123 step 3): `extract_one_with.rs` (79 lines) holds
   the body, `extract_one.rs` the never-cancelled wrapper, with `recorded_bundle`, `unrecorded_bundle`,
   `read_error_entry` and `kernel_error_outcome` in their own files (R-10).
2. **`crates/builder/src/builder/builder_test_support.rs` is test support.** CHARTER rule 3 counts it as a test file. At 137
   lines of code by R-10's count it is under the ceiling. The Makefile filter leaves out only `*_tests.rs`, so it
   would be listed if it grew past 150.
3. **Open worktree_real failure.** `crates/tessera/tests/sync/worktree_real.rs:71` expected a borrowed index and got `None` once, at
   baseline a3421676. Cause unknown. One diagnostic run passed (56 passed, 0 failed, 5 ignored, 17.46 s). The
   investigator recorded no reproduction. `workcrews/sync/ledger/issues.md` keeps it open. Four
   `[worktree_real trace]` lines are in HEAD and stay until final review. Do not fix by retry, timeout raise, ignore
   or environment change (`issues.md`, "Disposition").
4. **Fork difference on the live holder.** The fork's `codegraph sync` runs beside a live server without a release.
   Ting's sync asks for the release and fails closed (S-26).
5. **Teardown and housekeeping.** Worktree-teardown (breakdown item 9) and the builder's housekeeping pass (breakdown item 6) run as the maintenance window's remove-gone step (`builder/maintenance/remove_gone_step.rs`); `fresh` is
   tools' (tool-support `checkpoint/`, tools-fresh), and the lifecycle CLI is the server lane's (`crates/cli-host/src/project_command/`).
   The worktree registry (`crates/builder/src/registry/`) and
   worktree-seed (`crates/builder/src/seed/`) are ported and wired into ensure (worktree-seed U3,
   `builder/seed_or_build.rs`, the fork's `seedOrBuild`, seed.ts:1044-1107): on a worktree with no index and an
   indexed sibling whose index is not an overlay (SPEC rule 11) and the worktree has no layer record, ensure queues one `Seed` job and waits up to the open wait. It answers `ready` when the copy is
   done (the fork's server reads `seeded` as `ready`), `building` while it is still queued or running, and `none`
   if the copy failed, naming the worktree unless another process gave it an index meanwhile (seed.ts:1080, :1091;
   `seed_or_build.rs`): never a cold build, and the next call tries the copy again. A registered index layer, even one nested under a registered overlay, never takes the copy-in path and gets its own cold build. When the nearest folder at or above the path with a layer record has an overlay record, that folder is held instead (`seed_or_build_with.rs`). A registered layer root with no index never holds an indexed ancestor (server SPEC rule 11; `ensure_root.rs`). The copy takes the search sidecar
   (`ccting-search*.db`, from `search_sidecar_path`) with the database (`ccting.db`, store's `DATABASE_FILENAME`) from the same fenced snapshot (`seed/fenced_snapshot.rs`,
   `seed/stage_search_sidecar.rs`), all or nothing: only when every sidecar file's WAL is empty before and after its copy;
   otherwise the seed installs no sidecar, and the target's first sync job rebuilds it from the store: `SearchWriter::open`
   creates no file, so the check finds none and rebuilds (`project_index/open_hold_search.rs`). The sidecar is installed before the database
   (`seed/install_seed.rs`). The seed writes store's `store::location::GITIGNORE_CONTENT` into a target data folder that has no `.gitignore`; one already there stays as it is (`seed/write_target_gitignore.rs`). It keeps no copy of the text and makes no scratch folder. `seed_gitignore_standard.rs` pins the rule-0 bytes as a literal. A copied sidecar is kept only when its stamp is the copied store's content revision (`Store::content_revision`); one with no stamp, or any other stamp, is rebuilt at the next open
   (`index/search/check_search.rs`). Each `sync`, `catch-up` or `watch-sync` job on a held index root takes the hold's
   search writer, or opens one and checks it against the store, before its first write; a writer whose open or check
   warned is dropped and the job runs without one (`builder/hold_search/take_hold_search.rs`). A fold stamps the sidecar at the store's content revision before its finish (`stamp_batch`); a fold that resumes one cut short (its fold mark was held before `fold_start`) rebuilds the sidecar from the store and stamps it instead (`rebuild_search`), since the resumed sync finds the interrupted paths unchanged and sends none of their rows (`overlay/fold_in.rs`). A sync that finishes a job cut short or never finished (`JobMark::resumes`) does the same in place of its batch (`engine/run_sync.rs`). With no sibling (a sibling whose index is an overlay is none), ensure queues the root's cold build
   (`builder/cold_build_root.rs`, the fork's `seedOrBuild`, seed.ts:1095-1106) after the admission (`admit_cold_build`,
   seed.ts:781-811), which refuses with nothing queued; a failed build answers `none` and is not tried again until the builder restarts.
   A worktree's own abandoned index (`is_abandoned_index`, seed.ts:280-303) is discarded right before its seed or cold
   build is queued. Whether the root has a `.git` entry is asked through ccvcslib's `own_repository`; it differs from
   the fork's `existsSync` only for a `.git` that is a device, FIFO or socket, which ccvcslib answers as no repository
   (its test `symlink_to_neither_file_nor_folder_is_none`), so such a root's index is never judged abandoned. With `CCTING_NO_AUTO_SEED=1` (read per call from the service's `env`, `seedingDisabled`,
   seed.ts:150-153) nothing is seeded, cold-built or discarded: a root whose index is not abandoned is held as usual,
   any other answers `none`. An explicit `seedWorktree` that seeds ok also holds its root
   (`builder/seed_worktree.rs` `seed_from`, `hold_root`), so its catch-up follows as after an `ensure`'s seed (spec
   rule 9); the answer stays `seeded` whatever the hold makes of it. `HousekeepingHook`
   (`crates/builder/src/builder/housekeeping_hook.rs:1-8`) is kept by the service but not called; the pass runs as the remove-gone step.
6. **The S-20 sweep.** The fork's orphan sweep (`src/index.ts:1733-1777` at 4fdda779, #1187) is ported as `sweep_step`
   (`crates/index/src/engine/sweep_step.rs`), but runs only after a first pass that ran: pending-only recovery on an
   unchanged tree is not implemented, and the `pending_refs_*` fields are absent. Parked as group 3.
7. **Engine pieces not ported yet** (`reports/sync-engine-notes.md`, "Not ported", 2026-10-31; checked with `rg` over
   `crates/{builder,builder-process,index,repo-state,search,watch-sync,watcher}/src` on 2026-11-03): Python resurrection and
   `reopenReferencesThroughRemovedFiles`. Ported: the definition delta, `resurrectStaleResolutionEdges` and the
   parked-reference reopen by changed definition name (`engine/rebind_step.rs`, `definition_delta.rs`,
   `resurrect_stale_resolution_edges.rs`; sync-rebind-reopen, f73a5648; fork `src/index.ts`:1634-1656); `healZeroNodeRows` (`sync_repo` heals error-free zero-node rows
   before the full reconcile) and the size and nonzero-mtime pre-filter, with the same-bytes stat refresh in one
   `write_batch` (sync-resurrect-heal, ef132124); edges moved onto a replaced file's new nodes, or turned back into
   pending references when their target goes
   (`engine/reattach_edges.rs`, `engine/remove_files.rs`).
8. **Resolution runs in production.** A sync first compares the stored module-config snapshot with the
   project's (`module_config_step`, fork `src/index.ts`:1324-1345): when a config moved it marks synthesis pending,
   turns every resolution edge from the languages that config governs back into its pending reference, requeues
   their parked references and leaves the snapshot alone (a successful sync stamps it in its finish, after the sweep, with the
   configs resolution read, nested ones included: `module_config_stamp_step`, fork :1027-1033, :1875), so a sync
   whose only change is a `tsconfig.json` still resolves and does not return `NotRun` "nothing changed". With
   resolution off it does nothing (a Ting choice: the next resolving sync still sees the move). It then resolves
   in three steps, `resolve_scoped_step` over
   the changed files, `rebind_step` and `sweep_step` (`crates/index/src/engine/run_sync.rs`); it marks synthesis
   pending (`check_synthesis`) and, after extraction, when a definition a changed file now holds under a name in
   `definition_delta` is a JSX child candidate or a name a const alias may name (`delta_opens_synthesis`, fork
   `src/index.ts`:1259-1266), checked on a cancelled sync too; it marks synthesis pending in every case, and the rerun
   after the sweep (`refresh_step`) happens only when the sync was not cancelled and resolution ran (the fork gates on
   the flag alone, `src/index.ts:1825`); and a
   cold build, run inside the store's cold-build bracket (`Store::with_cold_build`, `build_project_index.rs:69-70`),
   with `resolve_step` then `synthesis_step` (callback synthesis; an error is a warning and never fails the
   build, S-65, S-93), the store resolver over a `StoreContext`; `IndexOptions.resolve` defaults to `true` (`index_options.rs:77`).
   `resolve_step`, in a cold build and in the sweep, runs resolve's parallel driver when `parallel_resolve_for` gives
   a pool size (`effective_resolve_workers`, `crates/index/src/resolve_pool/`), and the sequential one otherwise. By
   default there is none when `CCTING_NO_PARALLEL_RESOLVE` is `"1"`, when `CCTING_RESOLVE_WORKERS` is 0 or
   negative, or when, with no count given, the automatic size is below 2.
   After it, a cold build that succeeded with at least one file indexed writes `indexed_with_version` and
   `indexed_with_extraction_version` (`stamp_index_build`, collected by `finish_index_build`, called from `index_repo`; fork `src/index.ts`:903-907); a
   write error is the finish's, returned, and a sync never stamps them. The same build sets `index_state` to "indexing" before it
   extracts and to how it ended after (`stamp_index_state`; a build that returns an error first leaves "indexing"),
   and a successful one stamps the module-config snapshot of the configs resolution read, nested ones included
   (`stamp_module_config_snapshot` over resolve-base's `resolved_module_config_snapshot`, fork
   `src/index.ts`:1020-1025; advisory: a failed read of the stored snapshot counts as none; a write error is the finish's, returned) and the three framework keys
   (`stamp_indexed_frameworks`). `finish_index_build` writes the build stamps, the snapshot, the frameworks, the git
   state and the state in one `Store::finish_index_job`; a failed finish fails the build. A sync follows the frameworks
   (`follow_sync_frameworks`), and a successful owned whole-tree sync that finds the stored state still "indexing", the
   marker a killed full index leaves, sets it to "complete" (`close_index_state`, called through `owned_index_state`
   from `engine/finish_sync.rs`; the fork closes it after any full reconcile, `src/index.ts`:1863-1868). A sync that
   owns its job finishes it (`JobMark`, `finish_sync`) in one `Store::finish_index_job` only when it set its mark; an
   owned sync that set none writes only the pairs whose stored value differs (`Store::record_caught_up`), and a job
   step writes its closing metadata advisory (`Store::set_metadata`). A named sync on an index that is not Complete
   runs whole-tree (`sync_paths_counted`).
   A job finishes only after its search index holds its rows: a cold build rebuilds and stamps the sidecar, then finishes; a sync sends its search batch, then finishes. The stamp is `Store::content_revision`. A search index that fails to update does not hold the finish back, and is rebuilt at the next open. The
   engine note of 2026-10-31 that says `NotRun` predates it.
9. **Hook marker text.** The block markers are Ting's own, `# >>> ccting sync hook >>>` and
   `# <<< ccting sync hook <<<` (`hooks/hook_markers.rs:4-6`); a block CodeGraph installed is never matched,
   replaced or removed; the commands inside use `PROGRAM_NAME` (MISSION, "Names").
10. **Heal comment.** Done with the heal (ef132124): `builder_timings.rs` says the hold writer's busy timeout covers
    holds and their sync batches, and cold builds open with their own 30 s (`run_cold_build.rs`).
11. **Resolution batch of 5,000 (S-182; K-28, K-31).** `DEFAULT_RESOLVE_BATCH` is 5,000
    (`crates/index/src/index/resolve_step.rs:20`), the fork's default (`resolveAndPersistBatched`'s `batchSize`,
    `src/resolution/index.ts:2718`). The CLI watchdog (60 s with no progress and no database or WAL change) sees
    progress through the resolve drivers' reports inside a batch, at least every 100 references
    (`resolve::store_driver::resolve_store_references_with_progress` and
    `resolve_store_references_in_files_with_progress`, as the fork's `maybeYield`, `index.ts:2561-2564`), not
    through batch size; a 5,000-reference batch with only per-batch reports is what killed init in K-28. The graph
    is the same whatever the batch size (`rit_a_cold_build_of_swift_in_batches_of_100_resolves_the_same_graph_as_one_batch`
    in `crates/tessera/tests/sync/index_resolution.rs`).
    Cold-build extraction runs on `run_watched_pool` (`crates/index/src/index/watched/`, crate-internal). It reports
    progress for each file that finishes out of order and once when the file it waits on passes the fork's parse budget
    (10 s + 10 s per 100 KB, cap 20 s; fork parse-pool.ts:73-75, 140-143). It drops that file at 3x the budget and
    records it as `parse_error` 'Parse timed out after Nms', errored (fork index.ts:2725-2738); the dropped parse's thread
    runs on until it finishes. Sync re-extraction still uses `run_extraction_pool`, with no budget. Not ported yet: the
    fork's retry pass for timed-out files (index.ts:2970-3040).
12. **Cold-build delay (test knob).** `CCTING_BUILDER_COLD_BUILD_DELAY_MS`, read by name only by `cold_build_knob_delay`
    (`cold_build_knob_delay.rs:14`; `cold_build_job` passes the service's `env` lookup to `job`, which reads the knob through `cold_build_knob_wait`; parsed by `cold_build_delay.rs`): a cold build waits that many ms after taking
    `rebuild.pid` and before creating the database, read as the fork's `Number()` and `setTimeout` read it (blank, not a number or <= 0: no wait; below
    1 ms or above 2147483647: 1 ms; otherwise truncated to whole ms). An untaken `rebuild.pid` never waits. A builder stop ends the wait; the build then gets the stop's grace to end, and its root is left held if it has not ended by then.
13. **Linking progress and its denominator (S-137).** A cold build reports `IndexPhase::Linking` from `synthesis_step`
    (`crates/index/src/index/synthesis_step.rs`): `{Linking, 0, N}` before callback synthesis, and `{Linking, N, N}`
    after it succeeds; a failed synthesis sends no second report. N is `synth_passes().len()`, the ported registry rows
    (`crates/resolve/src/synthesis/synth_passes.rs`). The fork's total is `SYNTH_PASSES.length + FIXED_SYNTH_STEPS` (4 fixed
    steps: goMethodContains, goImplements, dedupe-merge, insertMergedEdges; 4fdda779
    `src/resolution/callback-synthesizer.ts:5458-5460`). It also reports each pass, and fractions within a pass, in
    between (`:5503-5518`, last step `:5718`). Ting counts none of the fixed steps: it has no Go pre-passes, and its
    dedupe and insert happen inside `synthesize` with no report of their own. With no per-pass hook from resolve, it
    sends only the two reports. A sync reports no Linking; the fork's does (`src/index.ts:1831`).

## Validation commands

Run through make from the lane's worktree (the team's `rules/product.md`, not in this repo; `.claude/skills/zone-tests`).

```sh
make zone-test-one DIR=crates/<crate>        # each of the six crates: lib and integration tests
make zone-test-one DIR=crates/tessera/tests/sync            # not the measurements nor the p3 progress test (crates/tessera/tests/validation/sync)
make zone-test-one DIR=crates/watcher GROUP=validation      # live file-event tests (tests/validation)
make zone-test-one DIR=crates/watch-sync GROUP=validation   # live watcher-to-store tests (tests/validation)
make zone-test-one DIR=crates/builder GROUP=validation      # builder service tests on real file events (tests/validation)
make check
make lines DIR=crates/<crate>
make fmt-one DIR=crates/<crate>/src/<folder>
make zone-test-status
```

- Sync's tests set and assert only Ting's names (spec rule 0): `ccting.json`, `CCTING_*`, `.ccting`, and the `*-alone` ignore file pinned byte for byte. The `.codegraph` rows remain only to prove Ting skips CodeGraph's folder. Test markers use the `CCTING_` prefix (`CCTING_*_TEST_*`, `CCTING_KILLED_JOB_*`, `CCTING_TEST_ROOT`, `CCTING_VCS_RULE_FILES_CHILD_DIR`). The store constant they import is `DEFAULT_INDEX_DIR` (value `.ccting`).
- A filter is `CARGO_TEST_ARGS=<name>`. `make lines` lists files over roughly 150 lines of code, counted as R-10
  counts them (item 2 covers the test-support file).
- `make fmt-one DIR=crates/<crate>/src/<folder>` formats one folder. Never `make fmt`: it formats the whole workspace
  (`docs/lanes/tools.md`, "Validation commands").
- The ignored measurement in `crates/tessera/tests/validation/sync/sync_measurement.rs` runs only when briefed, with `--release`. The heal brief
  names the exact command (`handoff.md`).

## Queue as of 2026-11-03

From `workcrews/sync/ledger/status.md` and `reports/handoff.md`, in build order.

1. **sync-resurrect-heal**: landed 2026-11-08 (ef132124). The zero-node heal, the size and whole-millisecond mtime
   pre-filter, the same-bytes stat refresh, the 30 s cold-build busy timeout, and the K-48 `parser_error` retry. The
   short sync timeout is unchanged. The before-and-after measurement is still missing. Follow-up queued in the lane:
   grammar-unavailable (the fork stores no row, index.ts:2671).
2. **Parked group 3** (`sync-resurrect-parked`): the by-name requeue is done in `rebind_step` (f73a5648), with the
   fork's per-name and per-module ceilings. Still open: the bounded parked-reference retry through store's
   `requeue_retryable_parked_references` and `reference_tail::module_reference_keys` (store's read "S7" in
   `reports/sync-resurrect-design.md`, not settled S-7; on main), and the S-20 sweep's pending-only case (the sweep
   itself is `sweep_step`, promoted 2339dc2e), with resolving
   progress and `SyncResult.pending_refs_processed`, `_resolved` and `_unresolved`. A sync reports no Linking: that
   needs a progress hook in resolve's `refresh_synthesis`. Design:
   `reports/sync-resurrect-design.md`, `reports/sync-resurrect-parked-S20.md`.
3. **Rebind and reopen: done** (sync-rebind-reopen, f73a5648; it did not wait on group 3). The S-91 parity items:
   the first resolution pass limited to the changed files is done (promoted 2339dc2e), as is cold-build synthesis
   (`synthesis_step`) and sync-time synthesis (`sync-refresh-synthesis`, `refresh_step`); next are importers and
   workspace. Of the named backlog, the registry, seed and
   cold build are ported, fresh is tools' and the lifecycle CLI is the server lane's; teardown and the builder's
   housekeeping pass run as the remove-gone step (item 5 of "Known differences and open points").
