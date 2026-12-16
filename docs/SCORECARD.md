# Scorecards

Two scorecards, kept apart. One is for parity with CodeGraph, the other for correct answers.
They are published side by side and never added together or averaged.

## The commit

- The correct-answers scorecard below was run at `4ebb4ff4f9acf3cb37551437068d1f5d321697cb`: `ccting 0.1.0
  (4ebb4ff4f9ac)`, a release build from that tree, scored with that tree's own scorer.
- Done was judged at `75eaba55f1e920a1fe8d4da2f7adbee12282325b`, and release v0.1.0 was cut at `d42683bd`. The
  scorecard published with that release is `docs/SCORECARD.md` at `d42683bd`. What has changed since is listed below.
- The fork is CodeGraph 1.6.2-sm.12, commit `4fdda779`: Codedaptive's own fork of CodeGraph, not the upstream
  release. Upstream CodeGraph 1.6.7 is measured under Processes at scale.
- The labels are in `crates/tessera/tests/parity/scorecard/labels/`. They came in commit `33bb22f867` (2026-12-03),
  committed on their own, before either tool was run on the set. They were written blind, by someone who had seen no
  answer from either tool for these repos. Label corrections: none.

## Parity

Parity is the count over the core answers (where a name is defined, what calls it, what it calls, what a
change reaches) on mootx01-ce at commit `4e076e80`. It was measured at Ting commit `4ebb4ff4`, the commit of the
correct-answers scorecard below:

| Answers compared | Different | Known difference | Better | Reported, not judged |
|---|---|---|---|---|
| 68 | 0 | 3 | 0 | 25 |

Answers reported and not judged are those whose output text is not compared. Of the core answers, 64 of 64
matched. The count is unchanged from `7a685228`, where the v0.1.0 scorecard
took it: the three resolution fixes below change none of these answers.

## Speed

A cold index of mootx01-ce at commit `4e076e80` (2,852 files) by the release builds with default settings, two runs
each, Ting and the fork run back to back on the same clone on one Apple Silicon Mac. Measured at Ting commit
`7a685228`:

| | First run | Second run | Total | Peak memory |
|---|---|---|---|---|
| Ting | 35.1 s | 32.5 s | 67.6 s | 1.89 GB, 1.75 GB |
| CodeGraph (the fork) | 57.2 s | 70.3 s | 127.4 s | 2.49 GB, 2.28 GB |

## Processes at scale

80 sessions on mootx01-ce at commit `4e076e80` (3,639 tracked files), each asking one explore question and waiting
for the full answer ("Found 59 symbols across 8 files" on all three), one side at a time, one run per side, on one
Apple M5 Max (18 cores, 128 GiB, macOS 27.3). Ting 0.2.0 at `2520c263` over HTTP; the fork (CodeGraph 1.6.2-sm.12,
`4fdda779`); upstream CodeGraph 1.6.7 (`1dd70eb2`), both through `serve --mcp` per session:

| | Ting 0.2.0 | CodeGraph fork 1.6.2-sm.12 | upstream CodeGraph 1.6.7 |
|---|---|---|---|
| Node processes, most at once | 0 | 160 (2 per session) | 240 (3 per session) |
| Processes holding the index | 1 server | 1 daemon | 1 daemon |
| Total memory, peak | 4.1 GB | 16.1 GB | 17.3 GB |
| Total memory, 60 s after the last answer | 3.5 GB | 11.4 GB | 15.4 GB |
| Cold index build | 15.3 s | 25.6 s | 13.7 s (`init`) |
| Run start to full answer, median | 59.1 s | 38.7 s | 18.2 s (includes `init`) |

What these numbers do not show:

- **No side gives each session its own index.** On all three the index is held by one process; what grows with the
  sessions is the Node processes the fork and upstream start for each one.
- **Ting answers many concurrent questions more slowly once the index is built.** Its first full answer came 15.3 s
  after its build ended and its last 51.0 s after; the fork answered all 80 within 5-11 s of its build ending. Ting
  claims no answer-speed lead at this scale, and the cause is being fixed.
