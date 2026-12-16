# Lane guide: extract

Owner: the `extract` lane (`Coord-extract`). Walls: the crates `source-files`, `extract-base`, `extract-preparse`, `extract-erlang`, `extract-nix`, `extract-pascal`, `extract-solidity`, `extract-terraform`, `extract-objc`, `extract-arkts`, `extract-cfml` and `extract` (the team's `rules/product.md`, not in this repo, R-22). Ports the extraction half of
CodeGraph's `src/extraction` (the fork at commit `4fdda779`, codegraph-hub 1.6.2-sm.12, R-18; citations naming `f2b04c92`
lines stay true for that commit) to Rust, around the parsing kernel mounted from `kernel/`.

## Purpose

Turn a repo into what the index stores, one file at a time:

1. find the files to index (`scan_directory`) and the language of each (`detect_language`);
2. read each within the size limit, decide the text indexed and its hash (`read_bounded_source`, `indexed_text`,
   `hash_content`);
3. extract nodes, edges and unresolved references: `extract_language_source` routes kernel languages through
   `extract_file`, with a walker fallback for supported deferrals, and other languages through `extract_markup_file`;
   for Rust it then appends the calls written in macro bodies (`rust_macro_calls/`).
   Sync's index calls `extract_from_source` (`index`), which runs `extract_language_source_with` (the same route, with its
   cancel; macro calls included) and then `append_frameworks`;
4. describe the file (`build_file_record`, with the `generated` flag).

