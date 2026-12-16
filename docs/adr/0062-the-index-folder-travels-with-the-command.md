# 0062. The index folder a command names travels with it to the server

- Date of the decision: 2026-12-07
- Decided by: the designer, from server spec rule 39 and MISSION (the fork's code decides behaviour), while Bob was
  away. Asked by Orc-Tessera (#20649, from server's preflight #20648 and Kong's finding on status-via-server) and by
  extract (#20657).

## What changed in the spec

- `SPEC-ting-server.md`, rule 39, fourth bullet, three sub-bullets:
  - the index choice a command carries includes the folder name `CODEGRAPH_DIR` sets in its own shell, sent as a
    request field;
  - the server and the builder keep open indexes and holds per root and folder;
  - the walk and the watcher for that index skip that folder; `.codegraph` and `.codegraph-*` are always skipped.

## Why

- Rule 39 already said each command answers from the index it picks today and carries that choice to the server.
  The fork's CLI opens the folder its own shell's `CODEGRAPH_DIR` names (4fdda779 `src/directory.ts:28-78`), so a
  shell whose value differs from the server's must still get its own folder's index.
- Keying open indexes and builder holds by root alone would hand one folder's request the other folder's handle, and
  the builder could write one folder's sync into the other's index. A refusal would avoid that but would change what
  rule 39 promises.
- The fork's walk and watcher never read their own index folder (`isCodeGraphDataDir`, which Tessera ports in
  `crates/source-files/src/discover/walk/is_codegraph_data_dir.rs`, now `is_index_folder.rs`). Under the one server the walk runs in the builder, whose
  environment is not the command's, so the folder name has to come with the request.

## Consequences

- Store, tool-support, builder, builder-process, source-files and server-core carry the folder name with the root.
  Orc-Tessera orders the work; it reaches only a user whose shell's `CODEGRAPH_DIR` differs from the server's.
- MCP sessions keep the server's own choice (rule 39); only the CLI's requests carry a folder.