- **Ting 0.2.0 answered "No relevant code found" from a half-built index** to 64 of the 80 sessions in the first
  1.4 s, instead of saying the index was still building. That is a bug; the table above counts only
  full answers. After this run, `explore` misses from an unfinished index lead with that state on the first line (CHANGELOG 1.0.0). The 80-session run has not been repeated, so the 64-of-80 count is a 0.2.0 measurement.
- **Upstream built its index faster on this repository** (13.7 s against 15.3 s), in one run each.
- **The machine was not quiet:** other builds and a memory server ran throughout, and the fork and upstream started
  with the one-minute load at 9.06 and 6.13. One run per side, so these are not medians.

**Upstream CodeGraph 1.6.7 on a small repository.** A cold index of sharkdp/fd at v10.5.2 (`b2a287b3`; 30 files, 715
nodes), 10 runs each, alternating, on the same Mac, medians:

| | Ting 0.2.0 | upstream CodeGraph 1.6.7 |
|---|---|---|
| Wall time | 0.33 s | 0.585 s |
| CPU, user + system | 0.31 s | 0.90 s |
| Peak memory, all processes (ps every 50 ms) | 98 MB | 295 MB |
| Files / nodes / edges | 30 / 715 / 2,401 | 30 / 715 / 2,316 |

Both finish in well under a second, so process start-up is a large share of each time. The 80-session figures come
from the parity harness's driver and memory sampler (`crates/tessera/tests/parity/tool/many_sessions.mjs`,
`rss_sampler.mjs`), measured 2026-12-10.

## Correct answers

Measured against 12 labelled example repos covering four kinds of hard case: ambiguous names, dynamic dispatch,
generated code, and incomplete repos (a missing dependency, a file that does not parse, a sparse folder with no
base). The correct-answers number has no pass mark.

In short: Ting finds 76 of 78 definitions, 88 of 110 callers, 60 of 77 callees and 161 of 225 reach entries; the
fork finds 75, 81, 54 and 144. Ting names the expected completeness reason in 56 of 56 cases, the fork in 0.
Ting is right where the fork is wrong on 32 labelled edges, and wrong where the fork is right on 3; the other 56
rows where the fork is wrong are the completeness reasons it does not name (the 56 of 56 above).

## What changed since the v0.1.0 scorecard

- **The scorer.** A reach answer used to leave out every definition of the queried name. It now keeps another
  definition of that name when the answer shows an edge from it, and the one asked about only when it calls itself. On both tools that
  finds 12 reach entries the labels list (Ting reach 139 to 151, the fork 132 to 144) and counts 5 that the labels
  do not list as wrong. The labels did not change.
- **Resolution.** Three fixes: Swift overloads, TypeScript functions passed as values, and Rust `include!`. They
  move 17 answers from wrong on both tools to right for Ting only (callers 85 to 88, callees 57 to 60, reach 151
  to 161). No fork answer changed.
- **Three new misses.** Now that `checksum`'s reach in the generated Rust example follows the whole chain, it also
  lists the trait declarations `visit_ping`, `visit_data` and `visit_close` (`src/generated/schema.rs:57-61`), as the
  reach of `encode` and `to_u8` already did. They are the member-to-implementation question in the table below. The
  fork is right there only because it misses the whole of `checksum`'s reach.

## Where each wrong answer went

Every one of the 161 edges both tools get wrong is listed below the tables. Each is kept as a known limit with its
cause, or open in the part of Ting that owns it.

| Kind of case | Rows | Where it went |
|---|---|---|
| ambiguous names, dynamic dispatch, generated code, missing ObjC dependency | 135 | resolution: 70 known limits (22 untyped receivers, 46 with no node to bind to, such as a runtime protobuf class or an absent dependency, 1 closure parameter, 1 function passed through a parameter); 22 are type or constant references counted as callees; 43 turn on how the labels treat member-to-implementation (35), instantiation (6) and ObjC protocol (2) edges. The last two groups are open on a design question |
| a file that does not parse (`inventory/stock.py`) | 11 | 10 are a known limit: tree-sitter-python's error recovery folds the unclosed `[` at `stock.py:30` into `low_stock`, so `reorder_list` and `find_item` are never definitions (the fork's parser gives the same tree). 1 (`MARKUP`) is a reference counted as a callee, with the 22 above |
| a sparse folder with no base | 15 | edges into files the sparse folder does not hold. An index covers only the paths its folder holds (the server spec), so these cannot be found; every such answer names the not-indexed reason |

