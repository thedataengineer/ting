# Lane guide: resolve

Owner: the `resolve` lane (`Coord-resolve`). Walls: the crates `strip-comments`, `resolve-base` and `resolve`, and `crates/tessera/tests/resolve` (the team's `rules/product.md`, not in this repo, R-22). Ports CodeGraph's `src/resolution`
(the fork at commit `4fdda779`, codegraph-hub 1.6.2-sm.12, R-18; citations naming `f2b04c92` lines stay true for that
commit; about 81k lines) to Rust, a feature at a time.

## Purpose

Link what the extractor could not: an unresolved reference (a call, an import, an `extends`, a type use) to the node it
names, and turn each link into an edge. Strategies run in the fork's order, and the highest confidence wins:

A CFML or CFScript include (`driver/match_cfml_include`, fork index.ts:1806-1819, `isCfmlTemplatePath` :4845-4847) is decided before the steps below: a template file or nothing. It takes only the file-path match of step 2, never binds the including file, and the fork's written-path resolution, `resolveCfmlIncludePath`, is not ported.

1. the import strategy (what the file imports, re-export chains, default exports, a member read through a default binding, static members), returning at once from 0.9;
2. name matching (for Dart, first a call through an import prefix or a directive's URI (`decide_dart_reference`); file path (below), then qualified name (a Go reference written through a project import first binds that package's member, `match_go_qualified`); then a chained call: for Swift, Objective-C (`[[X alloc] init]`, `X.alloc().init`), Java, Kotlin, Scala and Pascal through `match_dotted_call_chain`, for Rust through `match_scoped_call_chain`; for Java, Kotlin and Scala next a call through its receiver's declared type (`match_jvm_receiver_call`), whose decided answer, an edge or none, ends the matching; for Swift a member call through its receiver, for Rust and Pascal the same
   member call, for TypeScript, JavaScript, TSX and JSX its typed-receiver step, then a call on an object-literal holder's path (`match_object_path_member`), then `match_class_method`; for Python its typed-receiver step, then `match_class_method`,
   then the receiver-name guesses (`receiver_name_guesses`), for CFML, CFScript, Dart, Lua and Luau the same three steps, for Objective-C, after that chain, a dotted call's typed receiver (a local, parameter, ivar or property) through `objc_receiver_call`, then for a call it leaves open `match_class_method` and the receiver-name guesses, for Go, a dotted call whose receiver is one name: a local named like a standard-library package read by its declaration, a package-level variable's type, then the receiver's declaration in scope (`go_typed_receiver_call`), then for a call they leave open `match_class_method` and the receiver-name guesses (a Go chain receiver takes `match_class_method` alone), for PHP `php_receiver` (a typed receiver, then the receiver-name guesses, never `match_class_method`), for C# `csharp_receiver` (a typed receiver, then the receiver-name guesses with C#'s rules, never `match_class_method`; the fork's `matchMethodCall` C# branch), for Kotlin and Scala, a call `match_jvm_receiver_call` leaves open, `match_class_method`, then the receiver-name guesses, for Ruby its typed-receiver step, then the receiver-name guesses (never `match_class_method`), for a VB.NET dotted call `match_vb_typed_call`, then `match_class_method`, for the other languages
   class-method; exact name; with a language gate; last, a Kotlin or Scala call's answer moves to the one same-owner overload its argument count fits, `retarget_self_overload`, fork name-matcher.ts:32316, :32391-32442). A Go dotted name whose first segment is a standard-library package, with no project import, asserted local or project local of that name, is dropped in the driver before any strategy (`is_go_stdlib_dropped_call`). A C or C++ call its receiver decides (`cpp/receiver/`) is answered before all of this, in the driver's `match_name`. A Swift call written on another receiver never binds
   to its own caller (FO-3). A function used as a value (`function_ref`) has its own matcher; in Swift it reaches
   only a method of the type around it (FO-3).

File path (`match_by_file_path`, the first part of step 2; fork `matchByFilePath` name-matcher.ts:63-126, strategy 0 at :32850-32853): a reference containing `/` or ending in a short extension (`Foo.h`, an ObjC `#import`) resolves to a file node. Exact path or qualified name 0.95; a path or qualified name ending in the reference 0.85, the candidate in the referencing file's directory when there is one, else the highest of directory proximity (capped at 80) plus 5 for the language family, the first highest winning (fork `pickClosestFileNode` :135-155); the only file of that name 0.7. A plain string suffix, as the fork's. It runs before qualified name, behind the language gate.

A C or C++ class member's or alias's declared type (`cpp::is_cpp_declared_type_ref` / `match_cpp_declared_type`, fork
index.ts:1693-1695) is answered first in `resolve_one_inner`, before the Objective-C route, and the route returns at
once: no other strategy sees the reference. It ports a plain or qualified name through the holder's scopes with
their class bases, the `using`s and namespace aliases written before the reference, and the global scope, the nearest
declaration above, C's only visible type of that name (0.7), and template parameters in scope (any C-family holder, so
a C-labelled header's C++ template head counts). A declared-type name is looked up first under the one name an
object-like `#define` renames it to, where that macro is certainly defined at the reference's line in its translation
unit (fork `cMacroRename`, c-macro-renames.ts:76-105; `isCppMacroDefinedAt`, cpp-macro-visibility.ts:106-120), then as
written. When nothing is found, the one type that a file including the holder's file, directly or through others,
defines is linked at 0.7 (`definedByIncluder`, cpp-supertypes.ts:194-205). Only an alias in the middle of a qualified
name and the namespace a macro opens give no edge; whatever the route cannot decide gives no edge, never ordinary
routing.

An Objective-C member's or alias's declared type (`is_objc_declared_type_ref`: a `references` edge from a struct, union
or type_alias node) is answered next in `resolve_one_inner`, by `match_by_exact_name` alone (fork index.ts:1697-1698):
no framework, import or fuzzy match sees it. The answer then passes the gates below.

A Dart member read (`x.area`, a `references` reference) is answered just before it, by `match_dart_member_read` (fork
`matchDartMemberRead`, name-matcher.ts:6374-6392, called at index.ts:1715): the getter its receiver's type reaches,
linked as a call, or nothing, never a getter found by name alone. A Dart chain link (a later link of a chain, `a.withEmail(e).withPassword(p)`, which arrives bare) is answered before
the pre-filter, the function-ref path and the frameworks (`resolve_one_inner`) by `match_dart_chain_link` (fork
`matchDartChainLink`, name-matcher.ts:5382-5406, called at index.ts:1719). It links the member its typed receiver
reaches, at 0.85 (`qualified-name` for a static member, `instance-method` otherwise), or nothing, never a member found
by name alone. The answer then passes the gates below (FO-9d).

Right after the Dart chain-link check, a TS/JS `super.name(…)` call a class member makes is answered by
`js::match_js_super_call` (fork `matchJsSuperCall`, js-super-calls.ts:46-60, called at index.ts:1746-1747): the
nearest method of that name, static or instance as the calling member is, among the ancestors the class `extends`
(an imported parent is the node its import resolves to, else the class of that name; `implements` is no parent), at
0.9 instance-method, or nothing when no project ancestor declares it. A call the index cannot place in a class member
(an object literal's method, a class expression's) goes on to the steps below.

Next, `resolve_one_inner` drops a JS-family or ArkTS reference the fork's driver
treats as built-in or external (`driver/is_js_built_in_or_external.rs`, fork index.ts:1774-1778, :3743-3771): a
`console.`, `Math.` or `JSON.` name, a runtime global (`JS_BUILT_INS`) the file does not import, an ArkTS `$r` or
`$rawfile`, and the ten React hooks (`is_react_hook`), for every reference kind; a runtime global the file
imports under that name is kept, and a React hook is dropped whether the file imports it or not
(`ReferenceResolver.type_imports` decides the runtime-global case). No framework, import or name match sees a
dropped reference.

Before `resolve_one_inner`, a Pascal reference whose name is a built-in or a standard unit's (`pascal/is_pascal_built_in.rs`: the fork's `PASCAL_BUILT_INS`, a unit prefix as spelled, or `system.` in any case; fork index.ts:185-210, :3852-3862) is answered by `pascal_built_in_answer` alone. A bare call to one of the 35 System built-ins is the fork's System call: the declaration its scope reaches first, or nothing when there is none, when it is data that holds no routine, or when it is the unit's own and declared under a conditional-compilation block (`match_pascal_system_call`, pascal-scope.ts:154-171). Any other bare call is the routine nested where the call is made, or what a nested routine's scope declares first (`match_pascal_nested_call`, pascal-scope.ts:441-462). Everything else links nothing, as the fork drops it (index.ts:1774-1778).

A VB.NET member read through a receiver path (`Type.Member`, `x.Member`, `Me._h.Title`, `A.B.C`) resolves in `vbnet/` alone, before the frameworks
(`match_vb_member_read`, fork matchVbMemberRead vbnet-receivers.ts:1706-1804): through a namespace, the type or Module
member it declares; through a value, the member of the value's type at 0.9 by instance method; through a type's name, a
`Shared` member first, a method at 0.85, else the member at 0.9 with the type as a second target only when the type is
named itself and the read is outside it (`read_through`, fork readThrough :1563-1588). A `With` block's call through a
path follows (`match_vb_path_call`, index.ts:1906-1908), and a dotted VB.NET call is typed by its receiver in
`match_receiver` (`match_vb_typed_call`, name-matcher.ts:24577-24585) before `match_class_method`.

A Lua or Luau `require` is its module file or nothing (`driver/match_lua_require`, 0.9 by import, fork index.ts:2070-2077),
and a bare Lua call through a `local` alias, or to a Lua global the calling file does not declare, is decided before any
name match (`match_lua_bare_call`, fork name-matcher.ts:32682-32691); both are answered right after the Dart chain link.
A CFML or CFScript component path (an `extends` or `implements` name with a `.` or `/`, an `instantiates` name with a
`.`) or a call on a construction (`createObject(…).init`, `new a.b.Batch().init`) is the component or method it names,
or nothing (`driver/match_cfml_component`, fork index.ts:1786-1803).

A Pascal parenless name (`{call|read|ref|recv|args[=target][@Class]}.Path`) is answered by
`driver/pascal/match_parenless_ref` instead of `resolve_one_inner`, so it never reaches ordinary matching (fork
index.ts:1700-1703).

Every answer then passes the gates of `resolve_one` (`driver/gate_answer.rs`), in order: the imports target, the
`#define` target (FO-9), the Go target kind (FO-10), Swift type visibility, generic parameters, the Dart local gate
(`gateDartLocal`, dart-local-scope.ts:50-676, FO-9c) and Rust scope; then a Dart `references` answer whose target is
the reference's own source is dropped (index.ts:1632-1636, FO-9c); last, an import's answer for a name the calling
JS/TS function binds itself in scope at the reference is dropped (index.ts:1652, `is_import_shadowed_by_js_binding`). A JS/TS function value whose import the calling function shadows never takes the
import. It takes the function-ref answer only when that declaration lies inside the calling function, otherwise none
(`resolve_function_value`). A Pascal `calls` answer then passes
`gate_pascal_call` (fork index.ts:1666), which re-decides a call that landed on data or on a nested routine by the
call's Delphi scope.