Built so far (one request each): `kernel-entry` (the kernel entry, the table decoder, the cfnptr sweep, the two
language lists), `file-scan` (discovery, language detection, hashing, limits, generated detection, the file record),
`preparse` (C, C++ and C# blanking, Kotlin's rewrite, CommonJS `require`, C++ macro methods), `markup-file-level` (MyBatis XML and the
file-level languages), `markup-sfc` (Svelte, Vue, Astro, Razor), `markup-liquid` (Liquid and Shopify JSON),
`stat-of-public` and `generated-shared` (`is_generated_file` moved to `crate::shared`), `extract-project-config`
(the fork's `codegraph.json` loader and its include-ignored writer, on `crate::shared::GitignoreRules`, S-10),
`extract-scan-stats` (scan progress and unsupported-extension counts for the CLI's index summary, S-18),
`extract-test-cleanup` (discovery test fixtures own their temporary files; the `is_generated_file` re-export removed).

## Boundary

- **Owns:** `crates/{extract,extract-arkts,extract-base,extract-cfml,extract-erlang,extract-nix,extract-objc,extract-pascal,extract-preparse,extract-solidity,extract-terraform,source-files}/src/`, `crates/extract/tests/extract/` (fixtures under `crates/extract/tests/extract/fixtures`, goldens under
  `crates/extract/tests/extract/golden`).
- **`kernel/` (the orchestrator's; the zone guard routes edits in it to extract):** upstream's walkers, used
  unchanged at the pin `docs/KERNEL.md` records, reached as `crate::<module>` (the crate root mounts them).
  Extract replaces only upstream's Node layer (`kernel/src/lib.rs`, not compiled): its `extract_file` dispatch and its
  `cfnptr_scan_files`. A parser fix goes to team-codegraph, and Ting moves its pin
  (`docs/KERNEL.md`).
- **`crates/shared/src` (the orchestrator's):** the data model extract fills (`Node`, `Edge`, `UnresolvedReference`,
  `ExtractionResult`, `ExtractionError`, `FileRecord`, `Language`).
- **Store:** extract writes nothing to the database and opens no store.
- **`ccting.json`:** extract reads the project's config file (`load_*`, mtime-cached per root) and writes it in one
  place only, `add_include_ignored_patterns`, which a caller runs when the user accepts the fork's ignored-repository
  offer (server's CLI); nothing in extract writes it unasked. Wiring the loaded config into builds, syncs and the
  watcher is sync's (S-23, sync-scan-config); `deprioritize` in ranking is tools' (tools-deprioritize).
- **Sync:** calls extract per file through `extract_language_source_with` (`crates/index/src/index/extract_one_with.rs` ->
  `extract_from_source.rs`: the kernel or markup route with the Swift, Rust, C, C++, C#, TypeScript, TSX, JavaScript, JSX, Kotlin, Dart, Lua, Luau and Python walker fallback (`walker_fallback`), stopped by the
  run's `ExtractCancel`, which sync sets from the run's stop flag (`with_cancel_mirror`), then the detected
  frameworks appended by sync's `append_frameworks`, fork `tree-sitter.ts:10238-10284`) and maps a `KernelError` to
  the file's error entry (`crates/index/src/index/kernel_error_entry.rs`). Discovery's `ScanConfig`, `ScopeIgnore`, `build_scope_ignore`,
  `scan_directory`, `is_source_file` and `is_index_folder` serve its build and watcher. The
  per-file outcome, batching and writing are sync's.
- **Resolve:** links the references extract leaves. The fork's framework extractors (Spring, Drupal, Play, under its
  `src/resolution/frameworks/`) are resolve's; no extract entry runs them (sync appends their output after
  `extract_language_source`). `cfnptr_scan_files` is for resolve's
  fn-pointer synthesizer (no caller yet). Resolve's test support calls `extract_file` and `detect_language`.
- **Tools:** reads `is_generated_file` for search ranking from `crate::shared` directly
  (`crates/graph/src/graph/store_reader/store_graph_generated_file_predicate.rs:5`).
- **`is_generated_file` and `is_minified_content` live in `crate::shared`** (`crates/shared/src/is_generated_file.rs`,
  `crates/shared/src/is_minified_content.rs`); extract's `detect_generated_file` calls both there, and tools and resolve
  import them from `crate::shared`. extract-test-cleanup removed the `is_generated_file` re-export, and grammar-walker
  removed the `is_minified_content` one (K-9); `generated/` re-exports neither.

## Public surface (`tessera::extract`)

From `crates/extract-base/src/lib.rs` and the submodule `mod.rs` files it `pub use *`s:

| Module | What it exports |
|---|---|
| `extract_language_source` | `extract_language_source(file_path: &str, content: &str, language: Language) -> Result<ExtractionResult, KernelError>` (kernel and markup routing, supported walker fallback, Rust macro-body calls; no frameworks) |
| `extract_file` | `extract_file(file_path, content, language) -> Result<ExtractionResult, KernelError>` (kernel languages; `extract_file_within` with the base parse timeout `parse_timeout_ms()`) |
| `extract_file_within` | `extract_file_within(file_path, content, language, parse_timeout_ms: u32) -> Result<ExtractionResult, KernelError>` (the kernel walk under the file's parse budget, `resolve_parse_budget_ms(parse_timeout_ms, utf16_len)` of the pre-parsed text; a parse past it is `Ok`: no symbols, one `parse_error` from `parse_timeout_result`; no walker runs after it) |
| `parse_check` | `parse_check(path, content, overrides: Option<&HashMap<String, Language>>, root_dir: Option<&Path>) -> ParseCheckAnswer`: whether the text parses with the grammar, pre-parse pass and encoding the indexer uses; it writes nothing. `ParseCheckAnswer` (`Parses`, `Errors(Vec<ParseError>)`, `NoTree`, `Unsupported(UnsupportedReason)`), `ParseError` (`line`, 1-based; `col`, 0-based UTF-16 units; `message`), `UnsupportedReason` (`SeveralTrees`, `NotParsed`) (`crates/extract/src/parse_check/`) |
| `xiu_reads` | Xiu's parse-tree reads over a file's content, Rust and Python only; they write nothing and read no index (`crates/extract/src/xiu_reads/`). `imports(content, language) -> ImportsAnswer`: every Rust `use` / `extern crate` and Python import statement at any depth, as `{line, text, names, from}` (SPEC rule 63); other languages answer `Unsupported`. `ImportsAnswer` (`Imports(Vec<ImportStatement>)`, `Unsupported`), `ImportStatement` (`line`, `text`, `names`, `from: Option<String>`). `inline_facts(content, language, FunctionPosition) -> InlineFactsAnswer`: every reason of rule 64 1-4 and 6 that applies, in contract order, and the body and params when 6 does not apply; reason 6 (`NotSingleStatement`) applies unless the body is exactly one statement and that statement is an expression; the position is a node row's `start_line`/`start_column` (UTF-16); an empty list is not inlinable on its own, tools adds reason 5. `inline_facts` answers a Rust function with no body (a trait method declaration) with its reasons and no body: [Defer, NotSingleStatement] when it is async, [NotSingleStatement] otherwise. NoFunction means no function starts at the position. `InlineFactsAnswer` (`Facts { reasons: Vec<InlineReason>, body: Option<InlineBody> }`, `NoFunction`, `Unsupported`), `InlineReason` (`Defer`, `Spawn`, `Captures`, `MultiReturn`, `NotSingleStatement`), `InlineBody` (`body`, `params: Vec<InlineParam>`), `InlineParam` (`name: Option<String>`, `text`), `FunctionPosition` (`start_line`, `start_column`). `arg_side_effects(content, language, CallPosition) -> ArgSideEffectsAnswer`: one bool per argument of the call by rule 64(5); a call whose arguments cannot be read (no argument list, or a parse error after the name) answers one `true` flag; the position is B1's `line`/`col`/`end_col`; `NoCall` when no call is named there. `ArgSideEffectsAnswer` (`Args(Vec<bool>)`, `NoCall`, `Unsupported`), `CallPosition` (`line`, `col`, `end_col`) |
| `extract_markup_file` | `extract_markup_file(file_path, content, language) -> Result<ExtractionResult, KernelError>` (hand-written extractors, file-level languages) |
| `kernel_error` | `KernelError` (`Defer`, `Unsupported`, `NotMarkup`, `Failed`, `Decode`, `Cancelled`; `Display`, `Error`). `Cancelled`: the caller's `ExtractCancel` was set, or a kernel message started `cancel:`; sync records the file as Failed (S-123) |
| `extract_cancel` | `ExtractCancel` (`new`, `set`, `is_set`): the token `extract_language_source_with` (crate `extract`) checks before the kernel, after it (so no walker fallback runs after a cancel), and inside the grammar walker (after pre-parse, in tree-sitter's progress callback, at each `visit_node`, before each reference flush). `extract_language_source`, `extract_markup_file` and `extract_tree_sitter` are the never-cancelled wrappers |
| `kernel_languages`, `ts_side_languages`, `file_level_languages` | `KERNEL_LANGUAGES` (20), `TS_SIDE_LANGUAGES` (21), `FILE_LEVEL_LANGUAGES` (3) |
| `yields_symbols` | `yields_symbols(language: Language) -> bool` (the fork's `yieldsSymbols`: not file-level, not xml, not unknown) |
| `parsed_by_language` | `parsed_by_language(counts: Vec<(Language, usize, usize)>) -> Vec<(String, usize)>` (the store's `(language, files, parsed)` counts as `(language name, parsed)` for the languages `yields_symbols` accepts, in input order; tool-status's status reads call it) |
| `extraction_version` | `EXTRACTION_VERSION` (28, the fork's) |
| `build_file_record` | `build_file_record(file_path, content, language, &SourceStat, &ExtractionResult, indexed_at) -> FileRecord` |
| `cfnptr_sweep` | `cfnptr_scan_files`, `CfnptrFileIn`, `CfnptrStructIn`, `CfnptrFacts`, `CfnptrField`, `CfnptrStructOut` |
| `content` | `hash_content`, `indexed_text`, `is_valid_utf8` |
| `discover` | `scan_directory`, `scan_directory_with_options(root, &ScanConfig, Option<&mut dyn FnMut(usize, &str)>, Option<&mut ScanSkipStats>) -> Vec<String>` (the same discovery, with per-file progress as the fork's scan loop reports it and caller-owned counts), `ScanSkipStats` (`unsupported_by_extension`: visible files `is_source_file` rejects, keyed by lowercase `path.extname`; `ignored_paths`: the paths a scan leaves out because something ignores or excludes them (`.gitignore`, built-in defaults, git's exclude files, the project's exclude), a folder matched whole counting once and nothing below it; `.git`, index folders, broken symlinks and `include`/`include_ignored` re-admissions never count; caller-owned, added to, never reset; `passed_over_code` / `passed_over_data`: the files `unsupported_by_extension` counts, split by `is_code_file`, their sum the map's total; `ignored_data`: every path counted in `ignored_paths`, file or folder, whoever ignored it (built-in defaults, `.gitignore`, git's exclude files, the project's `exclude`), because spec rule 46 counts every ignored path as data; each scan adds the same amount to `ignored_data` and `ignored_paths`; on a git root, each embedded repo's and submodule's ignored listing is counted too. Inside an embedded repo or submodule the walk and git split, as the fork does: the walk applies the root's `.gitignore`, `info/exclude` and `core.excludesFile` there, plus the `.gitignore` files in the repo's folders like any folder's, and never reads the repo's own `info/exclude` (fork index.ts:2005-2135); git applies that repo's own `.gitignore`, `info/exclude` and the `core.excludesFile` it resolves there, and not the root's `.gitignore` or `info/exclude` (fork :682-686, :1155-1158). `core.excludesFile` is usually one global file, read on both sides), `ScanConfig` (`include`, `exclude`, `include_ignored`, `overrides`, `index_folder`: the index folder the walk and the git listing skip beside `.ccting`, `.ccting-*`, `.codegraph` and `.codegraph-*`; its default is the plain name `CCTING_DIR` sets, else `.ccting`), `build_default_ignore`, `build_scope_ignore`, `DefaultIgnore`, `ScopeIgnore`, `discover_embedded_repo_roots`, `find_unindexed_ignored_repos`, `include_ignored_pattern_for`, `is_index_folder(name, folder)`, `would_index(root, path, &ScanConfig) -> IndexAnswer` and `would_index_all<P: AsRef<Path>>(root, &[P], &ScanConfig) -> Vec<IndexAnswer>` (whether `scan_directory_with_options` would list the path, or the same file under another case's spelling, and for a no, why; one scan of the root, run unless every path is outside the root; `would_index_all` answers many paths with that one scan), `IndexAnswer` (`Indexed`, `OutsideRoot`, `Missing`, `NotAFile`, `Excluded`, `Ignored`, `NotSource`; its `Display` words are "indexed", "outside the project root", "no file at this path", "not a file", "excluded by the project's exclude patterns", "ignored by discovery (...)" and "not a language Ting parses") |
| `generated` | `detect_generated_file`, `has_generated_header`; see Boundary |
| `language` | `detect_language`, `is_source_file`, `is_code_file(path) -> bool` (spec rule 46's source-file test: true when Ting parses the path, or when the file name's extension, from its last dot and not a leading one, is one GitHub Linguist (v9.8.2) lists under a `programming` language, with `.md` left out as prose; a name with no extension, or only a leading dot, that Ting does not parse is false), `EXTENSION_MAP`, `has_flow_pragma`, `has_mpeg_ts_extension`, `is_mpeg_transport_stream`, `MPEG_TS_SNIFF_BYTES`, `is_erlang_app_file`, `is_play_routes_file`, `is_shopify_liquid_json`, `shopify_theme_root` |
| `project_config` | the project config loader (the fork's `project-config.ts`, S-10): `load_scan_config(root) -> ScanConfig` (the four discovery settings from one validated, mtime-cached snapshot, and `index_folder` from this process's `CCTING_DIR`; missing, unreadable or malformed config is `ScanConfig::default()`), `load_include_patterns`, `load_exclude_patterns`, `load_include_ignored_patterns`, `load_deprioritize_patterns` (each `(root) -> Vec<String>`), `load_extension_overrides(root) -> HashMap<String, Language>`, `add_include_ignored_patterns(root, &[String]) -> io::Result<usize>` (the config writer behind the fork's ignored-repository offer), `clear_project_config_cache()`, `PROJECT_CONFIG_FILENAME` (`ccting.json`) |
| `limits` | `read_bounded_source`, `stat_of` (a `SourceStat` from `fs::Metadata` and a size, for sync's size/mtime pre-filter), `BoundedSource`, `SourceStat`, `MAX_SOURCE_FILE_SIZE_BYTES` (1 MB), `oversize_stamp`, `size_exceeded_error`, `indexed_hash_input`, `parse_within_budget`, `REQUEST_PARSE_BUDGET_MS` (3 s), and the index parse budget: `parse_timeout_ms()` (the base timeout from `CCTING_PARSE_TIMEOUT_MS`, 10 s when unset or not a positive number; the one place extract reads the variable), `resolve_parse_timeout_ms(Option<&str>) -> u32` (the same rule on a given value), `resolve_parse_budget_ms(base_ms, content_length) -> u32` (the base plus 10 s for each whole 100,000 units, capped at 20 s or the base if larger), `parse_timeout_result(file_path, budget_ms) -> ExtractionResult` (no symbols, one `parse_error`, `duration_ms` the budget) and `parse_timeout_message(budget_ms)` ("Parse timed out after {budget_ms}ms") |
| `tree_sitter` | the generic walker: `extract_tree_sitter`, `LanguageExtractor`, `LanguageHooks`, `MetadataHooks`, `NodeExtra`, `WalkerOptions`, `ExtractorContext` (a hook that walks a child calls `ExtractorContext::visit_from_hook`, the fork's `ctx.visitNode`), `ImportInfo`, `ImportHookOutcome`, `C_CLASS_LIKE_SPECIFIERS`; the helpers the grammar crates call: `filtered_docstring(anchor, &WalkSource, &WalkerOptions) -> Option<String>` (the preceding-comment docstring, comment positions read through the layer; extract-erlang calls it), `named_children(node) -> Vec<Node>` and `strip_quotes(&str) -> &str` (extract-cfml calls both); `read_a_tree(&ExtractionResult) -> bool`: true when a walk's result holds the file node, which the walk pushes only once it has a parsed tree (extract's `walker_fallback` sets `fallback_only` from it); `is_word_name(&str) -> bool` (one ASCII word name, the pinned port's `/^[A-Za-z_]\w*$/`) and `RUST_RECEIVER_CHAIN_MAX_LINKS` (16, the longest Rust receiver chain the kernel keeps), which extract's macro-body reader (`rust_macro_calls/extend_receiver.rs`) shares with the walker's Rust receiver chains; and the extract-base walk entries and VB.NET helper: `strip_vb_type_args(&str) -> String` (its VB.NET code), `extract_tree_sitter_with` (the cancellable walk; it reads no environment: the caller passes `updated_at`, the `value_refs` switch and `parse_timeout_ms: Option<u32>`; given a base timeout the parse is held to `resolve_parse_budget_ms(base, utf16_len)` and a parse past it returns `parse_timeout_result` with `duration_ms` 0, with `None` it reads no clock; `duration_ms` is 0) and `extract_tree_sitter_timed` (the same walk stamped with `now_ms` and timed, passing `Some(parse_timeout_ms())`, and the one place extract-base reads `CCTING_VALUE_REFS`; what `extract_tree_sitter`, the walker fallback and the markup dispatch call); and the position layer: `parse_source(parser, source, ParseEncoding) -> Option<(Tree, PositionLayer)>`, `PositionLayer`, `WalkSource` (the walk's source text with its layer; hook traits take `&WalkSource`), `OffsetMap`, `ParseEncoding` |

Source-files also exports `pascal::is_pascal_system_name(lowered: &str) -> bool` (the names Delphi's compiler and System
unit define; extract-base's Pascal call reader, `tree_sitter/pascal/extract_pascal_call.rs`, skips a call to one inside
a `with` block).

Everything else (`decode`, `preparse`, `commonjs`, `cppmacro`, `js`, `markup`, `mybatis`, `sfc`, `liquid`) is
`pub(crate)` or private: reached through the extraction entries.

Grammar crates: `crates/extract-erlang` (`erlang::ErlangExtractor`), `crates/extract-nix` (`nix::NixExtractor`),
`crates/extract-pascal` (`pascal::{PascalExtractor, pascal_grammar}`, `preparse::pre_parse_pascal`,
`dfm::{extract_dfm, is_form_path}`),
`crates/extract-solidity` (`solidity::SolidityExtractor`), `crates/extract-terraform` (`terraform::TerraformExtractor`),
`crates/extract-objc` (`objc::ObjcExtractor`), `crates/extract-arkts` (`arkts::ArktsExtractor`) and `crates/extract-cfml` (`cfml::{extract_cfml, is_bare_script_cfml}`,
`cfscript::CfscriptExtractor`, `cfquery::CfqueryExtractor`). A
grammar crate `crates/extract-<lang>` holds `<Lang>Extractor` (impl `LanguageExtractor` + `LanguageHooks`), dispatched
by one arm in `extract_markup_file_with` (CFML and CFScript instead go through the function `extract_cfml`); its language stays on `TS_SIDE_LANGUAGES` ("not the kernel's"). `TerraformExtractor` has empty type lists and its
`visit_node` hook drives everything, as the fork's `terraform.ts` does; its `:`-scoped module references wait on
resolve's Terraform framework resolver. A grammar crate's goldens come from running the fork's own source (4fdda779),
and its parse comparison from the fork's wasm grammar (`.sexp`). Pascal: `PascalExtractor` (the fork's pascal.ts) runs on
the generic walker with the offset-keeping `pre_parse_pascal`; the walker's Pascal-only paths (tree-sitter.ts:8949-10230)
live in extract-base's `tree_sitter/pascal/`, reached by the guard in `dispatch_node` and flushed by
`flush_pascal_reads`; a `.dfm`/`.fmx` path goes to `extract_dfm`. COBOL and VB.NET are not crates:
`crates/extract/src/cobol/` (`CobolExtractor`) and `crates/extract/src/vbnet/` (`VbnetExtractor`), grammars from
`kernel-grammars` (`tree_sitter_cobol`, `tree_sitter_vbnet`), dispatched by an arm each in `extract_markup_file_with`.
The walker's VB.NET-only paths (array creation as instantiation, whole-declaration property bodies, Inherits/Implements
statements) sit in extract-base `tree_sitter/`, gated on `Language::Vbnet`; calls and member reads are `VbnetExtractor`
hooks. extract-base's `tree_sitter::strip_vb_type_args` serves the walker's Inherits links and the extractor's return type.

### How a caller runs it (the shape of `crates/index/src/index/extract_one_with.rs`, simplified)

```rust
let source = read_bounded_source(&root.join(path))?;          // bytes: None when over the limit
let Some(text) = indexed_text(path, &source) else { return };  // None: a `.ts` that is an MPEG transport stream
let language = detect_language(path, Some(&text), Some(&overrides), Some(root));
let extraction = if source.bytes.is_none() {
    // oversize: never extracted; an empty result carrying `size_exceeded_error(path, source.stat.size)`
    ExtractionResult { errors: vec![size_exceeded_error(path, source.stat.size)], ..Default::default() }
} else {
    // sync's extract_from_source: the language step (kernel or markup route, walker fallback), then frameworks
    let mut entry = extract_language_source_with(path, &text, language, &cancel); // the run's token (`extract_one` passes one never set)
    if let Ok(result) = &mut entry {
        append_frameworks(result, path, &text, language, &frameworks); // sync's; failures become warnings (S-62)
    }
    entry.unwrap_or_else(|err| { /* sync: an empty result carrying `kernel_error_entry(path, &err)` */ })
};
let record = build_file_record(path, &text, language, &source.stat, &extraction, indexed_at);
```

## Module map

Top-level files:

- `extract_file.rs` the kernel entry: `extract_file_within` with the base parse timeout `parse_timeout_ms()`.
- `extract_file_within.rs` the kernel walk: `pre_parse`, the walk under `kernel::stack::run_guarded` with upstream's
  per-language dispatch and under upstream's deadline (`kernel::parse_budget::with_budget`), a timeout answered by
  `parse_timeout_result`, then `decode_tables`, CommonJS `require` references, and for C++ the macro methods.
- `parse_check/` the parse check: `parse_check`, `ParseCheckAnswer`, `ParseError`, `UnsupportedReason`.
- `xiu_reads/` Xiu's parse-tree reads: `imports`, `inline_facts`, `arg_side_effects` and their answer and position types.
- `extract_markup_file.rs` the entry for the hand-written extractors (Svelte, Vue, Astro, Razor, Liquid, XML), the
  file-level languages, COBOL, Erlang, Nix, Objective-C, Pascal, Solidity, Terraform, VB.NET and CFQuery through the
  generic walker (`tree_sitter/`), and CFML and CFScript through `extract_cfml`; any other language is `NotMarkup`.
- `tree_sitter/` the generic grammar-driven walker, the fork's `TreeSitterExtractor` (`src/extraction/tree-sitter.ts` at
  f2b04c92), for every bound grammar. C++ brace-scope recovery comes through cppmacro's `pub(crate)` re-exports of
  `scan_cpp_brace_scopes` and `strip_cpp_template_args`. COBOL, Erlang, Nix, Objective-C, Pascal, Solidity, Terraform,
  VB.NET and CFQuery use it directly, CFScript through `extract_cfml`; `extract_language_source` also
  routes supported kernel deferrals through it.
  Positions: the walker parses UTF-16, as the fork's web-tree-sitter does, and walker code reads every
  position through `tree_sitter::PositionLayer` (`byte_range`, `start_byte`, `end_byte`, `start_position`,
  `end_position`, `text`; held as `ExtractorContext::layer` and handed to hooks in a `WalkSource`), not off
  `tree_sitter::Node`. The layer answers in UTF-8 bytes of the source being sliced. `parse_source` builds a tree with
  its layer for either encoding. The CFML tag walk (`extract_cfml`) still parses its own UTF-8 tree.
- `kernel_error.rs` `KernelError`.
- `kernel_languages.rs`, `ts_side_languages.rs`, `file_level_languages.rs` the three language lists.
- `extraction_version.rs` `EXTRACTION_VERSION`.
- `build_file_record.rs` the `FileRecord` of one extracted file.

Folders:

- `discover/` file discovery: `scan_directory`, `scan_config`, `scan_directory_with_options` with `ScanSkipStats`
  (per-file progress and unsupported-extension counts, tallied by `tally_skip`; extract-scan-stats); `git/` (listings, embedded repos, gitlinks, submodules,
  worktrees), `ignore/` (built-in defaults, build output below `src/`, workspace scope; the gitignore matcher itself
  is `crate::shared::GitignoreRules`, matched as npm `ignore` does, S-10), `walk/` (the directory walk, `include`,
  path helpers, `is_index_folder`: the index-folder rule); `would_index`, `would_index_all`
  and `IndexAnswer` (with its `Display` words): whether discovery would index a path, and for a no, why.
- `project_config/` the `ccting.json` loader and writer: one mtime-cached parse per root shared by every field,
  the fork's warnings for invalid values, extension overrides, and the include-ignored writer (two-space JSON).
- `language/` language detection from the path and, when given, the content (Flow pragma, `.h` as C++ or
  Objective-C, `.inc` as Pascal, Play routes, Shopify JSON templates, OTP `.app` files, MPEG-TS sniffing).
- `content/` the indexed text, its SHA-256 hash, UTF-8 validity, and the first UTF-16 code units as an owned
  `String`: `utf16_prefix_lossy` (U+FFFD for a split surrogate pair, which nix and lua call). The borrowed form, a
  `&str` that leaves out a split pair, is `shared::utf16_prefix`.
- `limits/` the 1 MB limit, bounded reads, the oversize stamp and error, the request-time parse budget and the index
  parse budget (`parse_timeout_ms`, `resolve_parse_timeout_ms`, `resolve_parse_budget_ms`, `parse_timeout_result`,
  `parse_timeout_message`).
- `pascal/` Pascal's system names (`is_pascal_system_name`).
- `generated/` the `generated` flag: path convention, header banner, unnamed minified scripts.
- `decode/` the kernel's five tables (meta, nodes, edges, refs, arena) into the shared model.
- `preparse/` the offset-preserving `preParse` for C and C++ (`ccpp/`: `mask/`, `shared/`, `c/`, `cpp/`), Objective-C (`ccpp/objc/`, `pre_parse_objc`), C#
  (`csharp/`) and Kotlin (`kotlin/`).
- `commonjs/` CommonJS `require('…')` as an `imports` reference.
- `cppmacro/` C++ methods a file's own function-like macros define (extract-preparse's `methods/`: `heads/`, `lex/`,
  `macros/`), placed by the file's braces (extract-base's `scopes/`); extract-base's `text/` holds the comment and
  raw-string lexing both share.
- `cfnptr_sweep/` the C function-pointer sweep's input and output types around the kernel's `crate::cfnptr::scan_file`.
- `js/` JavaScript string semantics for the ported TypeScript passes: a source as UTF-16 units, scanned through
  `js_view` (one byte per unit), with JavaScript's `\s`, `\w`, `trim`, `indexOf`, regex reading and number printing.
- `cpp/` (source-files, public for resolve's C++ macro walk) C and C++ source text the passes share: `RawStrings`
  (`mask` turns each raw string literal to NUL units, line endings kept; `restore` puts them back) and
  `literal_end` (the end of a string or character literal); extract-preparse's `ccpp/` passes call both.
- `markup/` what every hand-written extractor shares: file node, node, `contains` edge, bare reference, `now_ms`.
- `mybatis/` the XML extractor (MyBatis 3 and iBatis 2 mappers; any other XML file gives its file node alone).
- `sfc/` the component extractors (`svelte/`, `vue/` with `options/` and `template/`, `astro/`, `razor/`) and the
  shared script fold (`script_blocks`, `extract_script_block`, `fold_script_result`).
- `liquid/` the Liquid extractor and `json/`, its own tolerant JSON reader for Shopify JSON and `{% schema %}`.

## Fork to Rust mapping (Rust only; there is one port)

Taken from each module's doc comment.

| Fork (`4fdda779`, R-18) | Rust |
|---|---|
| `src/extraction/index.ts` (discovery half: `scanDirectory`, ignore rules) | `discover/` |
| `src/extraction/index.ts` `buildFileRecord`, `hashContent`, `readSourceOrStamp` | `build_file_record.rs`, `content/` |
| `src/extraction/grammars.ts` (`detectLanguage`, `isSourceFile`, `EXTENSION_MAP`, MPEG-TS check) | `language/` |
| `src/extraction/grammars.ts` `isFileLevelOnlyLanguage` | `file_level_languages.rs` |
| `src/extraction/grammars.ts` `yieldsSymbols` | `crates/extract-base/src/yields_symbols.rs` |
| `src/extraction/extraction-version.ts` | `extraction_version.rs` |
| `src/file-limits.ts`, `src/extraction/parse-budget.ts` (`resolveParseTimeoutMs`, `resolveParseBudgetMs`, `parseTimeoutResult`, `parseTimeoutMessage`) | `limits/` |
| `src/extraction/generated-detection.ts` | `generated/` |
| `src/extraction/kernel/index.ts` (`tryKernelExtract`, `preParsedSource`) and upstream `kernel/src/lib.rs` `extract_file` | `extract_file.rs`, `extract_file_within.rs`, `preparse/pre_parse.rs` |
| `src/extraction/kernel/decode.ts` (`decodeExtractBuffers`) | `decode/` |
| `src/extraction/languages/c-cpp.ts` (preParse), `languages/csharp.ts` (preParse) | `preparse/ccpp/`, `preparse/csharp/` |
| `src/extraction/languages/c-cpp.ts` `maskCppRawStrings` | `cpp/` (source-files) |
| `src/extraction/languages/kotlin.ts` (preParse, `preParseKotlin`) | `preparse/kotlin/` |
| `src/extraction/commonjs-requires.ts` | `commonjs/` |
| `languages/cpp-macro-methods.ts`, `languages/cpp-brace-scopes.ts` | `cppmacro/methods/`, `cppmacro/scopes/`, `cppmacro/text/` |
| upstream `kernel/src/lib.rs` `cfnptr_scan_files` (Node wrapper) | `cfnptr_sweep/` |
| `src/extraction/tree-sitter.ts` `extractFromSource` (routing of the non-kernel languages) | `extract_markup_file.rs` |
| `src/extraction/mybatis-extractor.ts` | `mybatis/` |
| `svelte-extractor.ts`, `vue-extractor.ts` (+ `vue-options-api.ts`, `vue-template-calls.ts`), `astro-extractor.ts`, `razor-extractor.ts`, `sfc-script.ts` | `sfc/svelte/`, `sfc/vue/` (`options/`, `template/`), `sfc/astro/`, `sfc/razor/`, `sfc/` script fold |
| `src/extraction/liquid-extractor.ts` (npm `jsonc-parser` for Shopify JSON) | `liquid/`, `liquid/json/` |
| (no fork file: JavaScript's string semantics, the extractors' shared object literals) | `js/`, `markup/` |

## Kernel or Rust: the defer rule

What the code hands to the kernel and what it does itself (`crates/extract/src/extract_file_within.rs`,
`crates/extract-preparse/src/preparse/pre_parse.rs`, `crates/extract/src/extract_markup_file.rs`):

- **Kernel:** the walk and the tree, for the 20 `KERNEL_LANGUAGES` only (`kernel_languages.rs`, checked against
  `crate::langs::LANGUAGES` by its test). `extract_file_within` refuses any other language as `Unsupported` before
  the call (`extract_file_within.rs:42-44`).
- **Rust, before the kernel:** `pre_parse` rewrites C, C++, C# and Kotlin source on its UTF-16 units, offsets kept, so the
  kernel parses the fork's text. Every other language reaches the kernel as written.
- **Rust, after the kernel:** the decode of the five tables; CommonJS `require` references (JavaScript, JSX,
  TypeScript, TSX), read from the source as written; for C++, `append_cpp_macro_methods` on the source and the
  pre-parsed text.
- **Rust source, after the kernel or its walker:** `extract_language_source_with` appends the calls written inside
  macro bodies (`assert!(set.is_match(..))`, `macro_rules!` transcribers), which the kernel reads only inside its 22
  expression macros (`RUST_EXPRESSION_MACROS`, kernel/src/rustlang.rs:2022-2026; those calls it already holds are not
  appended again) and the walker leaves as unread token trees, as `calls` references in the kernel's naming (`rust_macro_calls/append_rust_macro_calls.rs`).
  It lexes the source once more and parses nothing; a source nesting brackets deeper than 256 levels gets none, and
  a parenthesized callee `(f)(x)`, which the kernel names `f`, is not read (one lost edge, never a false one).
  The Fn-trait sugar is told apart by name, not position: a bare `Fn`, `FnMut` or `FnOnce` followed by `(` is never a
  call, and a longer path ending in one is a call unless it is `std::ops::`, `core::ops::`, `::std::ops::` or `::core::ops::` (Orc
  #15389); so a bare value call of a user item named `Fn` inside a macro body is not read.
  Ting's own pass, not the fork's (R-5; the D3 Rust edges it adds above the fork are parity known-difference rows
  21, the semver edge total 1,059 against the fork's 951, and 23, the five Rust answers those edges change:
  `crates/tessera/tests/parity/known-differences.tsv`). It costs
  about 9% of Rust extraction time and about 0.05% of a cold index (ripgrep, Orc #15174). `extract_file` does not run
  it.
- **The kernel times out:** a kernel message starting `timeout:` (the parse ran past the file's budget) is not a defer:
  `extract_file_within` returns `Ok(parse_timeout_result(..))`, and no walker fallback runs
  (`crates/extract/src/extract_file_within.rs`).
- **The kernel defers:** every walker returns `defer: parse tree contains errors` on a tree with errors (C/C++: unless
  `CODEGRAPH_KERNEL_CCPP_ERROR_EXTRACT=1`, `kernel/src/ccpp/mod.rs`), and the stack guard returns
  `defer: nesting too deep` (`kernel/src/stack.rs`). `extract_file_within` maps any message containing
  `defer:` to `KernelError::Defer` and returns no result: the CommonJS and macro-method passes do not run. The fork
  takes its wasm `TreeSitterExtractor` path for such a file. `extract_language_source` tries the Rust walker for
  Swift, Rust, C, C++, C#, TypeScript, TSX, JavaScript, JSX, Kotlin, Dart, Lua, Luau and Python deferrals; other deferrals remain errors (`walker_fallback.rs`). It adds no frameworks
  (S-77). A Rust file the walker recovers still gets its macro-body calls (above). Sync reaches it through
  `extract_language_source_with`, and records a deferral the walker fallback does not
  take as a file with no nodes and a `kernel_defer` error (`crates/index/src/index/kernel_error_entry.rs`).
- **Python recovery cannot restore definitions after an unclosed bracket:** tree-sitter-python recovers an unclosed
  `[`, `(` or `{` by letting the enclosing `function_definition` absorb the rest of the file. The following `def` lines
  become loose `identifier` and `call` nodes inside an `ERROR` child, so the walker fallback indexes the definitions
  before the error and none after it. The enclosing function's span runs to the last line it absorbed. Example:
  scorecard `incomplete-unparsable-python`, `inventory/stock.py` :30. `low_stock` spans :29-40, and `reorder_list`
  (:33) and `find_item` (:37) are not indexed, with their edges. The fork's wasm parse gives the same tree. Ting
  does not scan the text for them.
- **A script block deferred inside a component:** for Svelte, Vue and Astro, `sfc/extract_script_block.rs` turns the
  refusal into a warning (no code) naming the language and the kernel's message, and the block gives no nodes. Razor
  calls `extract_file` itself (`sfc/razor/razor_block_refs.rs`): a declined C# block gives no references and a warning
  with its line; a declined inline `<script>` block is dropped without a warning, as the fork drops it. The fork's wasm extractor always gives a result there.
- **Rust, no kernel:** the hand-written extractors (`mybatis/`, `sfc/` markup, `liquid/`) and the file-level languages,
  through `extract_markup_file`.

## The 21 languages the kernel lacks

`TS_SIDE_LANGUAGES` (`crates/extract-base/src/ts_side_languages.rs`), with what happens today. `extract_file` gives every one of them
`Unsupported`; the column is `extract_markup_file`'s answer, which is the path sync takes.

| Language | Today | Code |
|---|---|---|
| svelte, vue, astro | extracted: component in a file node, script blocks through the kernel's TS/TSX/JS walker, markup calls and tags (Vue: Options API methods) | `sfc/svelte/`, `sfc/vue/`, `sfc/astro/` |
| razor | extracted: one component node (no file node), directive and tag types, C# blocks through the kernel's C# walker, and references from inline executable JS/TS `<script>` blocks (Razor comments and constructs blanked, `<text>`/`@:` output kept, executable MIME types only, refs through the SFC kernel script path and owned by the component, script-block errors dropped as the fork does; R-18 #2, fork 4fdda779 razor-script.ts); no edges | `sfc/razor/` |
| liquid | extracted: file node, rendered snippets and sections, schema blocks, variables (each `assign`, then each `capture`, so an assign keeps its id beside a same-name capture; names are word units and hyphens; a bare capture's trailing `-` before `%}` is the trim marker, part of neither the name nor the node's matched span, and a quoted name keeps its whole group and span; a name not followed by space, `%}`, `-%}` or the end, such as a dotted name, gives no node; `capture_name_end` stands in for the fork's lookahead; R-18, fork 4fdda779 liquid-extractor.ts:464-484); a `.json` path is a Shopify JSON template (section references only) | `liquid/` |
| xml | extracted: file node; for a MyBatis or iBatis mapper its statements, includes and `contains` edges | `mybatis/` |
| yaml, twig, properties | file-level only: an empty result (no file node), `duration_ms` 0 | `file_level_languages.rs` |
| erlang | extracted through the generic walker with the Erlang hooks (`ErlangExtractor`) | `extract_markup_file.rs` (`Language::Erlang` arm), `tree_sitter/`, `erlang/` |
| nix | extracted through the generic walker with the Nix hooks (`NixExtractor`) | `extract_markup_file.rs` (`Language::Nix` arm), `tree_sitter/`, `crates/extract-nix` |
| terraform | extracted through the generic walker with the Terraform hooks (`TerraformExtractor`) | `extract_markup_file.rs` (`Language::Terraform` arm), `tree_sitter/`, `crates/extract-terraform` |
| solidity | extracted through the generic walker with the Solidity hooks (`SolidityExtractor`) | `extract_markup_file.rs` (`Language::Solidity` arm), `tree_sitter/`, `crates/extract-solidity` |
| pascal | extracted through the generic walker with the Pascal hooks (`PascalExtractor`); a `.dfm`/`.fmx` form through `extract_dfm` | `extract_markup_file.rs` (`Language::Pascal` arm), `tree_sitter/pascal/`, `crates/extract-pascal` |
| cobol | extracted through the generic walker with the COBOL hooks (`CobolExtractor`) | `extract_markup_file_with.rs` (`Language::Cobol` arm), `tree_sitter/`, `cobol/` |
| vbnet | extracted through the generic walker with the VB.NET hooks (`VbnetExtractor`) | `extract_markup_file_with.rs` (`Language::Vbnet` arm), `tree_sitter/`, `vbnet/` |
| objc | extracted through the generic walker with the Objective-C hooks (`ObjcExtractor`) | `extract_markup_file_with.rs` (`Language::Objc` arm), `tree_sitter/`, `crates/extract-objc` |
| cfml, cfscript | extracted by `extract_cfml`: a bare-script file goes to the cfscript walker; a tag file is walked tag by tag, and its `<cfscript>` and `<cfquery>` bodies and tag expressions go through their own grammars | `extract_markup_file_with.rs` (`Language::Cfml \| Language::Cfscript` arm), `crates/extract-cfml` |
| cfquery | extracted through the generic walker with `CfqueryExtractor` (calls in `#hash#` expressions only) | `extract_markup_file_with.rs` (`Language::Cfquery` arm), `crates/extract-cfml` |
| arkts | extracted through the generic walker with TypeScript's mappings and hooks plus the ArkTS struct, decorator and `build()`-DSL call hooks (`ArktsExtractor`) | `extract_markup_file_with.rs` (`Language::Arkts` arm), `tree_sitter/`, `crates/extract-arkts` |

In the fork (`src/extraction/tree-sitter.ts` `extractFromSource`), arkts, pascal, objc, solidity, nix, cobol, vbnet,
erlang and terraform run through its generic `TreeSitterExtractor`. `cfml` and `cfscript` files go to the hand-written
`CfmlExtractor`, a dialect switch that hands script and SQL to the cfscript and cfquery grammars through
`TreeSitterExtractor`, and Pascal's `.dfm`/`.fmx` forms go to the hand-written `DfmExtractor`. Ting ports that walker
as `tree_sitter/` (grammar-walker, S-36): ArkTS, COBOL, Erlang, Nix, Objective-C, Pascal, Solidity, Terraform, VB.NET and
CFQuery use it directly, CFML and CFScript through `extract_cfml` (which hands script and SQL to the cfscript and cfquery walkers), and the fourteen walker-fallback languages (Swift, Rust, C, C++, C#, TypeScript, TSX, JavaScript, JSX, Kotlin, Dart, Lua, Luau, Python) use it on supported
kernel deferrals through `extract_language_source`. Each other language joins through its
own grammar feature, which binds the grammar and closes its rows of the S-36 deferred-proof table red-first
(`workcrews/extract/ledger/reports/grammar-walker-acceptance.md`); `crates/extract/tests/extract/arkts_golden.rs` proves
the walker branches only ArkTS reaches. Erlang is not done until its public sample repo run
passes (`docs/MISSION-tessera-2026-10-30.md:103`, Done item 3). Detection already names them (`EXTENSION_MAP`:
`.ets`, `.pas`, `.m`, `.sol`, `.nix`, `.cfc`, `.cobol`, `.vb`, `.erl`, `.tf` and the rest); `cfquery` has no extension of
its own (the fork reaches it through the CFML dialect switch). Ting supports all of them before it replaces the
fork (`docs/MISSION-tessera-2026-10-30.md:46`, Languages).

## Invariants

- **The fork's offsets.** Every pass ported from the fork's TypeScript works on the source's UTF-16 code units
  (`js/`), so offsets, lines and columns are the ones JavaScript computes (`preparse/mod.rs`, `cppmacro/mod.rs`,
  `mybatis/mod.rs`, `sfc/mod.rs`, `liquid/mod.rs`).
- **Offset-preserving preParse.** `pre_parse` keeps each offset of the source it blanks; the kernel reads the fork's
  text.
- **`Defer` is routing, not a fault** (`kernel_error.rs`): the caller decides what a deferred file gets.
- **One extraction route per language.** `extract_file` takes exactly `KERNEL_LANGUAGES`; `extract_markup_file`
  refuses every kernel language with `NotMarkup`.
- **Bounded reads.** `read_bounded_source` never holds more than the limit plus one byte; it stats the open handle again
  and stops the read one byte past the limit. On Unix it opens with `O_NONBLOCK` (`open_source`), so a FIFO swapped in
  after the path stat cannot block the open, as the fork's `readSourceText` (file-limits.ts:30-49 at 4fdda779);
  a handle that is not a regular file is refused. The tests drive the stat-to-open swap through `read_bounded_with`'s
  opener seam.
- **The hash matches the fork's.** `hash_content` is SHA-256 hex of the `indexed_text` (invalid UTF-8 replaced as Node
  does; an oversize file's stamp).
- **`generated` is decided once,** in `build_file_record`, from the path and the content; a ranking hint, not a filter.
- **Charter:** 400 source files, the longest 136 lines; one public symbol per file; no `unwrap()` or `expect()` outside
  tests.

## Known differences from the fork

- **Deferred extraction:** `extract_language_source` has a Rust walker fallback for Swift, Rust, C, C++, C#, TypeScript, TSX, JavaScript, JSX, Kotlin, Dart, Lua, Luau and Python;
  sync takes the same fallback through `extract_language_source_with`, and a deferral in any other language still gives a file with no nodes (see the defer rule). Markup extraction does not
  use the fallback for script blocks: Svelte, Vue and Astro warn and omit a deferred block; Razor drops an inline
  script block without a warning and warns for a declined C# block. The fork recovers partial results.
  A file the fallback walker read from a parsed tree (`fallback_only`, set in `walker_fallback.rs` from `read_a_tree`)
  is stored with one more `errors` entry after the result's own (`build_file_record.rs`): `{message: "Read only by
  the fallback walker; the kernel deferred this file", severity: Warning, code: "fallback_only"}`; no-tree walker
  answers, the kernel's parse and the markup path leave the flag false.
- **preParse not ported** for TypeScript/TSX (`blankFlowSyntax`, `blankExportTypeStar`) and
  Swift (`joinSwiftCompositionContinuations`), nor the TypeScript re-export signature restore (`pre_parse.rs`,
  `extract_file_within.rs`).
- **Twelve languages not extracted** (the table above).
- **Kernel path:** the kernels are the same code, and the fork's extraction is its wasm path (`docs/KERNEL.md`), so a
  kernel-language answer, and a component's script block, can differ for that reason alone.
- **`duration_ms`** is fractional milliseconds from `Instant` on every entry that times itself (the markup notes
  record it as a difference from the fork; not checked against the fork here).
- **`errors`** from the MyBatis and Liquid extractors is always empty (`mybatis/extract_mybatis.rs`,
  `liquid/extract_liquid.rs`). The component extractors carry the kernel's errors from their script blocks
  (`sfc/fold_script_result.rs`) and the warnings for declined blocks.
- **Discovery:** each version-control listing goes through the `ccvcslib::Vcs` its caller passes; the public
  discovery entries (`scan_directory_with_options`, and through it `scan_directory`; `build_default_ignore`,
  `build_scope_ignore`, `discover_embedded_repo_roots`, `find_unindexed_ignored_repos`) pass
  `shared::git::default_vcs()`. `default_vcs` lives in crate `shared` (`git/default_vcs.rs`): it is the program's one choice of `Vcs`, ccvcslib's `GitVcs` under its default environment policy. Each git call is bounded by ccvcslib's `git_run`: it stops after 10 s with no progress, and after 60 s in all (the fork gives each call 5 to 60 s).
  `scan_directory_with_options` calls its progress callback synchronously, once per accepted file, where the fork's
  `scanDirectoryAsync` reports from an async loop; the order and counts are the fork's. As in the fork, the fallback
  walk's final `include` union adds files without progress events or skip counts.
- **MyBatis:** U+FFFD where the fork keeps half a surrogate pair in its 200-unit SQL preview cut
  (`mybatis/preview_sql.rs`).
- **Liquid:** a JSON template nested thousands deep is read (the fork overflows its stack and records `parse_error`);
  a non-string schema name is written as text, as a template literal writes it (`liquid/schema_name.rs`); a lone
  surrogate in a name becomes U+FFFD; schema-name arrays deeper than 256 are written empty past that depth
  (`liquid/json/js_value_string.rs`). The reader is our own, not a crate: `jsonc-parser` 0.34 differs from npm
  `jsonc-parser` on four inputs (`crates/extract/tests/extract/jsonc_crate_comparison.rs`; the crate is a dev-dependency only).
- **Fork quirks kept on purpose** (the goldens pin them): the Svelte template-call column is the expression's `{`
  plus the call's offset, one before the callee (`sfc/svelte/svelte_template_calls.rs`); an Astro open expression sits
  at the line's last `{` (`sfc/astro/astro_template_calls.rs`). The markup-sfc request also lists `async *gen()` read as
  member `async`, Svelte `{$state()}` read as a call to `state` and Razor's tag regex on every line; the code does not
  mark those.
- **Line starts** count `\n` only (`js/line_starts.rs`); U+2028 and U+2029 do not start a line.
- **Goldens are our own output** (`crates/extract/tests/extract/golden`), not the fork's. Leads compared some outside make: the
  fork's MyBatis extractor matched on all 17 XML fixtures; its Svelte, Vue, Astro and Razor extractors on 58 of 59
  (`edge/deferred.vue` differs: the kernel refuses a broken script); its Liquid extractor on 26 of 28 (the two listed
  above). Parity proves the rest (`docs/MISSION-tessera-2026-10-30.md:103`, Done item 3).

## Validation commands

| Purpose | Command |
|---|---|
| The whole zone | `make zone-test-one DIR=crates/<crate>` for each of `source-files`, `extract-base`, `extract-preparse`, `extract-erlang`, `extract-nix`, `extract-pascal`, `extract-solidity`, `extract-terraform`, `extract-objc`, `extract-arkts`, `extract-cfml`, `extract` (each runs its lib and integration tests) |
| One module's unit tests | `make zone-test-one DIR=crates/<crate>/src/<module>` (filter: `CARGO_TEST_ARGS=<name>`) |
| Integration tests (fixtures, goldens, discovery over throwaway git repos) | `make zone-test-one DIR=crates/extract/tests` |
| Records | `make zone-test-status` |
| Type check (the push gate) | `make check` |
| Format | `make fmt` |
| File length | `find crates/{extract,extract-arkts,extract-base,extract-cfml,extract-erlang,extract-nix,extract-objc,extract-pascal,extract-preparse,extract-solidity,extract-terraform,source-files}/src -name '*.rs' ! -name '*_tests.rs' -exec wc -l {} + \| sort -n \| tail` |

The golden writers in `crates/extract/tests/extract` are `#[ignore]`d; they rewrite `crates/extract/tests/extract/golden` when run by name.

## Doc drift

`docs/SPEC-ting-server.md` does not cover extraction and there is no INTERFACE document for it, so
nothing drifts from those. `docs/KERNEL.md` agrees with the code. Between the lane's notes (`ledger/`) and the code,
the code wins:

- **The markup route has a caller:** sync's `extract_one_with`, through `extract_language_source_with` ->
  `extract_markup_file_with`; `extract_markup_file` itself is the never-cancelled wrapper only tests call (the markup-file-level, markup-sfc and markup-liquid
  notes say none).
- **`extract_markup_file`'s refusal** is `KernelError::NotMarkup` ("no markup extractor for <lang>"); the
  markup-file-level note's "the kernel does not extract <lang>" wording is now `Unsupported`'s alone.
- **`cppmacro/text/index_of.rs`** no longer exists; `js::index_of` serves both (the markup-sfc note lists it as open).
- **`jsonc-parser`** is already a dev-dependency with a comment saying why; `globset` is gone from `Cargo.toml` (the
  markup-liquid and file-scan notes list both as open for Orc).
- **The error type** is `KernelError`, not the kernel-entry note's `ExtractError`.