### Correct answers at 4ebb4ff4f9ac

| Kind | Answer | Ting recall | Ting precision | Ting line differs | Fork recall | Fork precision | Fork line differs |
|---|---|---|---|---|---|---|---|
| ambiguous | def | 28/28 (100%) | 28/28 (100%) | 0 | 28/28 (100%) | 28/28 (100%) | 0 |
| ambiguous | callers | 32/32 (100%) | 32/32 (100%) | 1 | 31/32 (97%) | 31/31 (100%) | 1 |
| ambiguous | callees | 26/30 (87%) | 26/36 (72%) | 1 | 25/30 (83%) | 25/36 (69%) | 1 |
| ambiguous | reach | 40/40 (100%) | 40/40 (100%) | 1 | 39/40 (98%) | 39/39 (100%) | 1 |
| dynamic | def | 24/24 (100%) | 24/24 (100%) | 0 | 23/24 (96%) | 23/23 (100%) | 0 |
| dynamic | callers | 25/28 (89%) | 25/32 (78%) | 0 | 21/28 (75%) | 21/28 (75%) | 0 |
| dynamic | callees | 17/28 (61%) | 17/30 (57%) | 3 | 14/28 (50%) | 14/27 (52%) | 2 |
| dynamic | reach | 46/62 (74%) | 46/51 (90%) | 0 | 39/62 (63%) | 39/44 (89%) | 0 |
| generated | def | 15/15 (100%) | 15/15 (100%) | 0 | 15/15 (100%) | 15/15 (100%) | 0 |
| generated | callers | 22/25 (88%) | 22/22 (100%) | 0 | 20/25 (80%) | 20/20 (100%) | 0 |
| generated | callees | 13/14 (93%) | 13/25 (52%) | 0 | 11/14 (79%) | 11/23 (48%) | 0 |
| generated | reach | 52/71 (73%) | 52/61 (85%) | 0 | 43/71 (61%) | 43/49 (88%) | 0 |
| incomplete | def | 9/11 (82%) | 9/9 (100%) | 0 | 9/11 (82%) | 9/9 (100%) | 0 |
| incomplete | callers | 9/25 (36%) | 9/9 (100%) | 0 | 9/25 (36%) | 9/9 (100%) | 0 |
| incomplete | callees | 4/5 (80%) | 4/7 (57%) | 0 | 4/5 (80%) | 4/7 (57%) | 0 |
| incomplete | reach | 23/52 (44%) | 23/23 (100%) | 0 | 23/52 (44%) | 23/23 (100%) | 0 |
| all | def | 76/78 (97%) | 76/76 (100%) | 0 | 75/78 (96%) | 75/75 (100%) | 0 |
| all | callers | 88/110 (80%) | 88/95 (93%) | 1 | 81/110 (74%) | 81/88 (92%) | 1 |
| all | callees | 60/77 (78%) | 60/98 (61%) | 4 | 54/77 (70%) | 54/93 (58%) | 3 |
| all | reach | 161/225 (72%) | 161/175 (92%) | 1 | 144/225 (64%) | 144/155 (93%) | 1 |

| Band | Name only | Ting right | Ting wrong | Fork right | Fork wrong |
|---|---|---|---|---|---|
| high | no | 241 | 23 | 227 | 23 |
| high | yes | 28 | 0 | 15 | 0 |
| mid | no | 6 | 0 | 6 | 0 |
| low | no | 6 | 0 | 8 | 1 |
| low | yes | 20 | 0 | 15 | 0 |
| weak | no | 3 | 0 | 3 | 0 |
| none | no | 5 | 36 | 5 | 33 |

The confidence score is a ranking of how an edge was bound, not a probability (the server spec).
Recall per band is not counted: a missed edge has no band.
Expected completeness reasons named: Ting 56/56, fork 0/56.

#### Ting misses against the fork's

##### Ting wrong where the fork is right (3)
- generated-rust reach/checksum: wrong visit_close src/generated/schema.rs:61
- generated-rust reach/checksum: wrong visit_data src/generated/schema.rs:59
- generated-rust reach/checksum: wrong visit_ping src/generated/schema.rs:57