Built so far (feature `resolve-core`): the framework, the ES-module family's import resolution (TypeScript, JavaScript,
TSX, JSX, ArkTS, Svelte, Vue, Astro), tsconfig/jsconfig aliases, workspace packages and exact/qualified-name matching;
then Swift and Objective-C name matching (`resolve-swift-objc`), the store-backed context and driver
(`resolve-store-context`), for Swift the shared instance-method machinery (`resolve-method-matching-swift-receivers`; its typed-receiver step
also serves the JS family and Python), and
the cross-file visibility check on the name match the driver settles on (not on the TS/JS/Python chain-call path) and
the fuzzy last resort for Swift and Objective-C
(`resolve-method-matching-visibility-fuzzy`); then Rust: scope, receivers and shared method matching
(`resolve-rust-scope`, `resolve-rust-receivers`, `resolve-rust-shared`; "Rust resolution"); then the framework
registry with SwiftUI, UIKit and Vapor (`resolve-frameworks-registry-swift`; "Framework resolution"); then Swift
function values and the own-caller gate (`resolve-swift-function-ref-and-bare-method`, FO-3) and the Go target-kind
gate (`resolve-go-type-position-gate`, FO-10); then Express and Go route extraction (FO-18,
`resolve-express-chi-routes`); then the Spring and Astro framework resolvers (`resolve-spring-framework`).
What the other languages have ported (C and C++, C#, Java, Kotlin, Scala, Ruby, Dart, Lua, Pascal, CFML, COBOL imports, Go
package members, Terraform) is in "Internal map" and the divergences paragraph after the mapping table; the rest, and
every framework resolver outside the default registry ("Framework resolution" below), is a later feature (the list is at
the end). Callback
synthesis (`synthesis::synthesize_store`) runs at the end of a cold build (S-65, sync's `synthesis_step`). A sync's
refresh of it goes through the gated `refresh_synthesis`, which sync's `run_sync` calls after the sweep, through
`refresh_step` (`crates/index/src/engine/run_sync.rs:127-129`; S-91, sync-refresh-synthesis).

## Boundary

- Reads: a graph and files through `ResolutionContext` (below). The resolvers themselves never touch the database or the
  file system; `store_context::StoreContext` implements the trait over the store's tables and the project root on disk,
  and tests use `MemoryContext`.
- Writes: the resolvers write nothing (`ReferenceResolver::create_edges` returns `Vec<Edge>`).
  `store_driver::resolve_store_references` (and its `_with_progress` and `_in_files_with_progress` variants) and
  `resolve_store_references_parallel` are the one writer: per batch, in one store transaction
  (`Store::persist_resolve_batch`), they write the resolved edges (and the Swift type-member edges), delete the
  resolved reference rows and park the failures, all or none, on the caller's thread and in batch order, through
  `persist_resolved`. The fork commits those steps separately and keeps what it wrote before a failure
  (index.ts:3052-3058); a known difference on the failure path only (S-192).
- Parallel: once its pool has started, `resolve_store_references_parallel` resolves each batch of 1,000 or more
  references (resolver-pool.ts:47) on read-only workers, `store_driver::resolver_pool::ResolverPool` (crate-internal;
  fork `resolver-pool.ts`/`resolver-worker.ts`): `ParallelResolve.workers` threads, 4 by default, or as many as asked
  up to 16 (the cap on an explicit `CCTING_RESOLVE_WORKERS`, the fork's `CODEGRAPH_RESOLVE_WORKERS`, resolver-pool.ts:176), each with its own
  `Store::open_reader`, `StoreContext`, `JsImportResolver` and `ReferenceResolver`. The workers' chunk results are
  merged in chunk order, and every write stays on the caller. `Store::open_reader` holds no read transaction between
  calls, so a reader never pins the WAL and the pool has no reader recycling (fork resolver-pool.ts:387-422). How
  many workers to ask for, with the fork's memory budget, is sync's (`crates/index/src/resolve_pool/`), passed in
  `ParallelResolve.workers`. Two known differences from the fork change only how many threads do the work, never the
  answers (S-187): a pool started part way through a run caps even a count the user gave by what the remaining work
  is worth (`store_driver/parallel_run_persist_sequential.rs:40`; the fork honours an explicit count there,
  resolver-pool.ts:176, and caps only its automatic size, :188), and `workers` 1 runs sequentially (the fork starts a
  1-worker pool for an explicit 1, :176).
- Not here: parsing (kernel, extract lane), the store and sync (store, sync lanes), `module-importers.ts` (it reads and
  rewrites the database during sync: a later feature with a store-side query trait), and the fork's cooperative yield
  (progress is counted in references instead, `driver/resolve_all_with_progress.rs`).

## Public surface (`tessera::resolve`)

| Module | What it exports |
|---|---|
| `context` | `trait ResolutionContext` (20 methods), `MemoryContext` (`add_node`, `add_file`, `add_disk_file`, `record_supertype`, `record_unresolved_supertype`) |
| `types` | `UnresolvedRef`, `ResolvedRef` (`ResolvedRef::new`), `ResolvedBy`, `AlsoTarget`, `ResolutionStats`, `ResolutionResult`, `ImportMapping`, `ReExport`, `is_supertype_target`, `is_inheritance_ref`, `is_importable_kind`, `same_language_family`, `same_ranking_language` (C, C++ and Objective-C rank as one language; fork name-matcher.ts:181-194), `is_case_insensitive_language` (PHP, Pascal, CFML, CFScript, CFQuery, COBOL and VB.NET name things case aside; fork name-matcher.ts:4302), `crosses_code_boundary` |
| `driver` | `ReferenceResolver` (`new`, `with_imports`, `clear_caches`, `resolve_one`, `resolve_all`, `create_edges`, `type_qualified_call_edges`, `unresolved_type_member_edges`), `trait ImportStrategy` (`resolve_via_import`, `admits`, `binds_namespace`) |
| `name_match` | `match_reference` (reference, context, the resolver's `SwiftMemo`, `RustMemo`, `ExactNameMemo` and `GoMemo`, and its `JsImportResolver`), `match_by_exact_name` (with `RustMemo`, `ExactNameMemo` and `GoMemo`), `match_by_file_path` (crate-internal), `match_by_qualified_name` (with `GoMemo`), `match_class_method`, `prefer_call_site_file`, `gate_language_match`, `ts_this_field/` (crate-internal: `ts_this_field_parts`, `match_ts_this_field_call`; the JS-family this-field branch), `is_std_method_name(Language, &str) -> bool` (a standard-library method name of Rust, Swift, Python, Dart, C#, VB.NET, Kotlin, Scala or Ruby; every other language answers false; public so tool-suspects can call it, #8528) |
| `rust` | `RustMemo`; `workspace_crate_map(&dyn resolve_base::context::ResolutionContext) -> Vec<(String, String)>` (the Cargo workspace's crate-name to member-directory pairs, each member keyed by its crate name alone (its `[lib]` name when set, else its package name with `-` as `_`), in discovery order, a later member with the same crate name taking the pair's place, none without a root `Cargo.toml`; manifests are read again on every call; public so tool-suspects can call it, and it does) |
| `module_path` / `workspace_unit` | `module_path(&dyn ResolutionContext, file, language) -> Option<ModulePath>` (spec rule 62: Rust `crate::a::b` from the crate root as the module walk reads it, `#[path]` included; `crate_name` is the crate's name (its `[lib]` name when set, else the package name with `-` as `_`) when the file's crate root is the library root, else `None`; `parent` is the file whose `mod` declaration makes it a module, or, for a path not on disk, the module that would declare it: the first existing `mod.rs`, `<dir>.rs`, `lib.rs` or `main.rs` of the file's folder, one whose `mod` lines name it first, else `<dir>.rs`; Python: the path made dotted below the longest project or local root of `PythonModuleIndex`, `__init__.py` giving the package; `None` for another language or a file no `mod` declaration reaches); `ModulePath { module_path, crate_name, parent }`; `workspace_unit(&dyn ResolutionContext, file) -> Option<String>` (rule 60's workspace unit: the deepest folder holding the file, whatever its language, among the crates of the crate graph the Rust resolver reads (`""` for the root package, which holds every file) and the packages of the JavaScript workspace; `None` when none holds it; from_outside is the caller's). Manifests are read again on every call. For tools' Xiu commands. |
| `import_resolver` | `JsImportResolver` (implements `ImportStrategy`), `ExportWant`, `REEXPORT_MAX_DEPTH`, `is_js_path_import_ref`, `is_cobol_copybook_ref`, `is_stated_default_export` |
| `import_path` | `resolve_import_path`, `python_dotted_name`, `is_external_import`, `is_esm_language` |
| `import_text` | `extract_import_mappings` (ES family, and Python `from X import` and module-level `import`; every other language returns none), `extract_re_exports` (ES family, and Python `from X import` re-exports; every other language returns none) |
| `path_aliases` | `load_project_aliases`, `load_nearest_aliases`, `apply_aliases`, `alias_and_base_url_candidates`, `AliasMap`, `AliasPattern` |
| `workspace_packages` | `load_workspace_packages`, `resolve_workspace_import`, `workspace_targets_of`, `workspace_fingerprint`, `WorkspacePackages`, `PackageEntries`, `WorkspaceImportTargets` |
| `project_config` | `ProjectConfig` (per-run cache of root aliases, nearest aliases, workspace packages, manifest scopes; `is_declared_package`) |
| `cargo_manifest` | `read_cargo_crate_map` (the workspace's crate-name to member-directory pairs), `parse_lib_name` (the `[lib]` `name`, ending at any header), `parse_crate_name` (the `[lib]` name, else the package name with `-` as `_`), `parse_package_name`, `parse_target_paths`, `rust_manifest_dependencies`, `RustTargetPaths`, `ManifestDependency` (`renamed` is true when `package = "..."` renames it), `DependencyKind`: the Cargo manifest readers and Cargo glob matching, moved down from `resolve::rust::cargo` so `module_config` can key the members (fork frameworks/cargo-workspace.ts, name-matcher.ts) |
| `module_config` | `MODULE_CONFIG_METADATA_KEY`, `module_config_snapshot`, `resolved_module_config_snapshot`, `parse_module_config_snapshot`, `changed_module_configs`, `module_config_languages`, `module_config_digest`, `ModuleConfigEntries`, `walk_to_go_module`, `GoModWalkEnd` |
| `strip_comments` | `strip_comments_for_regex`, `blank_string_contents`, `is_regex_start_before`, `CommentLang`; at the crate root, `blank_rust_code` and `is_ident_char` (S-149) |
| `type_parameters` | `gate_type_parameter`, `TypeParameterMemo`, `type_parameters_in_scope` |
| `resurrect_ref` | `resurrect_ref_from_dropped_edge` |
| `python` (resolve-base) | `module_scope` (a Python file read at module scope: bindings, statement starts, member and `__main__` lines), `receiver_binding` (how the code around a dotted reference binds its receiver), `text` (assignment targets, string blanking, bracket depth, identifiers, indent, and the statement-level lines of a `def` or scope: `python_def_statements`, `python_statement_lines`), `python_imports_in_scope`, `python_function_module_alias`, `python_enclosing_functions` (the functions around a reference, innermost first), `python_module_path` and `python_import_module_path` (the dotted module an import names), `is_python_word_char` (the fork's ASCII `\w`); `module_scope` and `text` moved down from `resolve::python` (`receiver_binding` and the six functions after `text` are new) so the import resolver and resolve share one copy (S-209, Orc #15030) |
| `cached_regex` (resolve-base) | `cached_regex(&str) -> Option<Arc<Regex>>`: a per-thread cache of compiled patterns (a segmented LRU of 1024 per thread: 768 probation, 256 protected; a new pattern enters probation, one looked up again moves to protected, so fixed patterns settle there); `ALWAYS_COMPILES_UP_TO` (10,000: the longest name in bytes whose name-built pattern always compiles, so a caller skips compiling it to find out); `resolve` imports it |
| `lru_memo` (resolve-base) | `LruMemo` (`new`, `get`, `insert`; its `remove` is crate-internal): a map from a text key to an answer that evicts the least recently used entry, used by resolve's per-thread memos (`js_code_binds_name`, `js_function_code_through`) and per-run memos (`class_member_lines_shared`, `class_member_type`, `swift_decl_of`, through `RunLruMemo`); a hit stamps the entry and logs the use, and eviction takes the oldest live log line (exact LRU) |
| `object_literal` | `holder_extent`, `is_object_literal_language`, `line_at`, `object_literal_property`, `range_within`, `resolve_object_literal_member` (JavaScript object literals read from a holder's text; fork name-matcher.ts:15391-15560) |
| `source_text` | `is_js_word_char` (the fork's `[\w$]`), `is_plain_identifier`, `rust_byte_column` |
| `swift::module` | `swift_module`, `swift_module_identity`, `swift_module_name`, `ModuleOf` |
| `swift::type_visibility` | `gate_swift_type_target`, `resolve_swift_type_path_call`, `resolve_swift_type_call`, `resolve_swift_qualified_supertype`, `swift_type_qualified_call_edges`, `swift_unresolved_type_member_edges`, `is_swift_type_path_call`, `is_swift_type_call`, `declares_extension`, `swift_extended_conformances`, `SwiftMemo` |
| `swift::call_shape` | `SwiftCallSite` (`read`, `admits`, `nearest`), `read_swift_call`, `SwiftCall`, `SwiftCallKind` |
| `objc` | `ObjcSite` (`read`, `admits`), `objc_call_shape`, `ObjcShape` |
| `store_context` | `StoreContext` (`new`, `take_error`; implements `ResolutionContext` over the store and the root on disk, which `project_root` returns) |
| `store_driver` | `resolve_store_references`, `resolve_store_references_with_progress`, `resolve_store_references_in_files_with_progress`, `resolve_store_references_parallel` (`store`, `root`, `options`, `batch_size`, `progress`: the same `StoreResolution` and store as `resolve_store_references_with_progress`; a gate miss or a pool failure runs sequentially inside it), `ParallelResolve` (`workers`, `chunk`, `min_refs`; `Default` 4 / 500 / 150,000; `workers` is capped at 16, and below 2 the run is sequential), `StoreResolution` (`stats`, `edges`, `duplicate_edges`, `dropped_edges`, `deleted`, `parked`, `counts`) |
| `synthesis` | `synthesize_store` (the cold build's entry, ungated), `refresh_synthesis` (a sync's entry: runs only while `SYNTHESIS_PENDING_KEY` is `"1"`, then sets `"0"`; an error leaves `"1"`), `synthesis_due` and `file_opens_synthesis` (when a sync sets the key), `SYNTHESIS_PENDING_KEY`; `alias_may_name` (`reads`, `defined`: whether a TypeScript/JavaScript/TSX/JSX value's `= ...` signature hands on one of the changed functions, methods, components, constants or variables; `Ok(false)` with none, `Ok(true)` past 64 distinct names without a lookup, a store error returned; fork const-alias-synthesizer.ts:242-254) and `is_jsx_child_candidate` (`node`: a JS-family component, function or class that is a component or whose name opens with an ASCII capital; fork callback-synthesizer.ts:2047-2057), the two predicates for sync's gate to decide whether a sync sets `SYNTHESIS_PENDING_KEY` (fork index.ts:1262; sync's `delta_opens_synthesis` calls them, from `run_sync`); the nine ported passes of `synth_passes` (`test_request`, `jsx`, `sveltekit` load, `pascal_form`, `interface`, `mybatis`, `const_alias`, `sveltekit` page and link; `synthesize_callback_edges`, `SynthPass`, `SynthesisGraph`, `StoreSynthesisGraph`), with the Go pre-passes go-method-contains and go-implements that run before them (`synthesize_callback_edges`'s `PREREQUISITES`), and their helpers |
| `jsonc`, `paths` | `strip_jsonc`, `read_jsonc_file`, `OrderedJson`; `normalize_path`, `join_path`, `dir_of`, `escapes_root`, `lexical_normalize` |

### The `ResolutionContext` trait (what the store lane implements)

Every path but `project_root`'s is project-relative, `/`-separated, with no leading `./`; the root is `""`. Nodes come back in index order.

`get_nodes_in_file`, `get_nodes_by_name`, `shared_nodes_in_file` and `shared_nodes_by_name` (the same nodes, in the same order, as an `Arc<[Node]>`; `StoreContext` remembers the slice, the default copies), `shared_nodes_by_lower_name` (the nodes whose name equals the argument ASCII case aside, in index order, as an `Arc<[Node]>`; fork `getNodesByLowerName`; `StoreContext` remembers it under the lowered name, `MemoryContext` scans its nodes, the default answers no nodes), `get_nodes_by_qualified_name`, `get_node_by_id`, `get_all_files` (sorted), `has_cobol_module` (whether an indexed file holds a COBOL module node; the default, which `MemoryContext` keeps, reads each file's nodes; `StoreContext` reads the file records and, only when one is COBOL, the module nodes by kind; not memoized), `indexed_files_by_stem(member)` (the indexed files whose lowered stem equals the lowered member, in `get_all_files` order; the default groups the files on every call; `StoreContext` keeps the grouping per context when it remembers the file list),
`is_indexed_file`, `read_file` (indexed or not), `read_lines` (its text split into lines as an `Arc<[String]>`; `None` when unreadable), `file_exists` (whether a file exists, indexed or not, `node_modules` too; `StoreContext` answers true first for an
indexed file when it remembers the file list, and on disk also counts a directory, as the fork's `existsSync` does,
index.ts:1017-1019, 1041; `MemoryContext` counts files only; on disk `StoreContext` answers false for a path that
leaves the project root lexically, by `../` past the root or as an absolute path outside it, and does not resolve
symlinks: fork #1631, #935), `is_directory`, `list_directories` (sorted), `get_supertype_nodes` (the targets of a node's resolved
`extends`/`implements` edges, in edge order) and `get_unresolved_supertype_names` (the names of its `extends`/`implements`
references that resolved to nothing, sorted), `supertype_generation` (a number held by one context that changes when
that context's supertype edges or unresolved supertype names are recorded, by `MemoryContext`, or forgotten, by
`StoreContext`, the fork's `supertypeGen`; a resolver may reuse a supertype answer computed under the same number of
the same context, and numbers from different contexts are not comparable; the node set is taken as fixed while a
resolver reads the context, which it borrows, so `MemoryContext::add_node` cannot run meanwhile; the default 0 never
changes, so an answer remembered under it is never invalidated, and a context whose supertype answers change must
override it), and `project_root` (the root as an absolute path on disk, default `None`:
the one answer outside project-relative paths, so a C/C++ compilation database's absolute include directories can be
made project-relative; `MemoryContext` has none). The two supertype reads are read while a batch resolves, so the caller resolves and
records the `extends`/`implements` references first (`resolve_all` puts them first; persisting their edges before the
rest is the caller's).

Import mappings, re-exports, alias maps and workspace packages are NOT on the trait: the resolver reads the files and
keeps those caches itself (`JsImportResolver`, `ProjectConfig`). The fork keeps them on its context.

### How a caller runs it

```rust
let imports = JsImportResolver::new();                       // per run; build a new one after files change
let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
let result = resolver.resolve_all(&refs);                    // prerequisites (imports, extends, implements) first
let edges = resolver.create_edges(&result.resolved);
let type_refs = resolver.type_qualified_call_edges(&result.resolved);
let more = resolver.unresolved_type_member_edges(&result.unresolved); // Swift `Type.member()` with an external member
```

A resolved static call with a single bare type receiver (Swift `Type.member()`, Rust `Type::f()`, Python
`Class.method()`) also gives the caller a `references` edge to the type, so `references Type` and `callers Type`
list the caller. This edge is a deliberate departure from the fork (Orc-Ting #25895).

## Rust resolution

From the resolver's exact guide, the integration text and paragraphs for Rust receivers and shared paths
(2026-11-03).

Rust scope resolution (`resolve-rust-scope`) is implemented: Cargo crate/dependency readers, lexical bindings, scoped
uses, module and re-export walking, prelude and private-item scope, renamed imports, and module-path resolution at 0.9
by import. A bare Rust name reaches a module-level item of a file that a string-literal `include!("…")` names, with the
path taken from the including file's folder, when the `include!` sits in the reference's own inline module. Such an
item counts as that module's, private or not, with no `use`-shadowing check (`is_rust_included_item`). An `include!` inside a comment or a string
literal does not count.
A file the regular module rules don't place, and that exactly one `#[path = "…"] mod name;` loads, belongs to the
module and crate of that declaring file, so module walks, `super::`, `crate::` and private-item visibility see it there
(`resolve-r18-rust-path-claim`, `rust_path_claim.rs`). A file the regular rules place keeps that placement whatever
else loads it (`rust_placed_by_name.rs`), and a file several declarations load (a shared test helper) has no claim
either. `cfg_attr` paths and `#[path]` modules with several cfg alternatives are not followed.

Rust receiver/type-method path resolution (`resolve-rust-receivers`) is implemented and independently reviewed. It adds
Rust-specific typed, self, wrapped, pinned, lending, projected-field, written and chained receiver resolution;
generic/Self and associated/type-path ownership checks; external-type and foreign-impl gates; and memo-aware typed
visibility. A resolved `Type::new()` calls `new` and also references `Type`.

Typed and loop-element readers share one syntax-only wrapper-root predicate while retaining their distinct wrapper
sets, pass limits and leading-`::` behavior. Qualified project/dependency wrappers are not peeled as standard wrappers.

Seven function-local-impl contracts are preserved under S-31 as kernel known difference 11: upstream `2008e2f3` lacks
fork `68449718`. Their exact assertions remain ignored until the kernel subtree pull, with the top-level control
active. No resolver compensation is used.

Rust shared method matching (`resolve-rust-shared`) is implemented and independently reviewed. Rust uses
`match_scoped_call_chain` for `Cls::factory().method`, validating the factory’s declared return type or `self`
marker and resolving its method or a supertype’s at 0.85. Rust does not use Swift’s dotted-chain strategy.

Shared receiver routing (`match_method_call`) is enabled for Swift, Rust and Pascal; TypeScript, JavaScript, TSX, JSX and Python take
their typed-receiver step (`typed_receiver_call`; Python's through `python_receiver_call`, and a Python name holding
`().` through `match_python_factory_chain` alone), the JS family then a dotted call whose receiver holds no `.` and names an object-literal holder the call can see (`match_object_path_member`, fork :25082-25086), then `match_class_method`,
then the receiver-name guesses `match_method_call` also ends with (`receiver_name_guesses`, fork :25106-25546), the JS
family after its
constructor-receiver step (`match_new_receiver_call`, fork `matchNewReceiverCall` :31199-31222: `new C().m` on the
imported class at 0.9, else an ES5 prototype function at 0.8); Objective-C takes its class-message chain `[[X alloc] init]` (`X.alloc().init`) through `match_dotted_call_chain`, then
`objc_receiver_call` for a dotted call (a local, parameter, ivar or property's class decides), and a call it leaves open goes to `match_class_method`, then
`receiver_name_guesses` (fork :32932, :25099-25546); CFML, CFScript, Dart, Lua and Luau take the typed-receiver step,
then `match_class_method`, then the receiver-name guesses (`typed_then_guesses`; Lua and Luau in `match_lua_receiver`,
which also splits a `receiver:method` call), Java, Kotlin and Scala take `match_jvm_receiver_call` ahead of the
receiver step (Kotlin and Scala then `match_class_method`, then the receiver-name guesses, and their answer moves to
the same-owner overload the call's argument count fits, `retarget_self_overload`), PHP takes `php_receiver` (a typed receiver, then the receiver-name guesses, never `match_class_method`), C# takes `csharp_receiver` (the same two steps with C#'s rules, never `match_class_method`), Ruby takes its typed-receiver step, then the receiver-name guesses, and a VB.NET dotted call takes `match_vb_typed_call` before `match_class_method`; fuzzy matching is enabled for Swift, Objective-C, Rust, CFML, CFScript, CFQuery, Lua, Luau and COBOL.
Rust scope and original-source call-shape filters run before exact ranking and fuzzy unique-survivor selection.
Rust’s broad shared standard-method list remains separate from typed-owner tables.

Rust-exclusive decisions run first: `Answer(None)` remains authoritative, `Unread(binding_line)` retains binding
evidence for shared inference, and `NotApplicable` leaves shared routing open. Rust prefers inherent methods in a
mixed inherent/trait pool only when at most one declared Rust type has the name, before function-reference
ambiguity and call-site-file preference.

A Rust scoped-chain retry runs only after ordinary import and visible-name matching both return no candidate. It
invokes only `match_scoped_call_chain` and the language gate; ordinary qualified, exact and fuzzy answers gain no
exemption. The outer Go target-kind, Swift type, generic-parameter and Rust scope gates still apply.

Matcher surface: `match_reference(reference, context, SwiftMemo, RustMemo, ExactNameMemo, GoMemo, JsImportResolver)` and
`match_by_exact_name(reference, context, RustMemo, ExactNameMemo, GoMemo)` and `match_by_qualified_name(reference, context, GoMemo)` read the resolver's memos; `GoMemo` keeps
each Go file's package clause and dot imports until `clear_caches`. `RustMemo` and `GoMemo` are public;
`ReferenceResolver::clear_caches` clears the type-parameter, C++ (templates, usings, bases, macros, includers), C macro-rename, Swift, Rust, exact-name, Go, Pascal and Lua memos (scope evidence,
typed-reference marks and retained receiver chains among them) and each framework's caches, and replaces the name
matcher's `JsImportResolver` with a fresh one, so the project configuration is read again, and gives the resolver a new run id, so the per-run memos below forget what an earlier run remembered. Typed JS calls read the
project configuration once per resolver run through that resolver (fork index.ts:461, :485, :521-524, :3390-3397).
Three memos are per run: `class_member_lines_shared` (4096), `class_member_type` (16384) and `swift_decl_of` (4096).
`resolve_one` enters the resolver's run id (`RunScope`, `driver/run_scope/`), and each memo (a per-thread `RunLruMemo`)
clears itself when asked under a different run id, so no answer is read by a run other than the one that wrote it;
`clear_caches` and `initialize` take a new run id, and outside a run nothing is remembered. Three per-thread memos
outlive a run and are not cleared by `clear_caches`: `js_code_binds_name` (4096) and `js_function_code_through` (64),
used only for the very same lines allocation; and the `holder_block` file index (16 files, `file_blocks`), only on an
exact source match. A changed file never hits.

Rust node/reference columns remain UTF-16 in the graph; readers convert to UTF-8 byte boundaries on original unblanked
lines. Imported target IDs retain deduplicated discovery order, including cache hits.

## Framework resolution

The default registry (`framework_registry_default.rs`) holds fifteen resolvers in the fork's discovery order
(frameworks/index.ts:50, 59, 61, 66, 68, 76, 79, 82, 84, 86-90, 102, 104): Express, Svelte, sveltekit-router (FO-17), vue-router,
Astro, Spring, Go, Rust, aspnet, SwiftUI, UIKit, Vapor, swift-objc-bridge, cics and terraform. cics maps a `cics-transid:XXXX`
call to the COBOL program whose `*TRAN*` data item declares `VALUE 'XXXX'`. terraform resolves a `var.`, `local.`,
`module.`, resource or `provider.` reference to the declaration in its own directory (a `.tfvars` `var.` and a
`provider.` also to the nearest ancestor directory's), and the extractor's `module.M:` bridges across a module boundary
(a local `./` or `../` source, and a cloudposse remote-state `remote-output.`); a Terraform reference it leaves
unresolved never reaches name matching. Express and Go
detect and extract routes; their `resolve` returns nothing. Express's
mount-prefix pass (`postExtract`, express.ts:292-361) is not ported. Go detects on a non-empty root `go.mod` or any
indexed `.go` file. A project that declares `@sveltejs/kit` now reports `sveltekit-router` among its detected framework
names. Framework
candidates come before ordinary import and name competition. Authoritative entry paths and the existing outer gates
(Go target kind, Swift visibility, generic parameters, Rust scope) still apply.

`FrameworkRegistry::detect` selects resolvers from the current context and isolates a failing detector.
`extract_frameworks(file, content, language, detected) -> FrameworkExtractionResult` returns framework nodes and
references, in detection order, for the caller to convert and persist. Extraction uses the frameworks' extraction
languages; resolution uses `resolve_languages` when supplied, including an explicitly empty override.
`ReferenceResolver::new` detects the defaults. `with_frameworks` replaces the registry and detects again.
`initialize` clears the caches and detects again. `clear_caches` alone keeps the detection.

- `frameworks/spring/` (fork java.ts:12-761): detects on a root pom.xml, build.gradle or build.gradle.kts naming
  spring-boot or springframework, or an indexed .java file with @SpringBootApplication, @RestController, @Service or
  @Repository. It extracts routes from @Get/Post/Put/Patch/DeleteMapping and method-level @RequestMapping, with the
  class @RequestMapping prefix (`route:{file}:{line}:{VERB}:{path}`, Java or Kotlin). It extracts config keys from
  application/bootstrap(-profile).yml/yaml/properties as `constant` nodes with the key only, never the value (#383).
  It also extracts @Value and @ConfigurationProperties bindings.
  It resolves:
  - a route's handler to the method the annotation is written on (0.95);
  - a `{prefix}:prefix` binding to the shortest matching key (0.85);
  - a Java/Kotlin dotted `references` key: one match 0.9, several 0.75 (the base file wins);
  - the DI name conventions through `pick_by_name_and_kind`: Service, Repository and Controller 0.85, PascalCase
    entity 0.7, Component/Config 0.8. Java/Kotlin only, never extends or implements.

  ResolutionContext has no by-kind lookup, so config constants are read file by file (.yml/.yaml/.properties).
  Ties may order differently from the fork.
- `frameworks/astro/` (fork astro.ts:16-220, page-component.ts, component-folder.ts): detects on a truthy `astro`
  dependency in the root package.json, or any indexed .astro file.
  It extracts one route per src/pages file (.astro, .ts, .js, .mjs; not `_` segments, not `*.config.*`):
  - id `route:{file}:{route}:1`, with [x] becoming :x and [...x] becoming *x;
  - language Astro for a page, Typescript for an endpoint.

  A page calls its own component; an endpoint references each exported verb.
  It resolves:
  - a page's component (0.95);
  - `Astro`/`Astro.*` and known `astro:*` imports to the referencing node (1.0);
  - PascalCase component names from .astro files: the referencing folder first, else only an unambiguous name (0.8).
- Shared at the crate root: `is_js_space` (`crate::is_js_space`; fork name-matcher.ts's `\s`), used by Spring,
  synthesis, Vue Router, the Dart chain readers and the Dart members readers `accessor_tails` and `is_dart_setter`, the
  Dart local-scope reader (`dart_scope/local_scope/` `is_space`, `gate_dart_local`, `lexer_in_code`), and
  `uses_name_only_as_receiver` and `access_opens_call` (`method_call/is_swift_std_name_kept.rs`) in name_match/.
  `objc_declared_property_types`' `declared_type` matches the same `\s` in its pattern as `[\s\x{FEFF}&&[^\x{85}]]`,
  and so do the C++ readers `cpp/collect_template_header.rs` (`HEADER`, `LAST_NAME`) and `cpp/cpp_usings_in.rs`
  (`USING`).
- Shared in frameworks/: `line_at`, `utf16_width` (Express, Spring), `is_truthy` (Svelte, Astro), and `object_literal/`
  (fork 4fdda779 frameworks/object-literal.ts:20-130): `match_bracket` and `skip_string` (React component reading),
  `skip_js_space` (Spring, synthesis and `read_fields`), `read_fields` and `top_level_objects` (Vue Router).

The resolve tests compose the kernel, frameworks and store inside this lane. Product-wide wiring of framework
extraction is in the sync lane: `extract_one` appends the frameworks detected once per build or sync (`crates/index`).
Only `resolve_step`'s own detection remains separate (docs/lanes/sync.md, "Not ported yet"). The fork's two Markdown import guards are omitted (S-37). Nothing in the pinned
fork produces Markdown-language nodes, so no answer changes. The code-family gate stays. If Markdown support comes
to both products, it brings its guards.

## Internal map

- `types/` plain data and the small predicates that sort kinds (language families, supertype targets).
- `context/` the trait, `MemoryContext` and `file_lines` (a file's lines through the trait).
- `name_match/` fork `name-matcher.ts` core: first the ArkUI attribute (`match_arkui_attribute`, fork :32220-32221,
  :32633-32663): an ArkTS reference named `.x` binds only to the one ArkTS `function` `x` decorated `@Extend`, `@Styles`,
  `@AnimatableExtend` or `@Builder`, at 0.85 exact-match, and with none or several it has no edge and falls through to
  nothing; then qualified name: first a Go reference written through a project import (a dotted `pkg.Member`, or a bare
  name its line writes through a package, `*data.Article`) binds that package's exported, non-method member declared
  directly in its directory, at 0.9 by import (`match_by_qualified_name/match_go_qualified.rs`, fork
  `resolveGoCrossPackageReference`, import-resolver.ts:4182-4243, run ahead of the name matchers as index.ts:2052-2055
  does); a miss goes on to the qualified-name stages unchanged (with Erlang's `f/N` and `m::f/N` matched by arity,
  `match_by_qualified_name/erlang/`, fork :15296-15323), `match_class_method`, exact name with the 500-candidate
  ceiling and the per-language candidate filters (`exact_name_filters/`, fork name-matcher.ts:14501-14687, FO-9: a
  C/C++ call named like a project `#define` keeps functions and methods, a receiver-less JS-family or Go call and a
  bare R call reach no type member, a bare PHP call a function, a PHP call written `$this->m()`, `self::m()`, `static::m()` or `parent::m()` only a method of the calling class, a class it extends or a trait they use, read from source (a call inside a trait keeps any method, and a call not written through `parent::` also keeps a method of a class that extends the calling one); `parent::` excludes the class's own (`php_exact_name_filter`, fork :14573, :14605), a bare Lua/Luau call no table method; a bare Python call no method, and no other file's node when the calling file imports the name from outside the project, nor when it binds the name itself (in the calling function or at module level) unless that node is a pytest fixture in reach; the fixture exemption is for the binding clause only (fork `fitsPythonCallShape` bare branch, :4661-4669, FO-6b; not ported: the receiver-chain branch :4671-4683; `self.`/`cls.` calls get no filter, as in the fork); a bare CFML or CFScript call written in a `.cfc` file with no receiver on its line no method outside its own component and the components it extends (`cfml_exact_name_filter`, fork :14558, :14590); Java, Dart and Scala
  scope in `java_scope/`, `dart_scope/` and `scala_scope/`; the C# and Dart library filters, FO-9b; and an Objective-C struct member's or
  alias's declared type keeps only class, protocol, struct, union, enum and type_alias candidates, its own header's
  first, and is resolved by exact name alone, fork name-matcher.ts:2738-2760, 14584, 14693, index.ts:1697-1698), a single candidate at 0.9, or 0.5 only across language families (`same_language_family`, fork
  name-matcher.ts:14702-14710), kept only when the reference's file can name it (`is_cross_file_reachable`, below), `find_best_match` scoring among several (same-file 0.9, uniquely closest copy 0.8, path proximity 0.7, else 0.4; C, C++ and
  Objective-C rank as one language there, +51 for the reference's own, +50 for a linked one, -80 otherwise, and other
  languages are skipped before scoring when a linked candidate exists; fork name-matcher.ts:31945-31976), the
  language gate; and the shared instance-method machinery, wired for Swift, Rust and Pascal (`match_reference`'s
  `match_receiver`), and for TypeScript, JavaScript, TSX, JSX and Python in their typed-receiver step (the JS family: then `match_object_path_member` for a holder's member; a Python name
  holding `().` takes `match_python_factory_chain`, whose answer ends the receiver step), then
  `match_class_method`, then the receiver-name guesses (`receiver_name_guesses`; the JS family first sends a
  `new C().m` call to `match_new_receiver_call`, whose answer ends the receiver step), and for Objective-C, after its class-message chain (`match_dotted_call_chain`), a dotted call's typed
  receiver (`objc_receiver_call`), then for a call it leaves open `match_class_method` and the receiver-name guesses,
  and for CFML, CFScript, Dart, Lua and Luau in the same three steps (`typed_then_guesses`; Lua's in `match_lua_receiver`),
  and for Java, Kotlin and Scala a call through its receiver's declared type (`match_jvm_receiver_call`), whose decided answer ends the matching
  (Kotlin and Scala then `match_class_method` and the receiver-name guesses, with `retarget_self_overload` on the answer);
  Go takes `go_receiver` (as in step 2); PHP takes `php_receiver`, C# `csharp_receiver`, Ruby its typed-receiver step and the receiver-name guesses, and a VB.NET dotted call `match_vb_typed_call` (as in step 2); every other language
  keeps `match_class_method` until its feature ports its guards, except that a
  TypeScript, JavaScript, TSX or JSX call named `this.<field>.<method>`, `this.#<field>.<method>` or
  `this.<field>[].<method>` takes only `ts_this_field/` after qualified name (fork name-matcher.ts:24448-24459,
  :24961-24974): the field is declared on the caller's own class or the nearest class it extends
  (`ts_field_through_bases`, fork tsFieldThroughBases :30892-30909, at most `TS_BASE_WALK_DEPTH` = 10 classes up;
  `next: Service`, `child = new Service()`, `this.child = new Service()`; a wrapper `this._register(new X())` or an
  injector `inject(X)`/`createInstance(X)` gives its type only when its call ends the statement, the wrapper returns
  its argument and the injector hands back an instance, fork :30371-30477, :30495-30507, else that line is read past,
  `ts_field_declaration`). The field's type is read from the declaring class's file (`ts_field_call`, fork
  tsFieldCall :31012-31068): the file it imports the type from, else for a package import the project file declaring
  that package's module (none: no edge), else the declaring file. The method is that type's own or its nearest
  supertype's, up its `extends` then `implements` (`ts_method_up_chain`, fork tsMethodUpChain :30600-30626, same
  depth; a supertype from a package outside the project is passed over when no project file declares that package's module, :30570-30572), or no edge when the whole
  chain is known and lacks it (`ts_known_type_call`, :30699-30718); a lookup left incomplete takes the method several
  same-named types declare (`ts_declared_method`, :31043-31066), then `resolve_method_on_pinned_type` (:31068). The
  answer is instance-method at 0.85, or no edge. It never falls through to receiver, exact-name or fuzzy matching, so
  the private and element shapes, which the port does not read, have no edge. Any other dotted call in those four languages: on a
  browser host global the file uses only as a receiver, no receiver match (fork :24479); a receiver typed by its
  declaration (`js_receiver_matcher`: `new T`, `inject`/`createInstance`, `x: T`) takes `typed_receiver_call`
  (instance-method 0.9, or no edge for a JS built-in or TS primitive type without the method, :24868-24873, or an
  undeclared capitalized type, :24896); a bracketed type is no evidence; a type the file imports is
  pinned to the file its import resolves to, whose class's method answers first (`tsImportedTypeFile` :21300,
  :24793-24817), a namespace member (`new pino.Logger()`) by its namespace binding; a type imported from a package the
  project's manifest declares, with no project `declare module` for it, has no edge (`tsOutsideTypeDeclaration`
  :30952), and from an undeclared package it takes the namesake's method (S-168, amended); otherwise
  `match_class_method`, then the receiver-name guesses (the driver has already dropped a JS-family `console.`/`Math.`/
  `JSON.` call, a runtime global, an ArkTS `$r`/`$rawfile` and a React hook before any matching: `js/builtins/`,
  `driver/is_js_built_in_or_external`, index.ts:3743-3771), and a no-target still lets exact name run.
  A Python name holding `().` (`Handler().execute`, `make_client().send`) takes `match_python_factory_chain` alone
  (`python/attr_call/`, fork name-matcher.ts:29135-29157, gate :32915-32929), and its answer ends the receiver step.
  The callee is the class it names if capitalised, otherwise a factory typed to return a project class. The method is
  bound at 0.85 (own) or 0.8 (inherited); a call the driver drops as built-in (`Handler().get`), or a callee rebound
  locally, gets no edge. The fork's store-accessor fallback (`get().m`, `getState().m`, :31144-31160) is not ported.
  A Python dotted call whose receiver is one name takes `python_receiver_call` (fork :24588-24656), unless the fork's
  driver built-in filter drops it (index.ts:3780-3818, `python/builtins/`): a built-in type receiver, or a built-in
  method name (`write`, `get`, ...) on a receiver no project class is named after, or one the file binds as a
  module-level collection, unless the receiver is a project module the file imports (`is_python_imported_project_module`,
  index.ts:3698-3719: `ledger.append` after `from pkg import ledger` is a call into the project). A dropped call keeps
  `match_class_method` and takes no receiver-name guess. The fork's way back for it (`matchPythonTypedLocalCall`
  :28892) is not ported, so `backend.write` on a class a package re-exports has no edge, as in the fork (S-172,
  fork-bug row 12). Otherwise,
  in this order:
  (1) a type its declaration in the enclosing function gives (`python_receiver_matcher`: `x = M.objects.create(…)`,
  `x = T(…)` as its own statement, `x: "T"`, `x: T`; :22783-22798) takes `typed_receiver_call`; the quoted form reads
  only what the fork's regex (:22796) reads, so `x: 'pkg.Logger'` gives no type (fork-bug row 13); (2) otherwise, a pytest
  fixture's class for a test parameter (`python/fixtures/`, :24639): its method at 0.9, or no edge for an undeclared
  class (:24896); (3) otherwise, a receiver the file binds only by importing an outside module has no receiver edge
  (:24648); (4) otherwise, a module-level instance of the file (`_svc = SceneService()`, :24653) gives the one method
  its classes share at 0.9; (5) otherwise `match_class_method`, then the receiver-name guesses. A no-target still lets
  exact name run. Another file's writes to a module global count as the fork's do (`python_external_writes`,
  name-matcher.ts:1266-1306): a test file that writes it is a writer; a production file reads only its own spellings
  of the global's module (`python_module_aliases`, fork `pythonModuleAliases` :1198-1212), where a lone
  `<alias>.<name> = T(…)` adds `T`, `None` adds nothing, and any other write makes the type unknown. Not ported:
  the fork's module resolver in the outside-module check (its own
  fallback branch, :4933-4937, is used); and the fork's memos for the attribute-type readers, and its namespace import
  mappings (`:*` keys of `python_import_keys` stand in).
  A Python dotted call whose receiver has a `.` of its own (`self.h.execute`) stays open for `match_class_method`, with
  no receiver-name guess, when the driver's built-in filter drops it (receiver's first segment, index.ts:1774-1777,
  :3780-3818; the same drop covers the `X().get` shape). Otherwise
  `python/attr_call/match_python_attr_call` (fork `matchPythonAttrCall`, :28781-28822, branch :24985-25001) decides: a
  chain rooted at an outside or namespace-imported module has no edge; a chain deeper than `head.attr` stays open; the
  owner class is the innermost class holding the line for `self`/`cls`, the class a capitalized head names, or the
  class the head's local type names. The attribute's type (from the owner's body, its bases, or a factory's return)
  gives the method at 0.85, or 0.8 when inherited or found on the one subclass that has it; a built-in or outside type
  gives no edge; an unknown type, an attribute no class mentions, or a hierarchy with a base the reader cannot find
  leaves the call to `match_class_method`, then the receiver-name guesses. An edge read from other files carries them,
  sorted, as
  `metadata.typeFrom`; nothing in Ting reads it yet. In this typed-receiver lookup, a class a package `__init__.py`
  only re-exports is not found (fork-bug row 15); the import chase does find it (`from pkg import Job` through the
  barrel). `import_text/` reads a `.py` barrel's `from X import` lines as its re-exports (fork
  import-resolver.ts:2635); a Python importer follows them (`import_resolver`: `from .impl import foo`, and
  `from .more import *` filtered by `__all__`).
  `match_reference` refuses an answer that is the caller itself when the call is written on another receiver
  (`BGTaskScheduler.shared.register()` inside `register()`), in every language, Rust's own answers included, except a call whose name is not a plain
  identifier, such as an ArkTS `.x` attribute call, which has no written receiver (fork name-matcher.ts:4325-4326); bare
  and `self.` recursion keep the caller, and in the JS family so does a one-link `this.<field>.m()` whose field the
  caller's class gives the caller's own type (`is_collapsed_self_recursion`, fork name-matcher.ts:4423-4427 and
  :4429-4445, FO-3, S-157):
  - `bare_call_receiver` what a `calls` reference to a plain identifier is written on, as a `WrittenReceiver`: the
    receiver (`"self"` for `this.`, `self.`, `Self.`, `super.` or `super(…).`; `"globalThis.self"` for a JS `self`
    the file uses only as a receiver, `is_js_global_self`; the receiver's last 40 UTF-16 units otherwise) and the
    field links between `this`/`super` and the method; nothing for a bare call; read from the reference's line and the
    7 after it (fork name-matcher.ts:4325-4357).
  - `method_on_type/` `resolve_method_on_type`: methods whose qualified name ends `Type::method`, else the walk through
    the type's supertypes by name, four levels (`supertype_names`: the supertype edges of every type node of the name,
    plus Swift's extended conformances, as the fork's context `getSupertypes`; Scala `object`s (`Module` nodes) count
    as type nodes; answers are memoized in `SwiftMemo` while `supertype_generation` holds); call-site file first. Ruby excepted: a Ruby value gets no walk by name here; its class's ancestry is
    `resolve_method_on_ruby_type`'s (`method_on_type/resolve_method_on_ruby_type.rs`), read through the resolver's `RubyMemo`.
  - `call_chain/` `match_dotted_call_chain`: `Foo().m` on the constructed type, `Foo.make().m` on the factory's declared
    `return_type` (`lookup_callee_return_type`), 0.85; Objective-C and Pascal, when the factory has no recorded return type,
    guess its receiver class `X` (Objective-C: capitalized; Pascal: a name starting `T` or `I`, a constructor or an
    unannotated function) and look the method up on `X` and its supertypes at 0.8 (fork :21029-21042 Objective-C,
    :21052-21053 Pascal). Swift, Objective-C, Java, Kotlin, Scala and Pascal reach it through `match_chain`.
  - `receiver_type/` a receiver's type: from a local or parameter in the enclosing function (`infer_local_receiver_type`,
    the fork's Swift, Rust, JS-family, Python and Objective-C patterns, `js_receiver_matcher`, `python_receiver_matcher`,
    `objc_receiver_matcher`), or a field or property of the class around the call and its supertypes
    (`infer_member_receiver_type`, with type arguments carried down), and type-parameter bounds; and `objc_receiver_call`,
    which Objective-C reaches directly: a local's or member's class decides at 0.9 or, for a class the project does not
    declare, no edge.
  - `method_call/` `match_new_receiver_call` (and `new_receiver_shape`, `new_receiver_class`, `es5_prototype_method`):
    a JS-family `new C().m`, fork :31160-31222; the Java/C# branch (:31204-31206) is not ported.
    `match_method_call` (and `typed_receiver_call`, which the JS family reaches directly) and
    `receiver_name_guesses`, the guess step it ends with and the JS family, Python and Objective-C take after
    `match_class_method`: a typed receiver (0.9, or no edge for a built-in, JS built-in or TS primitive, unbounded or undeclared type; for the JS
    family a type the file imports answers first from the class in the file its import resolves to,
    `method_on_type/resolve_method_on_pinned_type`); then in `receiver_name_guesses` no guess for a call the fork's
    driver drops as built-in (Python's built-in filter; the JS family's built-ins are dropped earlier, by the driver's
    `is_js_built_in_or_external`), a class receiver (0.85, or 0.8 for a method a supertype declares), for a JS-family call no edge when its
    method is a JS runtime one (`JS_BUILTIN_METHODS`) on a receiver other than `this`/`super` or its receiver is a
    namespace import or an outside package's binding (`is_imported_module_receiver`), a receiver written as an outside type (no edge, unless a same-family node of that name
    keeps the call open: any node, or in Rust, C# and Java only a class, struct, union, interface, enum, namespace,
    module, trait or type alias, `keeps_type_receiver_open`; a Java call reaches `match_class_method` instead,
    which has no such gate yet, and C# has the gate in `csharp_receiver_guesses`), a receiver named after a class (0.8), the one method of
    the name (0.7) or the receiver-word score's pick (0.65), with the standard-library-name, test-double, test-suite,
    dispatched-action and self-loop guards; `shares_receiver_word` and its word helpers. The by-name guess's filters
    (`method_name_candidates`, `method_name_strategy`, `receiver_word_guess`): a receiver the JS-family file imports
    drops the calling file's methods; a Vue component's own methods (unless `this.m()` in its file) and, on a receiver
    other than `this`/`super`, a React class component's lifecycle methods drop out; a JS file's own
    `.prototype.m = function` (`js_file_assigns_member`) blocks the lone guess of another file's `m`; a Dart method of an unnamed `extension on X` declared outside the calling file's library drops out
    (`is_foreign_unnamed_dart_extension_member`); a Python attribute chain
    (`self.a.b.go`) takes no lone guess and scores on its last segment, an owner counting only when one of its words
    is that segment's head noun or its joined words are the whole segment. A standard-library name on a receiver that
    does not name its owner keeps its lone guess only for a Swift member of an outside type the project extends whose
    labels fit the call (`is_swift_std_name_kept`, fork :7613-7623). An Objective-C receiver takes the lone guess only
    when it is the sender itself, is named after the owner (`shares_receiver_word`), or its class or property type
    reaches the owner
    (`objc_lone_guess_allowed`, over `objc_receiver_reaches`, fork :25432-25434).
  - `visibility/` `is_lexically_reachable`: a declaration local to a function body is reached only from inside it
    (exact-name and function-ref matching apply it in every language, FO-1, except that a C or C++ function, method,
    type or local variable is always reachable, its nesting being an artifact);
    `is_visible_across_files`: whether another file can name a declaration at all (a minified script's, a test suite's
    from production code, an Objective-C source file's own C types and globals, a Lua or Luau `local` (`is_lua_local`), a `private` one in Kotlin, Java, C#,
    Swift, Scala and PHP are not, and a Go name that is unexported in another directory, or in another package of
    the same directory: `is_go_name_visible`, fork `isGoNameVisible`, name-matcher.ts:4139-4147).
  - `fuzzy/` `match_fuzzy`: after exact name, for Swift, Objective-C, Rust, CFML, CFScript, CFQuery, Lua, Luau and
    COBOL only (`has_fuzzy_match`, name_match/match_reference.rs:63-76), the one callable of the name that passes the
    site filters, at 0.5 (0.3 from another language), when it is visible and lexically reachable. `match_fuzzy` reads
    names ASCII case aside for PHP, Pascal, CFML, CFScript, CFQuery, COBOL and VB.NET and keeps a bare CFML call to
    the methods in scope; of those, `has_fuzzy_match` admits CFML, CFScript, CFQuery and COBOL. A COBOL
    `CALL 'subprog'` whose program is declared `PROGRAM-ID. SUBPROG` gets no edge: exact name is case-sensitive, and
    the fuzzy step that folds case takes only functions, methods and classes (fork name-matcher.ts:32094, :32097),
    while a PROGRAM-ID is a module. Fork behaviour kept to match the fork.
  - JS-family exact-name matching follows the fork's `matchByExactName` (name-matcher.ts:14506-14538):
    - A name the file binds from a package outside the repository takes no exact-name answer, unless it is a
      receiver-less call that a declaration inside one of the file's functions shadows; then only those shadows may
      answer (`is_js_out_of_repo_ref`, `import_scope/`).
    - A bare call to a name the file binds itself keeps no other file's candidate (`is_js_locally_bound`).
    - The winner must be reachable from the calling file (`is_cross_file_reachable`): it cannot be inside a sealed ES
      module, an unexported ES binding, or a `.json` require.
    - A function value bound from an out-of-repo package takes no lone cross-file function-ref answer.

    Not ported: `importBindsOther`, a barrel's re-export source (`reExportSource`) and `dynamicImportSource` for an
    out-of-repo binding, `tsBareTypeName` and the object-path member route. The port also picks from the full pool and
    then keeps only a shadow, where the fork narrows to the shadows first.
- `js/` the JS family's driver helpers: `builtins/` (`is_js_built_in_dropped_call`, `JS_BUILT_INS`, `is_react_hook`;
  fork js-builtins.ts:2-8, index.ts:138-141), `is_import_binding`, `is_js_family`, `is_js_word_char` (the fork's
  `[\w$]`; defined in resolve-base `source_text/`, imported from there by its callers), and `super_calls/` (`match_js_super_call`, `is_js_super_call_site`; fork js-super-calls.ts:21-139).
- `driver/` fork `index.ts` core: the Dart member-read and chain-link answers (`match_dart_member_read`, `match_dart_chain_link`: the typed receiver's member or nothing, before everything below; FO-9d), the
  pre-filter (`has_any_possible_match`, which looks up `existence_name`: an ArkTS `.x` without its dot, fork
  index.ts:1866-1875, a C or C++ `::name` without its leading `::`, :1879-1883, an Erlang reference without its
  arity; for PHP, Pascal, CFML, CFScript, CFQuery, COBOL and VB.NET a name that only matches case aside also passes,
  `has_any_possible_match_ignoring_case`, fork index.ts:1889-1891), `resolve_one` (import answer from 0.9 returns;
  otherwise the import answer and the name match compete, the name match only when `is_visible_across_files` admits its
  target; then the imports gate: an `imports` answer is dropped when its target is the file's own import
  statement or a kind no language imports, a member such as a property, field, method, enum member or parameter, fork
  index.ts:4406-4416, FO-2; then the `#define` gate, `gate_define_target`: a `calls` answer whose target is a
  `#define` constant is dropped in every language (index.ts:4378-4382, FO-9); then the Go target-kind gate, `gate_go_target_kind`, the Go branches of the fork's
  `gateTargetKind`, index.ts:4369-4449, FO-10: a bare call or function value a parameter or local of the function
  around it binds is dropped, a type called through an expression is dropped, a type position takes a type of the
  package Go reads it from (`go_type_position_target`), an `extends`/`implements`, or a `references` from a type
  declaration, written through a qualifier none of the file's imports binds is dropped, and a bare embedding moves to
  the dot-imported package's type (`go_dot_imported_supertype`); the rest of the gates follow in the order under
  "Purpose", last the drop of an import's answer for a name the calling JS/TS function binds itself in scope), the `function_ref` path (`resolve_function_ref`; in Swift a
  bare name reaches a method only through implicit `self`, `swift_implicit_self_methods`, and a same-file pool of
  several methods alone is an overload family that gives nothing, fork name-matcher.ts:1623-1667, FO-3; a Python
  `self.m`/`cls.m` goes to `match_python_member_function_ref`, `python/`, fork name-matcher.ts:296-354, :1529-1531; a Go
  `pkg.Member` resolves as that package's member (`go_package_function_ref`) when the file imports its head; any other is a method value through its receiver (`go_member_function_ref`), ending at the unique-name fallback; a `this.<member>` goes to
  `this_member_fn_ref` alone: the function or method `<scope>::<member>` in its own file at 0.95, none when only a
  supertype declares it, fork `resolveThisMemberFnRef`, index.ts:4163-4201), `resolve_all`
  stats, `create_edges`
  (promotions: `extends` to `implements` for an interface target, `calls` to `instantiates` for a class, Go and Pascal
  `calls` to a type to `references`) and metadata (`confidence`, `resolvedBy`, `refName`, `refKind`, `fnRef`).
- `driver/go/` what the Go target-kind gate reads (fork 4fdda779): the package model (`GoPackages`: the `go.mod`
  modules, found by `nearest_module` through `module_config::walk_to_go_module`, each file's imports and dot imports, an import's project directory, `bare_type_dir` for a type written
  bare), the package a reference is written through (`go_ref_qualification`, `GoQualification`), the two answer
  movers (`go_type_position_target`, `go_dot_imported_supertype`) and `is_go_type_kind` (struct, interface, type
  alias; `promote_edge_kind` reads it too), and `find_go_package_member`, the first exported non-method member of a name
  that a Go import's project package declares directly in its own directory (fork `findGoPackageMember`,
  import-resolver.ts:4211-4241), which `match_go_qualified` and `go_package_function_ref` read. `scope/` is the local scope index (`GoScopes`): a function's parameters
  and its `:=` and `var` locals by block, read from source blanked by its own `blank_go_code` (not `strip_comments`).
  One `GoMemo` on the resolver holds all of it; `clear_caches` empties it. A `GoMemo` also memoises each file's
  `package` clause for `is_go_name_visible` (`GoMemo::package_clause`). Places outside the resolver pass a memo of their own: the framework name
  pick (`frameworks/is_name_pick_eligible`: `FrameworkResolver::resolve` carries no memo, so it reads package
  clauses with a fresh `GoMemo` on each call), the Swift overload retarget (`retarget_swift_overload`; Swift targets never read it) and the Go-types-outside check (`GoTypes::outside`). `syntax/` reads Go type and value text, `types/` the types a package declares, and `value/` the type of a local, a package-level variable or an expression; `is_go_stdlib_dropped_call` is the driver's drop of a standard-library call before any strategy. In `name_match/`: `go_receiver` (the Go receiver step), `method_call/go_typed_receiver_call`, `method_call/go_member_function_ref`, `method_call/match_go_package_value_call`, `method_call/match_go_stdlib_named_local_call` and `receiver_type/infer_go_local_receiver`.
- `driver/pascal/` (fork pascal-scope.ts): the per-run memo (`PascalMemo`), an index of the project's Pascal nodes by
  lowercased name (`pascal_name_index`, built from each file's nodes, not from `shared_nodes_by_lower_name`), a unit's
  files, includes and used units, classes and their hierarchies (supertypes from `declared_supertypes`, memoized by
  `pascal_supertypes`), declared types and routine headers read from the text,
  and on them the parenless matcher (`match_parenless_ref`) and the call gate (`gate_pascal_call`).
- `name_match/lua/` Lua and Luau rules: the receiver step with the `a:b` call split beside the dotted one
  (`match_lua_receiver`), the calls through a Lua library that the by-name guess leaves to the library
  (`is_lua_library_call`), a bare call through a `local` alias or to a Lua global (`match_lua_bare_call`), what a `local`
  declaration is (`is_lua_local`, which visibility reads), and the run's `LuaMemo`, with the file a `require` loads.
- `name_match/jvm_receiver/` a Java, Kotlin or Scala `receiver.method` call through the receiver's declared type
  (`match_jvm_receiver_call`, fork `matchMethodCall`'s JVM branches, name-matcher.ts:24560-24897): the type read from a
  local or parameter, in Java from a field, a chain of fields or a static field's value, in Java and Kotlin from a member
  of the class or its supertypes; the method found on it is an edge at 0.9, and a decided answer without one is no edge.
  A Kotlin or Scala call it leaves open takes `match_class_method`, then the receiver-name guesses; a Kotlin or Scala
  call's answer then moves to the one same-owner overload in the target's file whose arity takes the call's argument
  count, when the target's does not (`name_match/retarget_self_overload`, fork name-matcher.ts:32316, :32391-32442).
- `name_match/csharp_receiver/` a C# member call (`csharp_receiver`, fork `matchMethodCall`'s C# branch,
  name-matcher.ts:24374-25546): a dotted call's declared receiver type first (`typed_receiver_call`), whose decided
  answer ends the step; else `csharp_receiver_guesses`: a class receiver, a `using` alias's type, the outside-type
  gate (`keeps_type_receiver_open`), a keyword type (no edge), a receiver named after a class, then the guess by the
  method's name. No `match_class_method` step. Ruby's receiver step is in `match_receiver`: a local `x = Foo.new`
  types the receiver (`typed_receiver_call`), else the receiver-name guesses, with no `match_class_method` step.
- `paths/`, `jsonc/` path arithmetic that never touches the file system: project-relative `/`-separated paths
  (`normalize_path`, `join_path`, `dir_of`, `escapes_root`), and `lexical_normalize`, the one `.`/`..` collapse on a
  native `&Path` (`..` at a root stays there, a relative path keeps the leading `..` it cannot pop).
  `lexical_root_relative`, `walk_up_steps`, `relative_to_root` and `lexical_path_within_root` all call it. JSONC
  reading with key order kept (`OrderedJson`).
- `path_aliases/` tsconfig and jsconfig `paths` and `baseUrl`, `extends` chains (also through `node_modules`), most
  specific pattern first, an empty capture rejected as tsc does. An `extends` target is probed with `read_file`,
  unguarded, as the fork's `statSync`. A package `extends` is looked for in `node_modules` from the config's
  directory up to the file system root (path-aliases.ts:167-175), and an absolute `extends` is resolved as written
  (:159); both are made root-relative (`../…`). Each target is probed as `base`, then `base.json`, then
  `base/tsconfig.json` (:161, :170). When `base` ends at the root or `..` (an `extends` naming the project root or an
  ancestor, or the package spec `..`), the fork's absolute base has no trailing name, so the middle probe is `.json`
  on the absolute path, made root-relative: root `/a/b` and `extends` `/a/b` probes `../b.json`, not `.json`. With no
  project root, or one that cannot be made absolute, the middle probe is `{base}.json`.
- `workspace_packages/` npm, yarn, bun and pnpm workspaces (globs, negations), ohpm and `file:`/`link:`/`portal:`
  path dependencies, `exports` conditions and `main`-style fields, the member nearest the root winning.
- `module_config/` (fork 4fdda779 src/resolution/index.ts:255-358, :3368-3379): the module-config snapshot sync stores
  under `MODULE_CONFIG_METADATA_KEY` ("module_config_snapshot"). `module_config_snapshot` keys the root `tsconfig.json`,
  `jsconfig.json`, `tsconfig.base.json`, `go.mod`, `Cargo.toml` and the five Clang compilation-database paths
  (`CPP_COMPILE_DB_FILES`: `compile_commands.json` at the root and under `build/`, `cmake-build-debug/`,
  `cmake-build-release/` and `out/`; fork index.ts:256, import-resolver.ts:1718-1724), each "absent" when missing,
  every file `load_project_aliases(ctx, "")` read (the `extends` chain, outside the root too), the `Cargo.toml` of each
  Cargo workspace member `cargo_manifest::read_cargo_crate_map` names (fork index.ts:3381-3388; the fork rereads the
  members only when the tree moved or the previous snapshot has no `Cargo.toml` key; the context has no tree-moved
  signal, so they are reread on every call), and the
  previous snapshot's keys; it is the pre-resolution check and leaves out the nested tsconfig/jsconfig files and
  nested `go.mod` files the previous snapshot does not name (S-203; member manifests are keyed before resolution, as
  the fork keys them).
  `resolved_module_config_snapshot` is the post-resolution stamp (fork src/index.ts:1028-1033, called at :1875): the
  same keys plus every nested `tsconfig.json`/`jsconfig.json` and its `extends` chain the nearest-config walk reads for
  the indexed files' folders (src/resolution/index.ts:1216-1239), and each nested `go.mod` the Go module walk
  (`walk_to_go_module`) finds from the root and from each indexed `.go` file's folder (fork index.ts:791-828), so a
  nested config joins only after resolution has read it. A `go.mod` value is 16 hex of SHA-256 over its module path
  (`""` with no `module` line), so a `go` version or `require` edit moves nothing; a `Cargo.toml` value is 16 hex
  of SHA-256 over `cargo_manifest_fields` (members, package name, target paths, dependencies; fork index.ts:323-329,
  name-matcher.ts:9601; then, when the manifest sets a `[lib]` name, a newline and that name, so the fork bytes stay a prefix and a `[lib]` name edit moves the value), so a version, edition or profile edit moves nothing; a `compile_commands.json` value is 16 hex
  of SHA-256 over the include directories it names, project-relative and joined by newlines (`""` with no project
  root); any other file's is `module_config_digest` (16 hex of SHA-256 over the JS JSON of `[extends, baseUrl,
  paths]`, fork aliasConfigFields path-aliases.ts:252-257); each is "absent" when the file cannot be read
  (`config_file_digest`, fork index.ts:303-329).
  `changed_module_configs` lists the keys whose digest moved (none when there was no snapshot; when the previous
  snapshot has no `Cargo.toml` key it predates them, so `Cargo.toml` and `compile_commands.json` keys are skipped);
  `module_config_languages` maps them to languages (ES-module family, Go, Rust, C/C++). There is no mtime or size
  stamp, since `ResolutionContext` has no stat, so each sync reads the snapshot's configs. The reads are recorded by
  wrapping the context (`RecordingContext`), so the snapshot follows `load_project_aliases`' own reading and never
  copies it.
- `project_config/` the per-run cache and the declared-package rule (a package a manifest above the file declares, a Node
  built-in or a runtime's virtual module never binds to a project file).
- `import_text/` ES import and re-export scanners, hand-written because the regex crate has no look-around, CommonJS
  `require` bindings, and Python `from X import` and module-level `import` mappings, `from X import` re-exports, and
  `__all__` star exports.
- `import_path/` the file an import specifier names: relative (suffixes and index files), emitted extensions
  (`./x.js` to `x.ts`), aliases (nearest config first, then the root's), workspace entries and build output read as its
  source, conventional aliases, own-config bare specifiers (`baseUrl`, catch-all `*`), path spelling; Python module specifiers
  (`resolve_python_module`: relative dots, package beats module, project, local and service roots with their reach, the
  ten stdlib heads; not ported: declared roots, script folders), and `lua_require_file`: the module file a Lua or Luau
  `require` names, by module-path suffix at a `/` boundary (`<path>.lua`, `.luau`, `/init.lua`, `/init.luau`, in that
  order), the file sharing the longest leading path with the requiring file first, passing over the requiring file and
  a match with no file node (fork `resolveLuaRequire`, import-resolver.ts:3847-3886; read through resolve's
  `match_lua_require`).
- `import_resolver/` `JsImportResolver`: `resolve_via_import` in the fork's order. A COBOL `imports` reference is
  answered by `resolve_cobol_copybook` alone: the indexed file whose name, less its extension, is the member
  (case-insensitive; a `.cpy` ranks above a `.cbl`/`.cob`/`.cobol`, which ranks above any other, and a file in the
  importing file's folder gains one point), or nothing; it never falls to the name match. A Java or Kotlin import is
  tried by qualified name first (`resolve_jvm_import`), and a dotted Java or Kotlin reference through an imported type
  resolves in `resolve_java_imported_reference`. A Python reference goes to
  `resolve_python_import` instead: the module's file node (`resolve_python_module_import`), the file of the module a bare
  `import X` or a from-import names (`resolve_python_submodule_import`), then the name's definition through `.py` barrels with
  `find_exported_symbol`. Every other reference takes the fork's order: module file, whole-module link, import loop with
  `find_exported_symbol`, static member, barrel `export { A } from`, re-export chains to depth 8, default exports (the
  file's own statement, then CommonJS `module.exports`, then the component or first exported function/class; fork
  import-resolver.ts:4316-4329), a namespace member through a module `module.exports = require(…)` forwards
  (:4340-4344), local export clauses and CommonJS member assignments. A member read through a default binding
  (ES-module family) looks up what the module exports under that member name; where the default is only the guess at
  the module's first export, that member export wins, and with none (and no static member of the guess) the read
  binds nothing (import-resolver.ts:3433-3438, 3488, 3499). A JS-family file's own bindings come before the
  members that share their name (`module_bindings_first`, :323-327). `export default <name>` binds the file's nodes of that name whose kind is a binding kind, earliest first, with the module's own binding ahead of an object member of the same name (fork import-resolver.ts:253-255). A member read through an imported constant or variable holding an object literal (`d.f()` after `import { d }`) links the literal's member `d::f`, found by containment, after a named class import's member and before the module's export of that name (`resolve_base::object_literal::resolve_object_literal_member`, import-resolver.ts:3458-3469). The fork's alias step (a property naming another binding, :3470-3471) and imported-instance step (:3474-3485) are not ported; such a read goes on to the module's export, then the constant. In a JS/TS file, an import binds to the module's own
  declaration of the name, its export clause, or what it re-exports. A method of an exported object (`d::f`) is the answer
  only when none of those names it (`export const { f } = d`), and is never the default-export guess (fork #2945). A Python importer follows `.py` barrels (`from .impl import foo`;
  `from .more import *` filtered by `__all__`). A dotted Python name whose receiver names an imported module resolves
  to that module's member at 0.85 (`resolve_python_module_member`, fork `resolvePythonModuleMember` :3698-3803:
  `mod.func()` after `import mod` or `from pkg import mod`, `pkg.mod.func()` after `import pkg.mod`), reading the
  imports the receiver means where it is used (`python_imports_in_scope`, :3349-3351); an `import a.b as x` inside the
  calling function decides alone (`python_function_module_alias`). On a miss it stops, where the fork goes on to
  `resolvePythonAbsoluteModule` (:3357) and its generic import loop (not ported).
- `strip_comments/` per-language comment blanking (Python docstrings, Ruby `=begin`, nested Rust blocks, Go raw strings,
  Erlang `%`, the C family) and `blank_string_contents` with the regex-literal heuristic; output keeps its byte length
  and newlines. The fork's UTF-16 offsets become byte offsets here (a blanked multi-byte character is as many spaces as
  it has bytes). At the crate root, `blank_rust_code` blanks a Rust source's comments and literal contents for resolve's
  Rust scope readers, and `is_ident_char` is the byte test for a Rust identifier. Both moved here from resolve so
  that graph can call them too (S-149).
- `type_parameters/` a name an enclosing declaration declares as a type parameter (read from declaration heads: after
  the name, before it, a Go receiver, a C++ `template <...>` head) is that parameter: `resolve_one` returns nothing for
  it. The memo lives on the `ReferenceResolver` (`clear_caches` drops it). The fork's Scala gates come with resolve-jvm.
  The C/C++ declared-type route reads template heads itself (`cpp/`, `CppTemplateMemo`): the eight lines above a
  declaration and its own line up to its UTF-16 column (the kernel's column, cut as the fork's `.slice(0, startColumn)`),
  as the fork's `collectTemplateHeader` (cpp-type-aliases.ts:404-422).
- `resurrect_ref/` the reference behind an edge whose target is going away (from the `refName`/`refKind` stamp).
- `swift/module/`, `swift/builtins/` a file's SwiftPM module (the directory after the last `Sources`/`Tests`, as a c99
  name) and the stdlib method and raw-value-type lists.
- `swift/type_visibility/` (`SwiftTypes`, one rule per file, memo `SwiftMemo` on the resolver): an extension is never a
  type's target; a nested type only where it can be named bare; a qualified name on the type its path names; a static
  call (`Type.member()`) or a type-path call (`A.B.member()`) on the project type's own member, its extensions', or one
  its project supertypes supply (`swift_supertype_chain`, read from the context's supertype edges), never by name
  alone; only declarations in a module the caller sees (own module, imports, `@_exported` re-exports).
  A resolved `Type.member()` gives the caller a `references` edge to the type (`type-qualified-call`). If the call
  fails to resolve because the member is external, `unresolved_type_member_edges` gives it a `swift-external-member` reference instead.
- `swift/labels/` argument labels: a call's labels against a parameter list, the overload the labels of any Swift
  `calls` reference pick, whatever shape the call has; `call_site_text`, a call site's text from its column (UTF-16 units,
  as references store it) over up to a dozen lines. A Swift call moves to the one same-owner method or function whose
  parameter labels fit the call's argument labels, when the target's own list does not fit (`retarget_swift_overload`).
  Its siblings are in its own file, or in another file of the reference's or the target's SwiftPM module that the
  reference can see (an `extension` elsewhere in the module declares members of the same type). A module the
  reference only imports is not searched. A sibling whose parameter list cannot be read is not counted. This is
  narrower than the rule of `swift/type_visibility/` above (own module, imports, `@_exported`).
- `swift/call_shape/` a bare Swift call's site (`SwiftCallSite`): bare, `self.`, `super.` or chained; a member reached
  bare or through self stays in the types around the call and what they inherit (nearest first); a member down a chain
  on a typed property (`var cache: ImageCache!`) is that type's or its supertypes'; a std-named member down a chain needs
  its owner named or a label it declares; a test target or playground is seen only from inside.
- `cpp/` a C or C++ class member's or alias's declared type (fork cpp-supertypes.ts, `isCppDeclaredTypeRef` and the
  declared path of `matchCppDeclaredType`): `is_cpp_declared_type_ref`, `match_cpp_declared_type` and the resolver's
  six memos, `CppTemplateMemo` (template parameters by holder), `CppUsingMemo` (each file's `using`s and the
  project's namespace aliases), `CppBaseMemo` (class bases by class), `CMacroRenameMemo` (macro renames by file),
  `CppIncluderMemo` (who includes a file; an include the import resolver cannot place counts by file path unless it
  names a standard header, as fork src/resolution/index.ts:878-880) and `CppMacroMemo` (the preprocessor walk), all cleared by `clear_caches`.
  Among several declarations, the nearest one above the reference in its own file, else any in its own file, else one in
  a header the file includes; an alias is the definition in a file that includes the alias's own file
  (`declaration_node`, fork `declarationNode` cpp-supertypes.ts:398-415). Not ported (B8), each giving no edge where the
  fork may link: an alias in the middle of a qualified name (`Alias::Inner`, `classFound`) and the namespace a macro
  opens (`macroQualifiedName`). Only plain, possibly qualified, type names (`::`-separated
  `[A-Za-z_]\w*` segments, a leading `::` for the global scope) are looked up: through the holder's scopes with class
  bases (depth 4), a qualified name by its longest spelled prefix then a segment at a time, then the `using`s and
  namespace aliases written before the reference, then the global scope, then (C only) the sole type by qualified
  tail. The name is looked up first as a `#define` certainly in force renames it, then as written; when neither
  finds it, the one type a file including the holder's file defines is linked at 0.7.
  `cpp/receiver/` is a C or C++ call its receiver decides (`match_cpp_receiver_call`, which the driver's `match_name`
  runs ahead of `match_reference`): a C++ `T::T/<arity>` construction (`match_cpp_constructor`, 0.9 by qualified name);
  a chained call `inner().method` in C and C++ (`match_cpp_call_chain`, 0.85); and in C++ only a call on a one-name
  receiver by its declared type (`cpp_typed_receiver_method`) and a bare or `this` call's method of the caller's class
  (`cpp_implicit_receiver`), 0.9 by instance method. A C++ `new T(…)` (`matchCppConstruction`), a `typedef` or `using`
  alias's class (`resolveCppAliasedType`), the arity overload pick, the template specialization pool and the
  translation-unit ranking are not ported.
- `objc/` an Objective-C bare name's site (`ObjcSite`): `[self m]`/`[super m]` stay in the sender's class hierarchy
  (`@interface X : Y`, UIKit/AppKit table), `m()` C call syntax never names a method, and a `.m` file's own C types and
  globals are never another file's. It also reads the class a receiver is declared as when it is an ivar, a synthesized
  ivar or a property of the class around the call and its superclasses (`objc_member_receiver_type`, over
  `objc_file_members` and `objc_class_files`), and whether a receiver's class, or the type its last link's
  `@property` declarations give (`objc_declared_property_types`), reaches a method's owner up its superclasses
  (`objc_receiver_reaches`).
- `store_context/` `StoreContext`: the 20 trait methods over the store (`nodes_by_file`, `nodes_by_name`,
  `nodes_by_qualified_name`, `node_by_id`, `all_files`, `nodes_by_kind` (for `has_cobol_module`), `file_by_path`, `edges_out` for supertypes, `references_from` for
  unresolved supertype names, sorted and deduplicated) and the project root on disk for file reads, which `project_root` answers as `new` was given it; a failed store read
  answers empty and the first error is kept for `take_error`. `nodes_by_name` answers empty for a name outside the known-names set (`known_name`, read once from `Store::distinct_node_names`) without a per-name read. `file_exists` answers true first for an indexed file
  when the file list is remembered (`known_file`), then on disk held lexically to the root (`disk_entry_exists`,
  `lexical_path_within_root`, whose `.`/`..` collapse is `paths::lexical_normalize`), a directory counting; `read_file`, `is_directory` and `list_directories` are unguarded, as the fork's are.
- `store_driver/` `resolve_store_references`: the core of the fork's `resolveAndPersistBatched`: two keyset phases over
  the pending references (prerequisites first), and per batch resolve, one edge write (edges whose ends the store does
  not hold dropped, the first edge winning on the store's unique key), delete the resolved rows, park the failures.
  `resolve_store_references_with_progress` reports the references tried so far in the run, cumulative over both
  phases and strictly rising: from inside a batch at every 100th reference tried below the batch's end
  (`ReferenceResolver::resolve_all_with_progress`), and after each persisted batch;
  `resolve_store_references_in_files_with_progress` does the same for the pending references of a set of files only.
  Both run their phases through `drive_phases`. `resolve_store_references_parallel` reports the same way; inside a
  batch the pool resolves, it reports the run's count plus the batch's references the workers have resolved so far,
  which each worker reports after every slice of at most 64 (`resolver_pool/resolve_chunk.rs`).
  The resolver pool's workers pull chunks from one shared queue, and the driver keeps up to two batches begun on it.
  In the dependents phase the next batch is begun before the current one finishes (fork index.ts:2960-2990), and is discarded and redone if the current one writes an extends or
  implements edge; the pool is left idle at least every 8th batch (`IDLE_EVERY_BATCHES`). The writer folds the WAL
  (`Store::fold_wal`) after every batch except one whose next batch is begun ahead on the live pool and kept.
  `store_driver/parallel_chunks` holds the pure halves of resolving a batch on several workers. `plan_chunks` cuts a
  batch into contiguous chunks of about `max` references: a run of references from one file stays whole when it holds
  `max` or fewer, and a longer run is cut only between references at different sites (from-node, line, column).
  `merge_chunks` joins the chunk results in chunk order, keeping every resolved edge ahead of every type-member edge, as `persist_resolved` writes them.
- `synthesis/`: callback-edge synthesis over the resolved graph (fork 4fdda779 callback-synthesizer.ts). The Go pre-passes
  goMethodContains (:1506, wired :5557) and goImplementsEdges (:1132, wired :5569) run first and stage their edges into
  `StagedSynthesisGraph` (the fork's `SynthesisStage`, db/synthesis-stage.ts:20-41), so the passes after them read them;
  the view hides stored synthesized edges, so a rerun sees what a cold build sees. Nine registry passes follow, in the
  fork's merge order (callback-synthesizer.ts:5352-5439): (1) testRequestEdges (test-request: a Spring MockMvc,
  WebTestClient, RestAssured or RestTemplate test request, or a Laravel or Pest one, onto the route serving its method
  and path; Java, Kotlin, PHP; :5365), (2) jsxEdges (jsx-render), (3) svelteKitEdges (sveltekit-load), (4) pascalEdges
  (pascal-form: each `.pas` unit to its same-path `.dfm` or `.fmx` form, always on; :3659-3688, :5371; `has_synthesis_pattern`
  passes `.dfm` and `.fmx`, :5312), (5) ifaceEdges (interface-impl), (6) mybatisEdges (mybatis-java-xml), (7)
  constAliasEdges (const-alias: a module-level value that hands a function on, calls edges; :5403), (8)
  svelteKitPageEdges (sveltekit-page) and (9) svelteKitLinkEdges (sveltekit-link) (the three svelteKit passes are FO-17);
  the pre-passes' edges sit outside the passes' dedup and mock filter (:5692-5708). ifaceEdges carries the Go half: Go
  defined types are walked, a Go type pairs only into an interface, Go interfaces pair by goMethodKey, and promoted
  methods link after the loop (:1792-1919). The other rows are later features. `synthesize_store` reads the graph through `StoreSynthesisGraph`, then replaces the
  stored synthesized edges and synthesis inputs in one `Store::replace_synthesized_edges` (a read error returns before
  any write). `refresh_synthesis` is the fork's `refreshSynthesis` (resolution/index.ts:3310-3325) with the fork caller's
  `synthesis_pending` gate folded in (src/index.ts:1939, :1949, `runDeferredSynthesis`), and no interval hold (`CODEGRAPH_SYNTH_MIN_INTERVAL_MS` unset is 0; a hold would be the caller's scheduling).
  The fork's gate also sets the key for a sync that adds a component a tag may render, or a function or value a const in an unchanged file names (`const late = fns.join`): it asks `is_jsx_child_candidate` of each changed definition, then `alias_may_name` (fork index.ts:1255-1268); sync's `delta_opens_synthesis` makes the same two calls.
  `file_opens_synthesis` is called before a file's rows go, because the store drops its synthesis-input row with them.
- `test_support/` fixtures for the unit tests (`#[cfg(test)]`).

## Invariants

- Resolution is deterministic: the same graph and files give the same edges. Ties keep the first candidate in index order.
- A wrong edge is worse than a missing one: an ambiguous name above 500 candidates resolves to nothing; a package
  declared by a manifest never binds to a project file of the same name; a cycle or a chain deeper than
  `REEXPORT_MAX_DEPTH` (8) ends the chase.
- Every path is project-relative and `/`-separated. `normalize_path` keeps leading `..` so `escapes_root` mirrors the
  fork's `path.relative` test.
- Nothing reads the file system except through `ResolutionContext` (`StoreContext` is the one implementation that reads
  the disk).
- A re-export scan uses the BARREL file's own language, not the importer's (a Svelte or Vue importer must still read a
  `.ts` barrel).
- A barrel that is neither JS-family nor `.ets` nor `.py` (`.vue`, `.svelte`, ...; an `.ets` barrel is read as TypeScript, a `.py` barrel as Python) is read in the language of the first importer that asks:
  the re-export memo is keyed by the file alone, as the fork's is (index.ts:1260-1277 at 4fdda779); a fork bug kept
  for parity (R-5, S-7 item 3), its correct answer ignored in
  `zut_correct_a_non_script_barrel_is_read_in_each_importers_language`.
- Fork behaviour kept to match the fork: the Pascal `classNamed` memo is keyed `fromFile|simple` and stores a
  depth-cut answer (pascal-scope.ts:1005-1006, :1035).
- Fork behaviour kept to match the fork: the Lua `luaModuleMember` memo is keyed `file\0path` and stores a depth-cut
  answer (name-matcher.ts:2623-2627).
- Fork behaviour kept to match the fork: the Pascal `nestedRoutineInScope` memo is keyed without the call line
  (pascal-scope.ts:362-363, :372).
- `JsImportResolver` and `ProjectConfig` hold per-run caches; one instance serves one context; build a new one when
  files change.
- Source files are one objective at roughly 150 lines of code (the charter as R-10 measures it), one public symbol each, a type's methods one per file; a source
  file has a sibling `_tests.rs`. Lead decision (2026-10-31): the small helpers of the U1/U2 modules that
  `load_workspace_packages_tests`, `create_edges_tests`, `load_project_aliases_tests`, `extract_import_mappings_tests`
  and `extract_re_exports_tests` exercise through their one entry point (`collect_path_deps`, `compile_glob`,
  `expand_workspace_glob`, `read_package_entries`, `read_workspace_globs`, `workspace_glob_matches`,
  `promote_edge_kind`, `load_effective_options`, `read_manifest_scope`, `extract_js_imports`, `find_named_reexports`,
  `find_wildcard_reexports`, `match_es_import`, `parse_import_modifier`) have no sibling of their own; indirect coverage
  stands in. Plain data types have none either, nor has `resolve_store_references_in_files_with_progress` (it needs a real Store; the integration tests in `crates/tessera/tests/resolve` cover it). A few test files cover a group of small source files together
  (`import_resolver/default_export_tests.rs`, `module_refs_tests.rs`, `file_imports_tests.rs`, `import_path/indexed_target_tests.rs`).
- `expect()` outside tests is used only for `Regex::new` of a literal pattern in a `OnceLock` (it cannot fail at run
  time and a panic names the pattern); nothing else in the lane unwraps. Most other literal patterns are compiled
  once in `LazyLock<Result<Regex, regex::Error>>` statics, and the name-built patterns resolve-regex-once moved go
  through `cached_regex` (resolve-base's, imported by its full path `::resolve_base::cached_regex::cached_regex` and called by name), a
  per-thread cache of the escaped per-name patterns (a segmented LRU of 1024 per thread, 768 probation and 256 protected); a
  name-built pattern is compiled only when it could match: a Rust one only when the text holds the name
  (`rust_name_captures`, and `match_rust_as_mut_chain_call` after `CHAIN_HEAD_ONLY` matches), `swift_receiver_matcher` and
  `class_member_type` on the first line that holds the name, `rust_shadowing_local` and `rust_call_shape` with no
  pattern for a name up to `ALWAYS_COMPILES_UP_TO` bytes (a longer name's pattern is compiled to learn whether it compiles). Any site that still compiles per call is
  moved by resolve-regex-once-2 and -3.

## Dependencies and consumers

- Uses: `crate::shared` (`Node`, `NodeKind`, `Edge`, `EdgeKind`, `Language`, `ReferenceKind`, `UnresolvedReference`,
  `is_test_path`), `crate::store` (the reads and writes `StoreContext` and `resolve_store_references` call),
  `crate::source_files`, `crate::resolve_base`, `crate::strip_comments`, crates `regex`, `serde_json` (with
  `preserve_order`).
- Consumers (the server's use is planned): the sync lane and the server call `resolve_store_references` or its `_with_progress` or `_in_files_with_progress` variant (or `ReferenceResolver` over a
  `StoreContext`); `StoreContext`, the store-backed `ResolutionContext`, lives in this lane. Sync's
  `resolve_scoped_step` (`crates/index/src/index/resolve_scoped_step.rs`) makes the calls: with no file list
  (`resolve_step.rs:31`, the cold build's resolution and a sync's sweep) it calls
  `resolve_store_references_parallel` when sync's `parallel_resolve_for` gives a pool size
  (`resolve_scoped_step.rs:74`), else `resolve_store_references_with_progress` (`resolve_scoped_step.rs:93`); with a
  sync's changed files (pass 1, `run_sync.rs:128`) it calls `resolve_store_references_in_files_with_progress`
  (`resolve_scoped_step.rs:85`).

## Fork to Rust mapping (Rust only; there is one port)

| Fork | Rust |
|---|---|
| `src/resolution/types.ts` | `types/`, `context/` |
| `name-matcher.ts` (core) | `name_match/` |
| `index.ts` (core) | `driver/` |
| `path-aliases.ts`, `workspace-packages.ts`, manifest scope of `index.ts` | `path_aliases/`, `workspace_packages/`, `project_config/` |
| `import-resolver.ts` (ES family, Python module paths, `extractPythonReExports` and its `pythonFromImports`, `extractPythonImports`, `pythonStarExports` and `pythonStarAllows`, `pythonPackageBinds`, the Python branch of `resolveModuleImportToFile` and its namespace branch (:3928-3936), the Python module-level export rule, and `resolveLuaRequire` (:3847-3886)) | `import_text/`, `import_path/`, `import_resolver/` |
| `strip-comments.ts`, `type-parameters.ts`, `resurrect-ref.ts` | `strip_comments/`, `type_parameters/`, `resurrect_ref/` |
| `swift-module.ts`, `swift-builtins.ts`, `swift-type-visibility.ts` | `swift/module/`, `swift/builtins/`, `swift/type_visibility/` |
| `name-matcher.ts` Swift: `swiftCallShape` to `isSwiftCallTarget`, `swiftArgumentLabels`/`swiftLabelsFit`/`swiftCallFitsLabels`, `retargetSelfOverload` (Swift branch), `isSwiftStdNameKept` (:7613-7623) | `swift/call_shape/`, `swift/labels/`, `name_match/method_call/` |
| `name-matcher.ts` Objective-C: `objcCallShape`, `objcHierarchyAt`, `isObjcSelfSendTarget`, `objcSupertypesOf`, `OBJC_SYSTEM_SUPERS`, `isObjcFileLocalElsewhere`, `objcMemberReceiverType`, `objcFileMembers`, `objcClassFiles`, `objcReceiverReaches` (:8431-8449), `objcPropertyTypes` (:8452-8462) | `objc/` |
| `name-matcher.ts` Objective-C declared types: `isObjcDeclaredTypeRef`, `OBJC_DECLARED_TYPE_KINDS`, `objcTypeDeclarations`, `C_SOURCE_EXT` | `name_match/exact_name_filters/` |
| `name-matcher.ts` shared instance-method machinery (Swift parts): `resolveMethodOnType` (+ the context's `getSupertypes`) | `name_match/method_on_type/` |
| `name-matcher.ts`: `matchByFilePath` (:63-126, strategy 0 at :32850-32853), `pickClosestFileNode` (:135-155); `index.ts` CFML include step (:1806-1819) and `isCfmlTemplatePath` (:4845-4847) | `name_match/match_by_file_path.rs`, `driver/match_cfml_include.rs` |
| `name-matcher.ts`: `matchDottedCallChain`, `lookupCalleeReturnType`, `CONSTRUCTS_VIA_BARE_CALL` | `name_match/call_chain/` |
| `name-matcher.ts`: `inferLocalReceiverType` (Swift, Rust, JS-family and Python patterns), `normalizeInferredTypeName`, `enclosingScopeStartLine`, `inferMemberReceiverType`, `memberTypeThroughHierarchy`, `classMemberType`, `classMemberLines`, `bindsNameItself`, `classHeadSupertypes`, `headTypeArguments`, `declaredTypeParameters`, `angleArguments`, `typeParameterBound(In)` | `name_match/receiver_type/` |
| `name-matcher.ts`: `matchMethodCall` (dot/colon split, inference block, strategies 1-3), `classStrategyMethod`, `findOwnMethod`, `inheritedClassMethod`, `declaredSupertypes`, `isMethodOwnerKind`, `isUndeclaredTypeName`, `namesExternalType` and its `typesOnly` gate (:25214-25220, `keeps_type_receiver_open`), `isStdMethodName`, `receiverLink`, `receiverNamesOwner`, `sharesReceiverWord`, `namesOwnerType`, `splitCamelCase`, `flatWord`, `isUnnamedTestDouble`, `isForeignReceiverSelfLoop`, the Rust lowercase `module::fn` refusal (:25221-25225), and the browser-host-global refusal (:24479, `name_match/is_browser_host_global.rs`) | `name_match/method_call/` |
| `name-matcher.ts`: `matchNewReceiverCall`, `newReceiverClass`, `NEW_RECEIVER_SHAPE` (:31160-31222) | `name_match/method_call/` |
| `name-matcher.ts`: `matchEnclosingScopeMember` (:14251-14481) and `js-super-calls.ts` `isJsSuperCallSite` (:36-43). In exact-name matching, a `this.`/`self.` call (Java and Scala: a bare call too) binds the caller's own class member, else one its resolved supertypes declare, at 0.9 exact-match; a `super.` call outside TypeScript, TSX, JavaScript and JSX skips the own member and binds only one the supertypes declare (`scope_search_in_scope.rs:34-38`, fork :14401-14404); a TS/JS `super.` call is not bound this way: the driver answers it first (`js::match_js_super_call`). How the call is written (bare, `this`/`self`/`cls`, `super`) is `ReceiverKind` (`receiver_kind.rs`); `ScopeSearch::new` (`scope_search_new.rs`) indexes the candidates by declaring type. The JS `[\w$]` word check is defined once, in resolve-base `source_text/is_js_word_char.rs`, and the callers named after it share it; other hand-written `[\w$]` checks remain elsewhere in resolve (for example `synthesis/jsx/is_id_char.rs`), so `is_js_word_char` is not the only copy. Its callers import it from `resolve_base::source_text`: `bare_call_receiver`, `uses_name_only_as_receiver`, `resolve_base::source_text::is_plain_identifier`, in `exact_name_filters/` (`has_no_receiver_on_line`, `is_receiver_less_at`, `is_js_locally_bound`, `js_name_at`, `js_parameter_binds`), `dart_scope/`, `scala_scope/scala_name_at`, `method_call/`, `enclosing_scope/word_positions` and `literal_holder/` (all under `name_match/`), `synthesis/js_code_binds_name/js_binding_encloses_reference` and `js/super_calls/` | `name_match/enclosing_scope/`, resolve-base `source_text/is_js_word_char.rs`, `js/super_calls/is_js_super_call_site.rs` |
| `name-matcher.ts`: `isLexicallyReachable`, `localDeclarationScope`, `lexicalScopeOf`, `isVisibleAcrossFiles` (all-language, Objective-C, Go and `PRIVATE_IS_FILE_LOCAL` clauses), `isGoNameVisible`, `isTestSuitePath`, `isMinifiedScript`; `index.ts:1940` (the driver's check) | `name_match/visibility/`, `driver/visible_name_match` |
| `name-matcher.ts`: `matchFuzzy` (language-neutral part, Swift and Objective-C filters) | `name_match/fuzzy/` |
| `name-matcher.ts`: `pythonCallShape` (bare), `fitsPythonCallShape` (bare branch), `isPythonNameImportedFromOutside`, `isPythonProjectModule`, `isPythonLocallyBound`, `pythonLocalBinding`, `pythonBoundBelow`, `pythonFromImports` (a second port, for re-exports, is resolve-base `import_text/python_from_imports.rs`), `pythonStatementStarts` | `name_match/exact_name_filters/` |
| `name-matcher.ts`: the `this.` branches of `matchMethodCall` (:24448-24459, :24961-24974), `matchTsThisFieldCall` (same-file calling class, :30821-30853), `tsClassDecl`, `TS_FIELD_PATTERNS_AT`/`tsFieldOnLine`/`tsFieldMatch`, `tsFieldDeclaration` (token branch), `tsFieldThroughBases` (:30892-30909), `tsNamedClass` (:30919-30938), `tsFieldCall`/`tsKnownTypeCall`/`tsTypeDeclaredIn` (a type the declaring class's file declares), `tsMethodUpChain` (own members, then supertypes, :30600-30626), `tsHeadSupertypes` (:30523-30540), `tsNamedType` (:30551-30589, its outside-package branch included), `tsClassMethods`/`tsWrapperReturnsArgument`/`tsInjectsInstance` and the call-ends-statement check (:30371-30507, :30420-30443, :30723-30736), the `resolveMethodOnType` fallback (:31043-31068), `TS_BASE_WALK_DEPTH` (:30488) | `name_match/ts_this_field/` |
| `name-matcher.ts`: `isCollapsedNonRecursion` and the receiver read behind it (:4325-4357, :4423-4427; every language), with the JS family's `isCollapsedSelfRecursion` (:4429-4445) and `isJsGlobalSelf` | `name_match/bare_call_receiver`, `name_match/written_receiver`, `name_match/is_collapsed_self_recursion`, `name_match/is_js_global_self`, `name_match/is_browser_host_global`, `name_match/uses_name_only_as_receiver`, `name_match/match_reference` |
| `name-matcher.ts`: `matchFunctionRef`'s Swift implicit-`self` and overload-family rules (:1623-1667) | `driver/resolve_function_ref`, `driver/swift_implicit_self_methods` |
| `name-matcher.ts`: `matchMemberFunctionRef`'s Python `self`/`cls` branch (:296-307, :349-355), `pythonMembers`, `pythonBases`, `pythonBaseList`, `pythonRefClass` (in-file and import branches, :395-413), `isPythonProperty` | `python/` |
| `name-matcher.ts`: Python module scope (:486-1476, `pythonModuleAliases` and `pythonExternalWrites` included), the outside-module check (:4918-4985) | `python/module_scope/`; its shared scans in resolve-base `python/{module_scope,text,receiver_binding}` (S-209) |
| `import-resolver.ts`: `pythonImportsInScope` (:3349-3351), `resolvePythonModuleMember` (:3698-3803); `index.ts`: the project-module keep (:3698-3719) | resolve-base `python/`, `import_resolver/`; `python/builtins/` |
| `name-matcher.ts`: pytest fixtures (:4690-4789): `isPytestFixture`, `isFixtureInReach`, `pluggedFixtureModules`, `pythonFixtureReturnType`, `isDecoratedFixture` | `python/fixtures/` |
| `name-matcher.ts`: Python attribute calls (:27839-28876): `matchPythonAttrCall` and its attribute-type readers, except `pythonDefStatements` | `python/attr_call/` |
| `name-matcher.ts`: `pythonDefStatements` (:28128-28169) and the body scan it shares with `pythonScopeText` | resolve-base `python/text/` (`python_def_statements`, `python_statement_lines`) |
| `index.ts` `gateTargetKind` (Go branches, :4369-4449); `name-matcher.ts` `goRefQualification`, `isGoUnknownQualified`, `isGoLocallyBound`, `goTypePositionTarget`, `goBareTypeDir`, `goDotImportedSupertype`, `blankGoCode` | `driver/gate_go_target_kind`, `driver/go/` |
| `index.ts` `getSupertypeNodes`/`getUnresolvedSupertypeNames` context reads, `resolveAndPersistBatched` (core) | `store_context/`, `store_driver/` |

**Self-inheritance namesakes (`name_match::other_supertype_named`, fork `otherSupertypeNamed`/`ownerPathOf`, name-matcher.ts at f2b04c92).** Sometimes the language-gated answer of `match_reference` is the caller itself and the reference is an inheritance reference (extends or implements). Then the matcher does not simply drop it; it looks for another declaration with the reference's terminal name, splitting left to right on `::` and then on `.` within the last piece. A candidate must not be the caller, must be a supertype-eligible kind in the caller's language family, and must agree with the written qualifier. The qualifier is read at the reference's UTF-16 column and compared through `owner_path_of`'s package/owner path. Same-file candidates are preferred. For `implements`, protocol, interface and trait kinds are preferred. Only a unique remaining candidate answers, at confidence 0.8 with resolvedBy `qualified-name`; none or several is no answer. This resolves an Objective-C header such as `@interface SDDiskCache : NSObject <SDDiskCache>` to its same-named protocol.

**Swift-Objective-C bridge candidate cache (S-54).** The bridge holds one ordered snapshot of the indexed Objective-C methods and the reverse map built from it. `ResolutionContext` has no stable identity, so the methods are enumerated on every lookup and the map is rebuilt whenever the snapshot differs, as when the context changes. `clear_caches` empties it. The fork instead keeps one `WeakMap` entry per context and builds it once (swift-objc.ts:42-53, 116-141). Answers are the same. A stable context identity opens only if a measurement shows the re-scan costs real time.

**Bridge candidate order.** Bridge candidates are sorted by file path, then line, keeping index order on ties. The fork gives the same order (`getNodesByKind`, queries.ts:1545 `ORDER BY file_path, start_line, id`), so this is not a difference.

Deliberate divergences: path handling is project-relative strings (no `path` module; the one absolute path is `project_root`, read only to
make a compilation database's include directories project-relative); the
pre-filter asks `get_nodes_by_name` instead of holding a name set (the store context behind it holds one and answers an absent name without a store read); Go's export and package check is ported
(`is_go_name_visible`, on the settled target, fork :4251, and in the exact-name candidate pick, fork :14667-14670); Rust's private-item
clause is ported (`is_visible_target_with_rust`, fork :4252-4260; `rust_file_under` follows `#[path]` claims, :4259),
except that its trait-method typed-receiver condition (:4256-4258) is answered by Ting's own typed-mark check; the
other per-language scope rules (`isVisibleAcrossFiles`' Dart, C/C++, R, PHP and Java type-name, C#, Scala, Kotlin private-type, Svelte/Vue and ES-module clauses),
fuzzy matching for languages other than Swift, Objective-C and Rust (`has_fuzzy_match`; `match_fuzzy` already reads PHP,
Pascal, CFML, COBOL and VB.NET names case aside and carries the CFML bare-call filter, but nothing reaches it until the
gate admits those languages; Pascal's parenless names have their own case-insensitive index,
`driver/pascal/pascal_name_index`) and the bridge evidence of the cross-language gate are not in name matching yet; a Go
dotted `function_ref` member resolves as that package's member when the file imports its head (`go_package_function_ref`); any other is a method value through its receiver (`go_member_function_ref`), ending at the unique-name fallback; and a `this.`
member only through `this_member_fn_ref` (one only a supertype declares gives nothing); a Python dotted `function_ref` member resolves only for a
`self.`/`cls.` receiver (`python/`; a dotted call `Class.method` still binds through `match_class_method`, 0.85).
When `Class.method()` resolves to a method of `Class`, the caller also gets a `references` edge to `Class`
(`resolvedBy: type-qualified-call`, 0.8). A dotted module member resolves through the import resolver (`resolve_python_module_member`, above; a bare `import X` links to its module file, S-204), and its typed-receiver branch is not ported; an ambient module declaration and
an imported instance member are not resolved (each is in a later feature); a JS object-literal member of a holder in the calling file is reached through name matching (`match_object_path_member`); a member call two names deep on an imported
constant (`api.call()`) links the literal's member when the constant holds an object literal that declares it, 0.9; otherwise it links the constant, where the fork also tries the literal's alias and the value's type; a call three or more names deep (`store.config.get()`) links nothing unless its root is a namespace import, and a
call on a call result (`useStore.getState().reset`) is left to name matching, as in the fork (`isUnresolvedJsMemberCall`
and `CHAIN_SHAPE`, in `driver/`; the fork's `matchObjectPathCall` for the first is a later feature); `resolve_import_path` answers only for the
ES family. `JsImportResolver` caches by file and language where the fork keys by context. Swift and Objective-C:
the instance-method machinery the fork shares across languages is ported for Swift and Rust (their branches and the
language-neutral rules; every other language's branches of `matchMethodCall`, `resolveMethodOnType`, `inferLocalReceiverType` and
`declaredSupertypes` (apart from the readers of the JS family, PHP and Pascal) come with its feature, and until then those languages keep `match_class_method`, apart from the JS-family `this.` field calls above, the JS family's and Python's typed-receiver step and receiver-name guesses, Objective-C's receiver-name guesses, the
typed-receiver step and receiver-name guesses of CFML, CFScript, Dart, Lua and Luau, `match_jvm_receiver_call` for Java,
Kotlin and Scala, the receiver-name guesses of Kotlin and Scala, `match_method_call` for Pascal, `php_receiver` for PHP, `csharp_receiver` for C#, Ruby's typed-receiver step and receiver-name guesses, `match_vb_typed_call` for VB.NET, and the C and C++ receiver calls (`cpp/receiver/`).
Of the fork's untyped-receiver gates on the lone guess (:25432-25435), the Objective-C, CFML and PHP ones are ported (PHP's adds
`phpReceiverReaches`), not the Ruby one; nor are the fork's C++ namespace rules (its Lua library-call rule is ported).
`isStdMethodName` is ported for Swift, Rust, Python, Dart, C#, VB.NET, Kotlin, Scala and Ruby (`is_std_method_name.rs`:26-36); every other language answers false (the JS family has no list in the fork). The Python
`declaredSupertypes` reader is not ported (the JS family's reads its class head's `extends`, not `implements`, fork
name-matcher.ts:23161-23162), so the inherited arms of strategies 1 and 2 (`class_receiver_strategy`,
`capitalized_receiver_strategy`, through `inherited_class_method`) find no supertype for Python. Not ported either,
in `ts_this_field`: `tsAliasedType` (:30712, a type alias standing for a class), `isMergedAmbientDeclaration`, the
lookup of a same-named calling class in another file (:30867-30880), a `typeof` value type (:31000-31011, the walk
ends there with no edge), element-type inference for indexed field calls (`this.f[].m()`, fork `tsFieldElementType` :30190), and the fork's per-context memos (fork :30317-30326, :30358, :30446-30478), which are not ported: in a cycle of wrapper holders the fork's cached answer can depend on the order of reads.
Fork-bug row 11 is
pinned: Python's sqlite `conn.execute(…)`, its receiver untyped, takes the project's lone `execute` at 0.7, as in the
fork (S-165 (2); the correct answer, no edge, is an ignored test until after parity). Not ported in the JS family's typed-receiver step: array and
indexed-property readings (:24736-24749); the import pin (:24793-24817) is ported for a method declared directly on
the pinned class, not one it inherits (`tsKnownTypeCall`/`tsMethodUpChain` :30699-30718));
`resolveMethodOnType`'s `preferredFqn` (import FQNs) says nothing for Swift and is not ported; the fork's per-context memos of
the receiver readers: the fork's `MEMBER_TYPE_MEMO` and `MEMBER_LINES` are kept as per-run memos (`class_member_type`,
`class_member_lines_shared`); `INFER_SCAN_STATES`, `INHERITED_METHODS`, … change no answer and are not kept; `matchDottedCallChain`'s
Go and Dart branches are not ported (its Objective-C and Pascal branches are, in `call_chain/`, fork :21029-21042 and :21052-21053); the fork's second caller of `matchDartChainLink`, for Dart
factory receivers inside the method-call matcher (name-matcher.ts:21025), is not ported; the Swift site readers keep one per-run memo, `swift_decl_of` (the fork's `SWIFT_DECLS`);
`SWIFT_HIERARCHIES` and `OBJC_SUPERS` are not kept and are re-read per reference; `swiftExtensionOnlyNames` is not
needed (the trait's `get_unresolved_supertype_names` lists every name). The fork refuses a call written on another
receiver that matched its own caller in every language (name-matcher.ts:32275), and so does Ting, with the
fork's JS-only parts (the `this` links, `isJsGlobalSelf`) ported. Known fork-wrong pin: a receiver typed as a project
type that lacks the method falls to the guesses by name (`zit_fork_a_typed_receiver_whose_type_lacks_the_method_falls_to_the_guesses`).
`list_match_end` (`earlier_parameter_ends`, synthesis/js_code_binds_name/list_match_end.rs:117-118) takes an earlier
parameter's `{…}` or `[…]` group end from the `group_ends` tables at any head, without checking that the head is a
`{` or `[`; the fork's PARAM_BRACE and PARAM_BRACKET (name-matcher.ts:14025-14026, in the `param` pattern at :14063)
need the opener, so the port can read a parameter list as binding a name where the fork's pattern finds none. A
fix-forward is owed.

## Validation commands

| Purpose | Command |
|---|---|
| Tests of the lane | `make zone-test-one DIR=crates/<crate>` for each of `strip-comments`, `resolve-base`, `resolve` (a module: `DIR=crates/resolve-base/src/import_path`) |
| Integration tests | `make zone-test-one DIR=crates/tessera/tests/resolve` |
| Type check | `make check` |
| Format only this lane | `make fmt-one DIR=crates/<crate>/src/<folder>` or `DIR=crates/tessera/tests/resolve` (never `make fmt`: it formats the whole workspace) |
| File length | `make lines DIR=crates/<crate>`: source files over roughly 150 lines of code, counted as R-10 counts them |

## Next features, in order

1. `resolve-shared-helpers` (done: strip-comments, type-parameters, resurrect-ref; `override-parameters.ts`'s C# branch
   is ported in `synthesis/interface` (`override_filter`), while its Java, Kotlin and Scala branches are not, so those
   bases keep every overload; `synth-utils.ts` serves only the callback synthesizers and the frameworks and moves to
   `resolve-conformance-and-synthesis`)
2. `resolve-js-ts` (JS parts of name matching, js-builtins, class expressions, jsx-code, alias-binding,
   ambient modules, instance members, the out-of-repo import gate)
3. `resolve-python` (with `matchMemberFunctionRef`'s Python half: its `self`/`cls` part done, FO-6c, and its import branch
   not ported (the matcher takes only `self.` or `cls.`, so an imported class's `C.method` is not matched), and the
   typed-receiver part not ported; the import chase done, its dotted module member included, but for the fork's
   fallback after a member miss), 4. `resolve-go` (target-kind gate done, FO-10; package members and qualified references done; `go-implements` synthesis done; local receivers and method values done; field chains and call chains not ported), 5. `resolve-jvm` (typed receivers and
   chains of Java, Kotlin and Scala ported in part: `match_jvm_receiver_call` lists what is not),
   6. `resolve-c-cpp` (declared types, construction, chain, typed-receiver and implicit-`this` calls done), 7. `resolve-swift-objc` (done; function values and the own-caller gate done too, FO-3), 7a. `resolve-method-matching` (groups `swift-receivers` and
   `visibility-fuzzy` and `rust-shared` done),
   8. `resolve-rust` (done: `resolve-rust-scope`, `resolve-rust-receivers`, `resolve-rust-shared`), 9. `resolve-dart` (done: import-prefix calls, directives, member reads, chain links, typed receivers and receiver-name guesses; the dotted call-chain branch is not ported), 10. `resolve-other-languages` (Pascal (resolve-d3-pascal: the scope rules for parenless names and the Pascal call gate in `driver/pascal`, and the `pascalEdges` row; the dotted call-chain branch is ported too, and so are the typed-receiver arm (resolve-d3-pascal-receivers: a call through its receiver takes `match_method_call`, with a Pascal arm in `declared_supertypes`), `matchPascalSystemCall` and `matchPascalNestedCall`; fuzzy matching is not ported), VB.NET (receiver paths, typed and `With`-block calls, extension methods and namespace reads ported, resolve-d3-vb-receivers; type heads and module members case aside, resolve-d3-case; the VB.NET standard-method list (name-matcher.ts:6723-6724) and the rest of matchMethodCall after an undecided typed call are not ported), Ruby, PHP (resolve-d3-php: the fork's PHP method-call path is ported: the type model read from source (namespace, `use`, extends, traits, facades), `$this->prop` and typed-local receivers, the Eloquent factory local, strategies 1-3 with their PHP rules, and the `$this`/`self`/`parent` scope filter in exact-name matching; `resolvePhpImportedStaticCall`, import-resolver.ts:2802, is not ported, and the PHP type model has no per-resolver memo), CFML (component files and bare component names case aside, resolve-d3-case; dotted and relative component paths, `createObject` and `new` constructed calls, typed receivers and call-scope filtering are ported; the fork's written-path include resolution, `resolveCfmlIncludePath`, is not), Lua (receiver, colon-call, require, alias and local rules ported; fuzzy matching not), COBOL (copybook imports (`COPY`, `EXEC SQL INCLUDE`) and CICS `TRANSID` hops are ported, resolve-d3-cobol), Nix, Erlang (arity matching done, FO-11; the `-behaviour`/`.app` rule is not ported yet), R)
11. `resolve-conformance-and-synthesis` (tier, callback synthesizers, deferred chains), 12. `resolve-frameworks`
   (`resolve-frameworks-registry-swift`, `resolve-frameworks-swift-objc` and `resolve-sveltekit`, FO-17, done; Express and Go route extraction, FO-18, done, their `resolve` and Express's
   `postExtract` not ported yet; Spring and Astro framework resolvers (`resolve-spring-framework`) done; the fork's
   object-literal helpers are in `frameworks/object_literal/` (`resolve-object-literal-matchers-move`); vue-router
   done (`resolve-vue-router`); `resolve-frameworks-rust-cargo`
   next, before items 2 to 10, then `resolve-synthesis-swift-rust`, as the Done test needs; the other frameworks
   later),
13. `resolve-sync` (module-importers and the reopen/retry paths; needs a store trait)

## Doc drift

No SPEC or INTERFACE document covers resolution yet (`docs/SPEC-ting-server.md` does not mention it), so
there is nothing to drift from. When the store lane writes the `ResolutionContext` implementation, its interface
document must follow the trait above (20 methods, project-relative paths except `project_root`).

## Confidence values

The resolver gives each edge a fixed score for the way it bound that edge, the same as the fork's for each method
and case (server spec, rule 51). The score ranks edges from those bound by an import, a qualified name or a known
type down to those bound by a name alone. It is not a probability and is not calibrated: 0.9 does not mean nine in
ten such edges are right. A Rust-only case with no fork line takes the value of the fork's nearest case. A
multi-segment Rust type path has no value of its own: the shared steps answer it.

Paths: `rb/` = crates/resolve-base/src/import_resolver, `r/` = crates/resolve/src. Fork (pin 4fdda779, src/resolution): IR = import-resolver.ts, NM = name-matcher.ts, IX = index.ts, `fw/` = frameworks/. IM = InstanceMethod, QN = QualifiedName, EM = ExactMatch, FR = FunctionRef. All rows are **match** unless marked.

| # | Value | Method | Case | Rust file:line | Fork file:line |
|---|---|---|---|---|---|
| 1 | 0.9 | Import | JS/TS whole-module or namespace import, to the module file | rb/resolve_via_import.rs:21,67 | IR:3959 (via :3380-3395) |
| 2 | 0.9 | Import | named class import, member reached through it | rb/resolve_via_import.rs:116 | IR:3454 |
| 3 | 0.9 | Import | named import's exported symbol | rb/resolve_via_import.rs:124 | IR:3505 |
| 4 | 0.9 | Import | barrel re-export, through its source module | rb/resolve_via_import.rs:155 | IR:3528 |
| 5 | 0.92 | Import | C/C++ quoted include, same-directory header | rb/resolve_c_include.rs:11,35 | IR:3223 |
| 6 | 0.9 | Import | C/C++ include found through the include dirs | rb/resolve_c_include.rs:13,39 | IR:3234 |
| 7 | 0.9 | Import | COBOL copybook | rb/resolve_cobol_copybook.rs:9,36 | IR:3257 |
| 8 | 0.9 | Import | Python named import's exported symbol | rb/resolve_python_import.rs:68 | IR:3505 |
| 9 | 0.9 | Import | Python absolute dotted module, to its file | rb/resolve_python_module_import.rs:17,42 | IR:3985 |
| 10 | 0.85 | Import | Python module member (`mod.func`) | rb/resolve_python_module_member.rs:42 | IR:3720 (also :3792, :3799) |
| 11 | 0.9 | Import | Python submodule import, to its file | rb/resolve_python_submodule_import.rs:55 | IR:3953 |
| 12 | 0.9 | Import | module import, to its file | rb/resolve_module_import_to_file.rs:49 | IR:3959 |
| 13 | 0.95 | Import | JVM import, the declaration by FQN | rb/jvm/resolve_jvm_import.rs:31 | IR:2694 |
| 14 | 0.9 | Import | JVM import, to the file | rb/jvm/resolve_jvm_import.rs:51 | IR:2681 |
| 15 | 0.9 | Import | Java/Kotlin imported reference | rb/jvm/resolve_java_imported_reference.rs:47 | IR:4142, 4151, 4169 |
| 16 | 0.9 | Import | Rust `crate::`/`self::`/`super::` path | r/driver/via_rust_path.rs:24 | IR:4003 |
| 17 | 0.9 | Import | Lua `require`, to the module file | r/driver/match_lua_require.rs:26 | IR:3882 |
| 18 | 0.9 | Import | Go `pkg.Member` through an import | r/name_match/match_by_qualified_name/match_go_qualified.rs:27 | IR:4235 |
| 19 | 0.9 | Import | Dart import/export/part URI, to the file | r/name_match/dart_scope/decide_dart_reference.rs:36 | IR:3198 |
| 20 | 0.9 | Import | Dart prefixed call | r/name_match/dart_scope/members/match_dart_prefixed_call.rs:39 | NM:5280 |
| 21 | 0.9 | Import | Lua local alias target | r/name_match/lua/lua_alias_target.rs:25 | NM:2531 |
| 22 | 0.9 | Import | Rust `use`-bound name | r/rust/scope/match_rust_use_bound_name.rs:134 | NM:11051, 11078 |
| 23 | 0.9 / 0.8 | QN | CFML dotted component path. Rule: `best >= 2 ? 0.9 : 0.8`, where Rust scores in half segments (:84-86), so it equals the fork's `bestScore >= 1` | r/driver/cfml_component_path.rs:50 | IX:4066 |
| 24 | 0.95 | FilePath | CFML relative component path | r/driver/cfml_component_path.rs:81 | IX:4019 |
| 25 | 0.9 | IM | CFML `new X().m()` | r/driver/match_cfml_constructed_call.rs:54 | IX:4087 |
| 26 | 0.9 | FR | scoped member function value, same file or the only one | r/driver/resolve_function_ref.rs:66 | NM:1586 |
| 27 | 0.9 | FR | Go `pkg.Func` value | r/driver/resolve_function_ref.rs:87 | NM:300,305 (`result` default) |
| 28 | 0.95 / 0.9 | FR | bare function value. Rule: one same-file candidate gives 0.95, else 0.9 | r/driver/resolve_function_ref.rs:174 | NM:1675 |
| 29 | 0.8 | FR | bare function value, lone cross-file guess | r/driver/resolve_function_ref.rs:186 | NM:1695 |
| 30 | 0.95 | FR | `this.name` value, a member of the enclosing type | r/driver/resolve_function_ref/this_member_fn_ref.rs:57 | IX:4201 |
| 31 | 0.9 | FR | Python member function value | r/python/match_python_member_function_ref.rs:38 | NM:349-351, 363 |
| 32 | 0.9 | FR (passed in) | Go member function value on an asserted, declared or unique receiver type | r/name_match/method_call/go_member_function_ref.rs:36, 52, 61 | NM:335, 343, 347 |
| 33 | 0.8 | FR | Go member function value by unique name | r/name_match/method_call/go_member_function_ref.rs:81 | NM:381, 390 |
| 34 | 0.95 | EM | Pascal nested routine in scope | r/driver/pascal/nested_routine_in_scope.rs:10,36 | pascal-scope.ts:381 |
| 35 | 0.9 | IM | Pascal member of the enclosing class | r/driver/pascal/declaration_in_scope.rs:13,38 | pascal-scope.ts:497 |
| 36 | 0.9 | EM | Pascal own declaration | r/driver/pascal/declaration_in_scope.rs:13,40 | pascal-scope.ts:501 |
| 37 | 0.85 | Import | Pascal declaration from a used unit | r/driver/pascal/declaration_in_scope.rs:15,46 | pascal-scope.ts:506 |
| 38 | 0.9 | Import or IM | Pascal dotted path member (a unit gives Import) | r/driver/pascal/member_through_path.rs:10,30 | pascal-scope.ts:523 |
| 39 | 0.9 | IM | Go type-asserted call | r/driver/go/match_go_asserted_call.rs:34 | NM:26068 |
| 40 | 0.9 | IM | Go method on a range element | r/driver/go/value/go_method_on_element.rs:52 | NM:26985 |
| 41 | 0.9 | IM | Go package value call | r/name_match/method_call/match_go_package_value_call.rs:60 | NM:26304 |
| 42 | 0.9 | IM | Go typed receiver: asserted type; declared type | r/name_match/method_call/go_typed_receiver_call.rs:50; :57 | NM:24777; 24748 |
| 43 | 0.85 | IM | Go field chain call | r/name_match/method_call/go_field_chain_call.rs:130 | NM:29287 |
| 44 | 0.85 | IM | Go dotted call chain on a return type | r/name_match/call_chain/match_go_dotted_call_chain.rs:40 | NM:20972 |
| 45 | 0.9 / 0.8 / 0.7 | passed in | Go stdlib-named local: typed value; one method in the pool; one non-std method | r/name_match/method_call/match_go_stdlib_named_local_call.rs:33, 56, 61 | NM:26242, 26249, 26252 |
| 46 | 0.95 | FilePath | exact file path | r/name_match/match_by_file_path.rs:34 | NM:91 |
| 47 | 0.85 | FilePath | closest of several files | r/name_match/match_by_file_path.rs:41 | NM:110 |
| 48 | 0.7 | FilePath | the only file | r/name_match/match_by_file_path.rs:44 | NM:120 |
| 49 | 0.95 | QN | exact qualified name, only hit | r/name_match/match_by_qualified_name.rs:84 | NM:15275 |
| 50 | 0.95 | QN | exact qualified name, call site's own file among several | r/name_match/match_by_qualified_name.rs:89 | NM:15290 |
| 51 | 0.85 | QN | suffix match at a scope boundary | r/name_match/match_by_qualified_name.rs:120 | NM:15344 |
| 52 | 0.85 | QN | Erlang qualified name, one arity | r/name_match/match_by_qualified_name/erlang/match_erlang_qualified.rs:37 | NM:15318 |
| 53 | 0.95 | EM | Erlang local arity | r/name_match/match_by_qualified_name/erlang/match_erlang_arity.rs:49 | NM:32744 |
| 54 | 0.9 | EM | Erlang chosen arity | r/name_match/match_by_qualified_name/erlang/match_erlang_arity.rs:56 | NM:32752 |
| 55 | 0.8 | EM | Erlang single candidate | r/name_match/match_by_qualified_name/erlang/match_erlang_arity.rs:65 | NM:32760 |
| 56 | 0.7 / 0.4 | EM | Erlang. Rule: near gives 0.7, else 0.4 | r/name_match/match_by_qualified_name/erlang/match_erlang_arity.rs:69 | NM:32768 |
| 57 | 0.9 | EM | exact name, enclosing-class member short-cut (Java, Scala, Python, JS/TS) | r/name_match/match_by_exact_name.rs:74 | NM:14728 |
| 58 | 0.9 / 0.5 | EM | exact name. Rule: 0.5 across language families, else 0.9 | r/name_match/match_by_exact_name.rs:152,154 | NM:14709 |
| 59 | 0.9 | EM | exact name among several: unique or decisive | r/name_match/exact_name_confidence.rs:28 | NM:14764 |
| 60 | 0.8 | EM | exact name: the closest copy | r/name_match/exact_name_confidence.rs:32 | NM:14765 |
| 61 | 0.7 / 0.4 | EM | exact name. Rule: proximity >= 30 gives 0.7, else 0.4 | r/name_match/exact_name_confidence.rs:34,36 | NM:14766 |
| 62 | 0.5 / 0.3 | Fuzzy | in the language family / across families | r/name_match/fuzzy/match_fuzzy.rs:110,112 | NM:32209 |
| 63 | 0.85 | EM | ArkUI attribute | r/name_match/match_arkui_attribute.rs:42 | NM:32660 |
| 64 | 0.8 | QN | other supertype named | r/name_match/other_supertype_named.rs:74 | NM:32344 |
| 65 | 0.85 | QN | class receiver: the class's own method, or a PHP facade's | r/name_match/method_call/class_receiver_strategy.rs:69 | NM:25161, 25166 |
| 66 | 0.8 | QN | class receiver: inherited class method | r/name_match/method_call/class_receiver_strategy.rs:87 | NM:25172 |
| 67 | 0.8 | IM | capitalized receiver | r/name_match/method_call/capitalized_receiver_strategy.rs:62 | NM:25285 |
| 68 | 0.7 / 0.65 | IM | method-name guess: the only candidate / a receiver-word guess | r/name_match/method_call/method_name_strategy.rs:64 / :71 | NM:25441 / 25535 |
| 69 | 0.85 | QN | `Receiver.method` through a class named `Receiver` (every language but Rust and Swift) | r/name_match/match_class_method.rs:58 | NM:25161 |
| 70 | 0.8 | IM | ES5 prototype method | r/name_match/method_call/es5_prototype_method.rs:51 | NM:31220 |
| 71 | 0.9 | IM | `new X().m()` receiver | r/name_match/method_call/match_new_receiver_call.rs:36 | NM:31209 |
| 72 | 0.9 | IM | typed receiver (declared local or member) | r/name_match/method_call/typed_receiver_call.rs:137 | NM:24817, 25066 |
| 73 | 0.9 | IM | Objective-C receiver | r/name_match/method_call/objc_receiver_call.rs:31 | NM:24839 |
| 74 | 0.9 | IM | PHP `$this->prop` call | r/name_match/php/php_this_property_call.rs:34, 36 | NM:24436, 24442 |
| 75 | 0.9 | IM | PHP typed receiver | r/name_match/php/php_typed_receiver.rs:43, 50 | NM:24827, 24839 |
| 76 | 0.9 | IM | Python receiver: typed local or pytest fixture-typed parameter; module-global instance | r/name_match/receiver_type/python_receiver_call.rs:51; :65 | NM:24588, 24639 (type read), 24839 (value); 24655 |
| 77 | 0.9 | IM | JVM receiver's declared type | r/name_match/jvm_receiver/match_jvm_receiver_call.rs:24,83 | NM:25066 |
| 78 | 0.9 | IM | Java static field call | r/name_match/jvm_receiver/match_java_static_field_call.rs:25, 65, 70, 118 | NM:21712-21785 (:21734) |
| 79 | 0.9 | IM | Rust shared receiver: Pin wrapper; inferred type | r/name_match/method_call/rust_shared_receiver_call.rs:53; :81 | NM:29544; 24839 |
| 80 | 0.85 | IM | dotted chain on a constructor or declared return type | r/name_match/call_chain/match_dotted_call_chain.rs:51 | NM:21004, 21057 |
| 81 | 0.8 | IM | dotted chain, guessed receiver class (ObjC, Pascal) | r/name_match/call_chain/match_dotted_call_chain.rs:17,80 | NM:21041, 21053 |
| 82 | 0.85 | IM | Rust scoped chain (`T::new().m`) | r/name_match/call_chain/match_scoped_call_chain.rs:32 | NM:20931 |
| 83 | 0.85 | QN / IM | Dart chain link: static member / instance member | r/name_match/dart_scope/chain_type/match_dart_chain_link.rs:15,49 / :54 | NM:5402 / 5405 |
| 84 | 0.9 | IM | Dart member read (getter) | r/name_match/dart_scope/members/match_dart_member_read.rs:61 | NM:6391 |
| 85 | 0.85 | IM | member on an object-path holder | r/name_match/literal_holder/match_object_path_member.rs:14,57 | NM:16113 |
| 86 | 0.85 | IM | object-literal binding: local / target | r/name_match/literal_holder/resolve_object_literal_binding.rs:18 | NM:15618, 15624 |
| 87 | 0.85 | IM | TS this-field call | r/name_match/ts_this_field/ts_field_call.rs:14, 55, 58, 69 | NM:31041, 31053, 31066, 31068 |
| 88 | 0.9 | IM | JS `super` call | r/js/super_calls/match_js_super_call.rs:32 | js-super-calls.ts:59 |
| 89 | 0.85 / 0.8 | IM | Python method on a class. Rule: own 0.85, inherited 0.8 | r/python/attr_call/python_method_on_class.rs:22 | NM:28511 |
| 90 | 0.8 | IM | Python subclass method | r/python/attr_call/python_subclass_method.rs:31 | NM:28533 |
| 91 | 0.9 | QN | C++ constructor | r/cpp/receiver/match_cpp_constructor.rs:170 | cpp-constructor.ts:138 |
| 92 | 0.9 | IM | C++ typed receiver / implicit `this` | r/cpp/receiver/match_cpp_receiver_call.rs:55 | NM:18488, 18742 |
| 93 | 0.85 | IM | C/C++ call chain | r/cpp/receiver/match_cpp_call_chain.rs:68 | NM:20881 |
| 94 | 0.9 | QN | C/C++ declared type found by lookup | r/cpp/match_cpp_declared_type.rs:55 | cpp-supertypes.ts:185 |
| 95 | 0.7 | EM | C/C++ declared type: sole C type of the tail, or an includer's type | r/cpp/match_cpp_declared_type.rs:56, 61 | cpp-supertypes.ts:186 |
| 96 | 0.85 | IM | Rust trait-provided method | r/rust/calls/rust_provided_method.rs:44 | NM:13311 |
| 97 | 0.9 | IM | Rust method of the traits a value implements | r/rust/calls/rust_traits_method_call.rs:44 | NM:13420 |
| 98 | 0.85 | IM | Rust outside type, project trait impl | r/rust/calls/rust_outside_type_call.rs:111 | NM:13463, 13469, 13475 (folded into one pick) |
| 99 | 0.9 | IM | Rust typed value: own method; wrapper's method | r/rust/calls/rust_typed_method_call.rs:79; r/rust/calls/rust_wrapper_method.rs:59 | NM:13511; 13528 |
| 100 | 0.9 | IM | Rust alias's inherent method; specialised inherent method; trait impl by first argument | r/rust/calls/rust_named_type_call.rs:70, 109; r/rust/calls/rust_trait_impl_call.rs:48 | NM:13548, 13564, 13590 |
| 101 | 0.85 | IM | Rust alias impl fallback | r/rust/calls/rust_type_method_fallback.rs:25 | NM:13598 |
| 102 | 0.9 | IM | Rust Pin pointee call | r/rust/receivers/rust_lent_call.rs:103 | NM:29544 |
| 103 | 0.85 | IM | Rust derived trait method | r/rust/calls/rust_derived_trait_method.rs:56 | NM:29663 |
| 104 | 0.9 | QN | Rust `self.m()` (including through a wrapper) | r/rust/receivers/match_rust_self_call.rs:89 | NM:29400, 29409 |
| 105 | 0.9 / 0.8 | QN | Rust `Self::m` path. Rule: same file 0.9, else 0.8 | r/rust/paths/match_rust_self_path.rs:51, 58 | NM:11794 |
| 106 | 0.7 | IM | Rust outside-trait `use` alias, one impl (the shared method-name step) | r/name_match/method_call/method_name_strategy.rs:64 | NM:25441 |
| 107 | 0.65 | IM | Rust outside-trait `use` alias, receiver-word guess | r/name_match/method_call/method_name_strategy.rs:71 | NM:25535 |
| 108 | 0.9 | QN | Swift type path call | r/swift/type_visibility/resolve_swift_type_path_call.rs:105 | swift-type-visibility.ts:646 |
| 109 | 0.9 | QN | Swift qualified supertype | r/swift/type_visibility/resolve_swift_qualified_supertype.rs:27 | swift-type-visibility.ts:664 |
| 110 | 0.9 | QN | Swift type call | r/swift/type_visibility/resolve_swift_type_call.rs:137 | swift-type-visibility.ts:1183 |
| 111 | 0.8 | metadata `swift-external-member` | Swift unresolved type-member edge | r/swift/type_visibility/swift_unresolved_type_member_edges.rs:70 | swift-type-visibility.ts:1368 |
| 112 | 0.85 / 0.7 | IM | VB.NET extension method / loose extension | r/vbnet/call/vb_extension_for.rs:50 / :56 | vbnet-receivers.ts:1338 / 1342 |
| 113 | 0.85 | QN | VB.NET typed call on a shared member; indexed member read through (`read_through` default) | r/vbnet/call/match_vb_typed_call.rs:65; :68 then r/vbnet/read_through.rs:32 | vbnet-receivers.ts:1371; 1375, 1583 |
| 114 | 0.9 | IM | VB.NET call on a value: own method / indexed (a `references` edge) | r/vbnet/call/vb_call_on_value.rs:25 / :31 | vbnet-receivers.ts:1400 / 1404 |
| 115 | 0.9 | IM | VB.NET member read: head; read through a value or "Color Color" | r/vbnet/match_vb_member_read.rs:100; :124, 142 | vbnet-receivers.ts:1751; 1741 |
| 116 | 0.85 / 0.9 | QN | VB.NET member read. Rule: a method 0.85, else 0.9 | r/vbnet/match_vb_member_read.rs:116 | vbnet-receivers.ts:1762 |
| 117 | 0.85 / 0.9 / 0.9 | QN | VB.NET read through a type name: method; read through; named through another type | r/vbnet/match_vb_member_read.rs:145, 150, 152 | vbnet-receivers.ts:1795, 1802, 1803 |
| 118 | 1.0 / 0.8 | Framework | Astro: framework-provided / component | r/frameworks/astro/resolve_astro.rs:24,40 / :27,52 | fw/astro.ts:63,74 / :95 |
| 119 | 0.95 | Framework | Astro page component | r/frameworks/astro/resolve_page_component.rs:10,26 | fw/page-component.ts:43 |
| 120 | 0.85 | Framework | CICS transaction id | r/frameworks/cics/cics_framework.rs:45 | fw/cics.ts:88 |
| 121 | 0.8, 0.8, 0.7; 0.95 / 0.6 | Framework | Rust framework: handler, service, model; workspace crate / not | r/frameworks/rust/resolve_rust.rs:21, 22, 24; :41 | fw/rust.ts:41, 54, 67; :85 |
| 122 | 0.95; 0.85; 0.9 / 0.75 | Framework | Spring: handler; config prefix; config key (rule: one candidate 0.9, else 0.75) | r/frameworks/spring/resolve_spring.rs:14; resolve_config_prefix.rs:18; resolve_config_key.rs:39 | fw/java.ts:67; 88; 119, 133 |
| 123 | 0.85 ×3, 0.7, 0.8 | Framework | Spring conventions: Service, Repository, Controller; entity; Component/Config | r/frameworks/spring/resolve_spring_convention.rs:38-42 | fw/java.ts:153, 166, 179, 192, 205 |
| 124 | 0.9; 1.0 | Framework | Svelte `$lib/` alias; `$app/` and `$env/` modules | r/frameworks/svelte/resolve_svelte_lib_alias.rs:13,26; resolve_sveltekit_module.rs:22,31 | fw/svelte.ts:119; 132 |
| 125 | 0.95 | Framework | SvelteKit navigation | r/frameworks/sveltekit_router/resolve_sveltekit_navigation.rs:53 | fw/sveltekit-router.ts:175 |
| 126 | 0.85, 0.85, 0.7 | Framework | SwiftUI | r/frameworks/swift/resolve_swiftui.rs:30, 50, 61 | fw/swift.ts:53, 66, 79 |
| 127 | 0.85, 0.8, 0.85, 0.8 | Framework | UIKit | r/frameworks/swift/resolve_uikit.rs:25, 31, 43, 49 | fw/swift.ts:122, 135, 148, 161 |
| 128 | 0.9, 0.85, 0.75, 0.8 | Framework | Vapor | r/frameworks/swift/resolve_vapor.rs:27, 35, 47, 58 | fw/swift.ts:213, 223, 236, 249 |
| 129 | 0.6 | Framework | Swift↔ObjC bridge, both directions | r/frameworks/swift_objc/resolve_swift_call_to_objc.rs:20; resolve_objc_call_to_swift.rs:29 | fw/swift-objc.ts:198; 239 |
| 130 | 0.95; 0.9 ×2; 0.9; 0.95 | Framework | Terraform: same directory; ancestor (two cases); remote output; scoped module | r/frameworks/terraform/resolve_terraform.rs:20; :25, 32; resolve_remote_output.rs:60; resolve_scoped_module_ref.rs:54 | fw/terraform.ts:79; 90, 102; 184; 202, 210 |
| 131 | 0.95 | Framework | vue-router: layout, component; navigation | r/frameworks/vue_router/resolve_vue_router.rs:24, 29; resolve_vue_navigation.rs:42 | fw/vue-router.ts:485, 497; 520, 550 |
| 132 | rule | — | a framework answer at >= 0.9 returns at once | r/driver/framework_candidates.rs:25 | IX:1990 |
| 133 | rule | — | an import answer at >= 0.9 returns at once | r/driver/resolve_framework_or_ordinary.rs:58 | IX:2055 |
| 134 | rule | — | between candidates the higher wins; of two equal ones the first stays | r/driver/higher_confidence.rs:11 | IX:2004, 2075, 2139 |
| 135 | rule | — | each `also_targets` edge carries the resolution's confidence; the edge metadata records it | r/driver/create_edges.rs:10; r/driver/edge_metadata.rs:18 | IX:2219 |
| 136 | 0.85 ×3, 0.7, 0.8 | Framework | ASP.NET conventions: Controller; Service or I-prefixed; Repository; model; ViewModel or Dto | r/frameworks/aspnet/resolve_aspnet.rs:32-36 | fw/csharp.ts:80, 93, 106, 119, 132 |
| 137 | 0.9 | Import | Razor `@using` name | r/driver/razor/resolve_razor_using.rs:34 | IX:3950 |
| 138 | 0.9 | IM | C# `using` alias receiver | r/name_match/csharp_receiver/csharp_receiver_guesses.rs:48 | NM:25208 |
| 139 | 0.8 | metadata `type-qualified-call` | A resolved call with a single bare type receiver adds a `references` edge from caller to type (`Heuristic`). Swift skips type aliases and private types in other files. Rust skips `Self`, `self`, `crate` and `super`. | r/type_reference_edge.rs:12-21 | No fork equivalent (Orc-Ting #25895) |