##### Both wrong: reason not named (0)
None.

##### Both wrong: edges (161)
- ambiguous-python callees/normalize: wrong ALIASES logtool/filters.py:2
- ambiguous-python callees/parse: missing __init__ logtool/filters.py:11
- ambiguous-python callees/parse: wrong Filter logtool/filters.py:10
- ambiguous-python callees/parse: wrong LINE logtool/readers/text.py:4
- ambiguous-python callees/render: missing __init__ logtool/summary.py:12
- ambiguous-python callees/render: wrong Summary logtool/summary.py:11
- ambiguous-swift callees/describe: missing describe Sources/Notifier/Message.swift:17
- ambiguous-typescript callees/format: wrong Row src/csv.ts:1
- ambiguous-typescript callees/load: missing read src/main.ts:7
- ambiguous-typescript callees/load: wrong Reader src/source.ts:5
- ambiguous-typescript callees/load: wrong Row src/csv.ts:1
- ambiguous-typescript callees/lowStock: wrong Row src/csv.ts:1
- ambiguous-typescript callees/parse: wrong Inventory src/json.ts:3
- ambiguous-typescript callees/parse: wrong Row src/csv.ts:1
- dynamic-javascript callees/body: missing render src/nodes.js:8
- dynamic-javascript callees/body: wrong body src/nodes.js:74
- dynamic-javascript callees/close: wrong close src/nodes.js:64
- dynamic-javascript callees/open: wrong open src/nodes.js:60
- dynamic-javascript callees/output: missing render src/nodes.js:8
- dynamic-javascript callees/output: missing toText src/nodes.js:24
- dynamic-javascript callees/render: wrong render src/nodes.js:35
- dynamic-javascript callers/body: wrong body src/nodes.js:16
- dynamic-javascript callers/close: wrong close src/nodes.js:20
- dynamic-javascript callers/open: wrong open src/nodes.js:12
- dynamic-javascript callers/render: missing body src/nodes.js:16
- dynamic-javascript callers/render: missing output src/main.js:10
- dynamic-javascript callers/render: wrong render src/nodes.js:8
- dynamic-javascript callers/toText: missing output src/main.js:10
- dynamic-javascript reach/body: missing output src/main.js:10
- dynamic-javascript reach/body: missing run src/main.js:15
- dynamic-javascript reach/close: missing body src/nodes.js:16
- dynamic-javascript reach/close: missing output src/main.js:10
- dynamic-javascript reach/close: missing run src/main.js:15
- dynamic-javascript reach/close: wrong close src/nodes.js:20
- dynamic-javascript reach/escape: missing body src/nodes.js:16
- dynamic-javascript reach/escape: missing output src/main.js:10
- dynamic-javascript reach/escape: missing run src/main.js:15
- dynamic-javascript reach/open: missing body src/nodes.js:16
- dynamic-javascript reach/open: missing output src/main.js:10
- dynamic-javascript reach/open: missing run src/main.js:15
- dynamic-javascript reach/open: wrong open src/nodes.js:12
- dynamic-javascript reach/render: missing body src/nodes.js:16
- dynamic-javascript reach/render: missing output src/main.js:10
- dynamic-javascript reach/render: missing run src/main.js:15
- dynamic-javascript reach/toText: missing output src/main.js:10
- dynamic-javascript reach/toText: missing run src/main.js:15
- dynamic-objc callees/runWithRecords:: missing reportJob:didFinishWithPath: main.m:10
- dynamic-objc callees/runWithRecords:: missing reportJob:didSkipRecords: main.m:14
- dynamic-rust callees/deliver: missing format src/channel/email.rs:20
- dynamic-rust callees/deliver: missing send src/channel/email.rs:12
- dynamic-rust callees/deliver: missing send src/channel/sms.rs:12
- dynamic-rust callees/deliver: wrong Channel src/channel/mod.rs:7
- dynamic-rust callees/format: wrong format src/channel/email.rs:20
- dynamic-rust callees/name: wrong name src/channel/email.rs:8
- dynamic-rust callees/name: wrong name src/channel/mod.rs:20
- dynamic-rust callees/name: wrong name src/channel/sms.rs:8
- dynamic-rust callees/preview: missing format src/channel/email.rs:20
- dynamic-rust callees/preview: missing name src/channel/email.rs:8
- dynamic-rust callees/preview: missing name src/channel/sms.rs:8
- dynamic-rust callees/send: wrong LIMIT src/channel/sms.rs:3
- dynamic-rust callees/send: wrong send src/channel/email.rs:12
- dynamic-rust callees/send: wrong send src/channel/mod.rs:24
- dynamic-rust callees/send: wrong send src/channel/sms.rs:12
- dynamic-rust callers/format: wrong format src/channel/mod.rs:12
- dynamic-rust callers/name: wrong name src/channel/mod.rs:8
- dynamic-rust callers/send: wrong send src/channel/mod.rs:10
- dynamic-rust reach/format: wrong format src/channel/mod.rs:12
- dynamic-rust reach/name: wrong name src/channel/mod.rs:8
- dynamic-rust reach/send: wrong send src/channel/mod.rs:10
- generated-python callers/OrderLookup: missing fetch_order order_client.py:13
- generated-python callers/OrderReply: missing PlaceOrder order_service.py:16
- generated-python callers/OrderRequest: missing place_order order_client.py:8
- generated-python reach/OrderLookup: missing GetOrder orders_pb2_grpc.py:74
- generated-python reach/OrderLookup: missing __init__ orders_pb2_grpc.py:10
- generated-python reach/OrderLookup: missing add_OrderServiceServicer_to_server orders_pb2_grpc.py:36
- generated-python reach/OrderLookup: missing fetch_order order_client.py:13
- generated-python reach/OrderLookup: missing run order_client.py:23
- generated-python reach/OrderLookup: missing serve order_service.py:37
- generated-python reach/OrderReply: missing GetOrder orders_pb2_grpc.py:74
- generated-python reach/OrderReply: missing PlaceOrder order_service.py:16
- generated-python reach/OrderReply: missing PlaceOrder orders_pb2_grpc.py:57
- generated-python reach/OrderReply: missing __init__ orders_pb2_grpc.py:10
- generated-python reach/OrderReply: missing add_OrderServiceServicer_to_server orders_pb2_grpc.py:36
- generated-python reach/OrderReply: missing serve order_service.py:37
- generated-python reach/OrderRequest: missing PlaceOrder orders_pb2_grpc.py:57
- generated-python reach/OrderRequest: missing __init__ orders_pb2_grpc.py:10
- generated-python reach/OrderRequest: missing add_OrderServiceServicer_to_server orders_pb2_grpc.py:36
- generated-python reach/OrderRequest: missing place_order order_client.py:8
- generated-python reach/OrderRequest: missing quote_and_place order_client.py:17
- generated-python reach/OrderRequest: missing run order_client.py:23
- generated-python reach/OrderRequest: missing serve order_service.py:37
- generated-rust callees/decode: wrong MessageKind src/generated/schema.rs:4
- generated-rust callees/encode: wrong MessageKind src/generated/schema.rs:4
- generated-rust callees/from_name: wrong MessageKind src/generated/schema.rs:4
- generated-rust callees/from_u8: wrong MessageKind src/generated/schema.rs:4
- generated-rust callees/to_u8: wrong MessageKind src/generated/schema.rs:4
- generated-rust reach/encode: wrong visit_close src/generated/schema.rs:61
- generated-rust reach/encode: wrong visit_data src/generated/schema.rs:59
- generated-rust reach/encode: wrong visit_ping src/generated/schema.rs:57
- generated-rust reach/to_u8: wrong visit_close src/generated/schema.rs:61
- generated-rust reach/to_u8: wrong visit_data src/generated/schema.rs:59
- generated-rust reach/to_u8: wrong visit_ping src/generated/schema.rs:57
- generated-typescript callees/CreateUserRequestFromJSON: wrong CreateUserRequest src/generated/models.ts:9
- generated-typescript callees/UserFromJSON: wrong User src/generated/models.ts:3
- generated-typescript callees/UserToJSON: wrong User src/generated/models.ts:3
- generated-typescript callees/dispatch: wrong RouteResult src/generated/router.ts:17
- generated-typescript callees/main: missing constructor src/generated/api.ts:22
- generated-typescript callees/main: wrong DefaultApi src/generated/api.ts:33
- generated-typescript callees/syncFromRemote: wrong DefaultApi src/generated/api.ts:33
- generated-typescript callees/syncFromRemote: wrong UsersRouter src/generated/router.ts:22
- incomplete-missing-objc callees/itemsFromArray:: wrong FeedItem FeedItem.m:3
- incomplete-missing-objc callers/GET:parameters:completion:: missing reloadWithCompletion: FeedController.m:21
- incomplete-missing-objc callers/POST:parameters:completion:: missing markReadItem: FeedController.m:32
- incomplete-missing-objc callers/cancelAllRequests: missing applicationWillResignActive: AppDelegate.m:40
- incomplete-missing-objc callers/cancelAllRequests: missing logError: AppDelegate.m:35
- incomplete-missing-objc callers/sharedClient: missing applicationWillResignActive: AppDelegate.m:40
- incomplete-missing-objc callers/sharedClient: missing logError: AppDelegate.m:35
- incomplete-missing-objc callers/sharedClient: missing markReadItem: FeedController.m:32
- incomplete-missing-objc callers/sharedClient: missing reloadWithCompletion: FeedController.m:21
- incomplete-missing-objc reach/GET:parameters:completion:: missing application:didFinishLaunchingWithOptions: AppDelegate.m:8
- incomplete-missing-objc reach/GET:parameters:completion:: missing refreshFeed AppDelegate.m:15
- incomplete-missing-objc reach/GET:parameters:completion:: missing reloadWithCompletion: FeedController.m:21
- incomplete-missing-objc reach/POST:parameters:completion:: missing application:didFinishLaunchingWithOptions: AppDelegate.m:8
- incomplete-missing-objc reach/POST:parameters:completion:: missing markReadItem: FeedController.m:32
- incomplete-missing-objc reach/POST:parameters:completion:: missing refreshFeed AppDelegate.m:15
- incomplete-missing-objc reach/cancelAllRequests: missing application:didFinishLaunchingWithOptions: AppDelegate.m:8
- incomplete-missing-objc reach/cancelAllRequests: missing applicationWillResignActive: AppDelegate.m:40
- incomplete-missing-objc reach/cancelAllRequests: missing logError: AppDelegate.m:35
- incomplete-missing-objc reach/cancelAllRequests: missing refreshFeed AppDelegate.m:15
- incomplete-missing-objc reach/sharedClient: missing application:didFinishLaunchingWithOptions: AppDelegate.m:8
- incomplete-missing-objc reach/sharedClient: missing applicationWillResignActive: AppDelegate.m:40
- incomplete-missing-objc reach/sharedClient: missing logError: AppDelegate.m:35
- incomplete-missing-objc reach/sharedClient: missing markReadItem: FeedController.m:32
- incomplete-missing-objc reach/sharedClient: missing refreshFeed AppDelegate.m:15
- incomplete-missing-objc reach/sharedClient: missing reloadWithCompletion: FeedController.m:21
- incomplete-sparse-swift callees/complete: wrong items Sources/Core/TodoList.swift:4
- incomplete-sparse-swift callers/clear: missing reset Sources/Core/TodoList.swift:33
- incomplete-sparse-swift callers/isOverdue: missing overdue Sources/Core/TodoList.swift:29
- incomplete-sparse-swift callers/loadAll: missing init Sources/Core/TodoList.swift:7
- incomplete-sparse-swift callers/save: missing add Sources/Core/TodoList.swift:12
- incomplete-sparse-swift callers/save: missing complete Sources/Core/TodoList.swift:19
- incomplete-sparse-swift reach/clear: missing didTapClear Sources/UI/TodoListView.swift:32
- incomplete-sparse-swift reach/clear: missing reset Sources/Core/TodoList.swift:33
- incomplete-sparse-swift reach/isOverdue: missing overdue Sources/Core/TodoList.swift:29
- incomplete-sparse-swift reach/loadAll: missing init Sources/Core/TodoList.swift:7
- incomplete-sparse-swift reach/loadAll: missing init Sources/UI/TodoListView.swift:12
- incomplete-sparse-swift reach/save: missing add Sources/Core/TodoList.swift:12
- incomplete-sparse-swift reach/save: missing complete Sources/Core/TodoList.swift:19
- incomplete-sparse-swift reach/save: missing didSubmit Sources/UI/TodoListView.swift:22
- incomplete-sparse-swift reach/save: missing didTapDone Sources/UI/TodoListView.swift:27
- incomplete-unparsable-python callees/apply_markup: wrong MARKUP inventory/pricing.py:1
- incomplete-unparsable-python callees/reorder_list: missing low_stock inventory/stock.py:29
- incomplete-unparsable-python callers/find_item: missing main inventory/cli.py:15
- incomplete-unparsable-python callers/low_stock: missing reorder_list inventory/stock.py:33
- incomplete-unparsable-python callers/reorder_list: missing reorder_report inventory/reports.py:15
- incomplete-unparsable-python def/find_item: missing find_item inventory/stock.py:37
- incomplete-unparsable-python def/reorder_list: missing reorder_list inventory/stock.py:33
- incomplete-unparsable-python reach/find_item: missing main inventory/cli.py:15
- incomplete-unparsable-python reach/low_stock: missing reorder_list inventory/stock.py:33
- incomplete-unparsable-python reach/reorder_list: missing main inventory/cli.py:15
- incomplete-unparsable-python reach/reorder_list: missing reorder_report inventory/reports.py:15

##### Fork wrong where Ting is right (88)
32 of these are edges and 56 are reasons not named.
- ambiguous-swift callees/describe: missing describe Sources/Notifier/Outbox.swift:26
- ambiguous-swift callees/describe: wrong describe Sources/Notifier/Rendering.swift:28
- ambiguous-typescript callers/format: missing alerts src/main.ts:22
- ambiguous-typescript reach/format: missing alerts src/main.ts:22
- dynamic-javascript callers/escape: missing escapeHtml src/escape.js:14
- dynamic-javascript def/escape: missing escape src/escape.js:8
- dynamic-javascript reach/escape: missing escapeHtml src/escape.js:14
- dynamic-javascript reach/escape: missing render src/nodes.js:35
- dynamic-javascript reasons:callers/body: reason not named dynamic
- dynamic-javascript reasons:callers/close: reason not named dynamic
- dynamic-javascript reasons:callers/open: reason not named dynamic
- dynamic-javascript reasons:callers/render: reason not named dynamic
- dynamic-javascript reasons:callers/toText: reason not named dynamic
- dynamic-javascript reasons:reach/body: reason not named dynamic
- dynamic-javascript reasons:reach/close: reason not named dynamic
- dynamic-javascript reasons:reach/open: reason not named dynamic
- dynamic-javascript reasons:reach/render: reason not named dynamic
- dynamic-javascript reasons:reach/toText: reason not named dynamic
- dynamic-objc reasons:callers/exportRecords:: reason not named dynamic
- dynamic-objc reasons:callers/fileExtension: reason not named dynamic
- dynamic-objc reasons:callers/selectRecords:: reason not named dynamic
- dynamic-objc reasons:callers/title: reason not named dynamic
- dynamic-objc reasons:reach/exportRecords:: reason not named dynamic
- dynamic-objc reasons:reach/fileExtension: reason not named dynamic
- dynamic-objc reasons:reach/selectRecords:: reason not named dynamic
- dynamic-objc reasons:reach/title: reason not named dynamic
- dynamic-rust callees/dry_run: missing preview src/dispatch.rs:61
- dynamic-rust callees/preview: missing format src/channel/mod.rs:12
- dynamic-rust callees/preview: missing name src/channel/mod.rs:20
- dynamic-rust callers/format: missing preview src/dispatch.rs:61
- dynamic-rust callers/name: missing preview src/dispatch.rs:61
- dynamic-rust callers/preview: missing dry_run src/alerts.rs:33
- dynamic-rust reach/format: missing dry_run src/alerts.rs:33
- dynamic-rust reach/format: missing preview src/dispatch.rs:61
- dynamic-rust reach/name: missing dry_run src/alerts.rs:33
- dynamic-rust reach/name: missing preview src/dispatch.rs:61
- dynamic-rust reach/preview: missing dry_run src/alerts.rs:33
- dynamic-rust reasons:callers/format: reason not named dynamic
- dynamic-rust reasons:callers/name: reason not named dynamic
- dynamic-rust reasons:callers/send: reason not named dynamic
- dynamic-rust reasons:reach/format: reason not named dynamic
- dynamic-rust reasons:reach/name: reason not named dynamic
- dynamic-rust reasons:reach/send: reason not named dynamic
- generated-rust callees/decode: missing checksum src/generated/frame_consts.rs:6
- generated-rust callees/encode: missing checksum src/generated/frame_consts.rs:6
- generated-rust callers/checksum: missing decode src/codec.rs:15
- generated-rust callers/checksum: missing encode src/codec.rs:5
- generated-rust reach/checksum: missing decode src/codec.rs:15
- generated-rust reach/checksum: missing dispatch src/generated/schema.rs:64
- generated-rust reach/checksum: missing encode src/codec.rs:5
- generated-rust reach/checksum: missing handle_frame src/main.rs:9
- generated-rust reach/checksum: missing main src/main.rs:19
- generated-rust reach/checksum: missing reply src/handlers.rs:19
- generated-rust reach/checksum: missing visit_close src/handlers.rs:38
- generated-rust reach/checksum: missing visit_data src/handlers.rs:31
- generated-rust reach/checksum: missing visit_ping src/handlers.rs:25
- incomplete-missing-objc reasons:callers/GET:parameters:completion:: reason not named unresolved
- incomplete-missing-objc reasons:callers/POST:parameters:completion:: reason not named unresolved
- incomplete-missing-objc reasons:callers/cancelAllRequests: reason not named unresolved
- incomplete-missing-objc reasons:callers/sharedClient: reason not named unresolved
- incomplete-missing-objc reasons:reach/GET:parameters:completion:: reason not named unresolved
- incomplete-missing-objc reasons:reach/POST:parameters:completion:: reason not named unresolved
- incomplete-missing-objc reasons:reach/cancelAllRequests: reason not named unresolved
- incomplete-missing-objc reasons:reach/sharedClient: reason not named unresolved
- incomplete-sparse-swift reasons:callers/clear: reason not named not-indexed
- incomplete-sparse-swift reasons:callers/complete: reason not named not-indexed
- incomplete-sparse-swift reasons:callers/isOverdue: reason not named not-indexed
- incomplete-sparse-swift reasons:callers/loadAll: reason not named not-indexed
- incomplete-sparse-swift reasons:callers/markDone: reason not named not-indexed
- incomplete-sparse-swift reasons:callers/save: reason not named not-indexed
- incomplete-sparse-swift reasons:reach/clear: reason not named not-indexed
- incomplete-sparse-swift reasons:reach/complete: reason not named not-indexed
- incomplete-sparse-swift reasons:reach/isOverdue: reason not named not-indexed
- incomplete-sparse-swift reasons:reach/loadAll: reason not named not-indexed
- incomplete-sparse-swift reasons:reach/markDone: reason not named not-indexed
- incomplete-sparse-swift reasons:reach/save: reason not named not-indexed
- incomplete-unparsable-python reasons:callers/apply_markup: reason not named not-indexed
- incomplete-unparsable-python reasons:callers/find_item: reason not named not-indexed
- incomplete-unparsable-python reasons:callers/load_items: reason not named not-indexed
- incomplete-unparsable-python reasons:callers/low_stock: reason not named not-indexed
- incomplete-unparsable-python reasons:callers/reorder_list: reason not named not-indexed
- incomplete-unparsable-python reasons:callers/unit_cost: reason not named not-indexed
- incomplete-unparsable-python reasons:reach/apply_markup: reason not named not-indexed
- incomplete-unparsable-python reasons:reach/find_item: reason not named not-indexed
- incomplete-unparsable-python reasons:reach/load_items: reason not named not-indexed
- incomplete-unparsable-python reasons:reach/low_stock: reason not named not-indexed
- incomplete-unparsable-python reasons:reach/reorder_list: reason not named not-indexed
- incomplete-unparsable-python reasons:reach/unit_cost: reason not named not-indexed

