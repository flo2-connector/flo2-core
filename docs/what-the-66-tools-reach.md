# What the 66 kept tools reach in reflow2 0.105.0

**Status: measured on 2026-12-02.** It is the result of one check of [the checks](checks.md) (section 11 there),
and it answers finding 46 of that document's findings table. The owner ruled on 2026-12-02 that the reach is
measured again for all 66 kept tools before building starts, and that the files that come over and the files
that stay behind are listed. This is that list. reflow2 was read as source only: nothing in it was built, run or
changed. No flo2-core code exists.

**Since 2026-12-14 the kept tools are 74.** The owner added eight that day. This page is the measurement for the
66 and is not run again: what the eight reach beyond it is read from the source when each is built (build 5,
steps 12 to 16).

## 1. How it was measured, and how far to trust it

The script that made the figures of [reflow2 as found](reflow2-as-found.md), section 4, was run again, unchanged,
on reflow2 at its tag `v0.105.0`. Its output is byte for byte the output step 2 kept, so the figures for the 44
starting tools here are the same figures. A second script then follows the same map of calls from the handlers of
all 66 kept tools. Both scripts are kept outside this repository.

Everything that limited step 2 limits this:

- **Names are matched by reading text, not by the compiler.** So each figure is a pair: a low one (calls matched
  with little doubt) and a high one (every function a call could mean). The exact reach, from a call graph made by
  the compiler, was set aside by the owner (finding 82).
- **A tool's reach starts at its handler.** The steps the server runs around every call, starting the program and
  serving over HTTP are not below any handler. A file made of that code is listed as "outside the tools", and this
  measurement says nothing about whether it comes over. The size of those steps is reported as each module is
  built (finding 83).
- **Only lines inside functions are counted.** Types and constants are not followed, so a file that holds nothing
  else is not judged.
- **Of reflow2's four macros, one is followed**: the table through which `draw_edges` runs the bodies of 30 typed
  link tools. It is the only macro that turns a name into a call.
- **Test code is left out, with one slip.** `inference/deep_walks.rs` is a test module that the script counted
  (236 lines). It is listed under "outside the tools".
- **"Comes over" means a kept tool reaches it.** It does not mean the file is copied. Code is brought over piece by
  piece against its tests, into the modules of the [module list](modules.md). Which module each file's code goes
  to is in [where reflow2's code goes](where-reflow2s-code-goes.md).
- **Some links in the map of calls are false.** Making that table showed twelve links that are two functions
  sharing a name, not a call: seven from the library to the server, which the library cannot call, and five to a
  function of the read-only client. With them cut the server's low figure is 15,818 lines, not 16,577 (759 fewer);
  the library's does not change. The figures in this document are the uncut ones. Section 3.6 of that document
  lists the links; others may exist.

## 2. The totals

| | Library | Server (handlers down) | Both |
|---|---:|---:|---:|
| Source files | 130 | 85 | 215 |
| Lines inside functions | 55,170 | 34,381 | 89,551 |
| Reached by the 44 starting tools (low to high) | 33,955 to 36,152 (62% to 66%) | 14,782 to 16,574 (43% to 48%) | 48,737 to 52,726 (54% to 59%) |
| **Reached by the 66 kept tools (low to high)** | **36,995 to 38,631 (67% to 70%)** | **16,577 to 18,015 (48% to 52%)** | **53,572 to 56,646 (60% to 63%)** |
| The 66, on the strictest reading of the low figure | 31,381 (57%) | 15,528 (45%) | 46,909 (52%) |
| What the 22 added tools bring beyond the 44 (low) | 3,040 | 1,795 | 4,835 |
| Reached only by the tools left out (low) | 13,974 (25%) | 5,340 (16%) | 19,314 (22%) |
| Reached by no tool's handler (low) | 4,201 (8%) | 12,464 (36%) | 16,665 (19%) |

**The 22 added tools add 10% to what the 44 already reached.** The 66 kept tools are a third of the 202 tools reflow2 0.105.0 serves, and they reach about two thirds of the library. A quarter of the library (13,974 lines) is reached only by tools that are left out.

**What stays behind is mostly parts of files, not whole files.** Of the 13,974 library lines that only left-out tools reach, 5,670 are in files no kept tool reaches on the low figure, and 8,304 are inside files that come over. So a list of files cannot by itself say what is left behind: section 4 gives, for each file, how much of it the kept tools reach.

## 3. What each added tool brings

Low figures, library and server together. "Beyond the 44" is code no starting tool reaches. "Only this tool" is code no other kept tool reaches.

| Added tool | Functions reached | Lines reached | Beyond the 44 | Only this tool, among the 66 | Library files it newly touches |
|---|---:|---:|---:|---:|---:|
| `import_graph` | 288 | 4,682 | 947 | 925 | 7 |
| `closure_report` | 258 | 6,170 | 583 | 580 | 2 |
| `external_dependency` | 251 | 4,293 | 582 | 317 | 3 |
| `reconcile_artifacts` | 218 | 3,543 | 409 | 409 | 2 |
| `gap_to_prompt` | 655 | 17,707 | 300 | 286 | 3 |
| `upstream_status` | 96 | 1,942 | 298 | 58 | 1 |
| `add_constraint` | 550 | 11,787 | 244 | 244 | 1 |
| `what_next` | 42 | 628 | 219 | 216 | 2 |
| `create_node` | 240 | 3,784 | 193 | 173 | 2 |
| `ask_question` | 190 | 2,761 | 189 | 178 | 1 |
| `answer_question` | 193 | 2,822 | 173 | 170 | 2 |
| `send_to_design` | 202 | 3,014 | 156 | 140 | 2 |
| `acknowledge_gaps` | 199 | 2,973 | 128 | 128 | 2 |
| `receive_from_design` | 197 | 2,945 | 119 | 106 | 1 |
| `create_nodes` | 201 | 3,005 | 108 | 88 | 2 |
| `unclaimed_findings` | 90 | 1,325 | 104 | 104 | 1 |
| `open_questions` | 874 | 24,998 | 98 | 98 | 1 |
| `genesis` | 187 | 2,657 | 91 | 91 | 1 |
| `set_closure_criterion` | 186 | 2,640 | 75 | 75 | 1 |
| `delete_node` | 66 | 763 | 61 | 61 | 1 |
| `set_quality_target` | 181 | 2,589 | 39 | 39 | 1 |
| `snapshot_before_change` | 205 | 3,022 | 34 | 34 | 0 |

By the group each joined in, each counted beyond everything kept before it:

| Group | Lines beyond what came before | Library | Server |
|---|---:|---:|---:|
| The seventeen tools the kept skills need | 3,897 | 2,690 | 1,207 |
| The tool that deletes a record | 61 | 8 | 53 |
| The four hub tools | 877 | 342 | 535 |

These are the figures given when each group was decided (about 3,900 and about 877), now measured together.

Two added tools reach as much as a whole-design report, because each runs the gap detection: `open_questions` and `gap_to_prompt`. `add_constraint` reaches the reasoning code, as the starting constructors `add_decision` and `add_requirement` do. All three add little, because the starting tools already reach that code.

The files the added tools change most:

| File | Lines in functions | The 44 reached | The 66 reach |
|---|---:|---:|---:|
| `closure.rs` (library) | 648 | 51 | 631 |
| `export.rs` (library) | 1,170 | 210 | 665 |
| `detect.rs` (library) | 5,891 | 5,265 | 5,683 |
| `drift.rs` (library) | 421 | 55 | 402 |
| `tools/ask.rs` (server) | 388 | 0 | 262 |
| `tools/built.rs` (server) | 780 | 437 | 692 |
| `tools/capture.rs` (server) | 3,331 | 2,239 | 2,466 |
| `tools/query.rs` (server) | 1,892 | 1,015 | 1,229 |
| `report.rs` (library) | 1,608 | 1,360 | 1,572 |
| `flowdown.rs` (library) | 254 | 42 | 254 |
| `upstream.rs` (server) | 386 | 180 | 371 |
| `service.rs` (server) | 2,401 | 1,190 | 1,343 |
| `tools/exchange.rs` (server) | 1,088 | 174 | 317 |
| `depends.rs` (library) | 800 | 511 | 635 |

Step 2 named two library files: `genesis.rs`, which the starting tools did not reach, and `closure.rs`, of which they reached 7%. With `genesis`, `closure_report` and `set_closure_criterion` kept, the 66 reach 76 of 76 lines of the first and 631 of 648 of the second. Both come over whole.

## 4. The files, by class

| Class | What it means | Library files | Their lines in functions | Server files | Their lines in functions |
|---|---|---:|---:|---:|---:|
| Comes over whole | the kept tools reach 95% or more of its lines, on the low figure | 39 | 16,964 (16,593 reached) | 11 | 2,522 (2,481 reached) |
| Comes over in part | they reach 30% to 95% | 52 | 27,821 (19,646 reached) | 35 | 19,126 (13,000 reached) |
| Comes over in small part | they reach under 30% | 10 | 3,783 (756 reached) | 21 | 8,798 (1,096 reached) |
| In doubt | they reach nothing on the low figure and something on the high one | 9 | 3,445 | 7 | 3,241 |
| Stays behind | no kept tool reaches it even on the high figure, and the tools left out reach half of it or more | 9 | 2,419 | 2 | 195 |
| Outside the tools | no kept tool reaches it, and the tools left out reach under half of it. This method cannot judge it (section 1) | 5 | 738 | 7 | 499 |
| No function lines | it holds types, constants or a list of modules, which this method does not follow | 6 | 0 | 2 | 0 |
| | | **130** | **55,170** | **85** | **34,381** |

In the tables below, every figure is lines inside functions. "Any tool" is what all 202 tools together reach on the low figure: the gap between it and the 66's figure is what only left-out tools use, and the gap between it and the file's lines is what no tool's handler reaches.

### The library (reflow2-core), 130 files

**Comes over whole** (39): the kept tools reach 95% or more of its lines, on the low figure.

| File | Lines | The 66 reach (low) | Share | High | Any tool |
|---|---:|---:|---:|---:|---:|
| `detect.rs` | 5,891 | 5,683 | 96% | 5,787 | 5,770 |
| `report.rs` | 1,608 | 1,572 | 98% | 1,596 | 1,572 |
| `hypothesis.rs` | 792 | 792 | 100% | 792 | 792 |
| `closure.rs` | 648 | 631 | 97% | 637 | 642 |
| `propagate.rs` | 580 | 574 | 99% | 574 | 574 |
| `owed.rs` | 565 | 557 | 99% | 565 | 557 |
| `unexported.rs` | 477 | 454 | 95% | 462 | 454 |
| `drift.rs` | 421 | 402 | 95% | 421 | 402 |
| `inference/ruling.rs` | 419 | 419 | 100% | 419 | 419 |
| `supersede.rs` | 391 | 391 | 100% | 391 | 391 |
| `reason_to_exist.rs` | 380 | 380 | 100% | 380 | 380 |
| `maturity.rs` | 352 | 352 | 100% | 352 | 352 |
| `structure.rs` | 337 | 322 | 96% | 331 | 328 |
| `item_layout.rs` | 328 | 322 | 98% | 328 | 322 |
| `node_edges.rs` | 314 | 314 | 100% | 314 | 314 |
| `intent.rs` | 304 | 290 | 95% | 298 | 290 |
| `foundation/store/engine/fulltext.rs` | 304 | 292 | 96% | 292 | 292 |
| `confirm.rs` | 277 | 277 | 100% | 277 | 277 |
| `graphalg/communities.rs` | 270 | 270 | 100% | 270 | 270 |
| `flowdown.rs` | 254 | 254 | 100% | 254 | 254 |
| `kept_record.rs` | 225 | 225 | 100% | 225 | 225 |
| `foundation/store/engine/batch.rs` | 204 | 204 | 100% | 204 | 204 |
| `arrival.rs` | 189 | 182 | 96% | 189 | 182 |
| `granularity.rs` | 167 | 167 | 100% | 167 | 167 |
| `surprises.rs` | 162 | 162 | 100% | 162 | 162 |
| `equivalence.rs` | 158 | 158 | 100% | 158 | 158 |
| `foundation/store/engine/scan.rs` | 155 | 155 | 100% | 155 | 155 |
| `crosslink.rs` | 125 | 125 | 100% | 125 | 125 |
| `loop_closure.rs` | 92 | 92 | 100% | 92 | 92 |
| `discover.rs` | 87 | 87 | 100% | 87 | 87 |
| `awaiting.rs` | 80 | 80 | 100% | 80 | 80 |
| `genesis.rs` | 76 | 76 | 100% | 76 | 76 |
| `graphalg/cuts.rs` | 73 | 73 | 100% | 73 | 73 |
| `graphalg/scc.rs` | 62 | 62 | 100% | 62 | 62 |
| `foundation/core/value.rs` | 54 | 54 | 100% | 54 | 54 |
| `graphalg/cycles.rs` | 43 | 43 | 100% | 43 | 43 |
| `graphalg/betweenness.rs` | 42 | 42 | 100% | 42 | 42 |
| `graphalg/components.rs` | 37 | 37 | 100% | 37 | 37 |
| `stats.rs` | 21 | 21 | 100% | 21 | 21 |

**Comes over in part** (52): they reach 30% to 95%.

| File | Lines | The 66 reach (low) | Share | High | Any tool |
|---|---:|---:|---:|---:|---:|
| `inference.rs` | 5,646 | 4,876 | 86% | 4,896 | 5,586 |
| `heal.rs` | 2,486 | 1,263 | 51% | 1,287 | 2,448 |
| `graph.rs` | 2,138 | 1,480 | 69% | 1,539 | 1,929 |
| `export.rs` | 1,170 | 665 | 57% | 668 | 1,154 |
| `search_map.rs` | 1,131 | 946 | 84% | 962 | 1,115 |
| `temporal.rs` | 992 | 890 | 90% | 924 | 949 |
| `verify.rs` | 863 | 309 | 36% | 324 | 839 |
| `depends.rs` | 800 | 635 | 79% | 635 | 800 |
| `balance.rs` | 729 | 376 | 52% | 376 | 710 |
| `artifact.rs` | 707 | 606 | 86% | 606 | 707 |
| `foundation/core/schema.rs` | 676 | 332 | 49% | 413 | 332 |
| `narrowing.rs` | 640 | 207 | 32% | 266 | 214 |
| `identity.rs` | 637 | 595 | 93% | 605 | 595 |
| `budget.rs` | 613 | 489 | 80% | 489 | 521 |
| `vocabulary.rs` | 592 | 337 | 57% | 343 | 514 |
| `compare.rs` | 585 | 241 | 41% | 253 | 573 |
| `foundation/store/engine/mod.rs` | 562 | 385 | 69% | 480 | 452 |
| `operate.rs` | 477 | 275 | 58% | 275 | 477 |
| `provenance.rs` | 472 | 433 | 92% | 433 | 433 |
| `relate.rs` | 373 | 332 | 89% | 332 | 373 |
| `foundation/store/backend.rs` | 348 | 117 | 34% | 325 | 127 |
| `hierarchy.rs` | 338 | 316 | 93% | 326 | 316 |
| `failed_route.rs` | 334 | 270 | 81% | 270 | 334 |
| `open_increments.rs` | 326 | 287 | 88% | 317 | 287 |
| `foundation/text.rs` | 314 | 263 | 84% | 284 | 268 |
| `twins.rs` | 285 | 262 | 92% | 285 | 262 |
| `allocate.rs` | 278 | 198 | 71% | 198 | 278 |
| `foundation/store/engine/stamps.rs` | 277 | 162 | 58% | 259 | 162 |
| `claims.rs` | 214 | 112 | 52% | 118 | 214 |
| `inference/memo.rs` | 210 | 180 | 86% | 192 | 180 |
| `bulk.rs` | 200 | 136 | 68% | 136 | 172 |
| `foundation/store/engine/nodes.rs` | 196 | 83 | 42% | 153 | 153 |
| `scope.rs` | 188 | 163 | 87% | 163 | 188 |
| `dimensions.rs` | 181 | 97 | 54% | 110 | 97 |
| `search.rs` | 170 | 160 | 94% | 160 | 160 |
| `repair.rs` | 146 | 136 | 93% | 146 | 136 |
| `foundation/store/keys.rs` | 146 | 135 | 92% | 146 | 135 |
| `frontier.rs` | 135 | 43 | 32% | 43 | 43 |
| `edge_prose.rs` | 126 | 117 | 93% | 126 | 117 |
| `far.rs` | 124 | 113 | 91% | 120 | 113 |
| `graphalg/paths.rs` | 116 | 96 | 83% | 106 | 96 |
| `acting.rs` | 113 | 91 | 81% | 91 | 91 |
| `foundation/store/engine/edges.rs` | 112 | 53 | 47% | 53 | 53 |
| `graphalg/graph.rs` | 108 | 43 | 40% | 89 | 43 |
| `sync.rs` | 90 | 46 | 51% | 90 | 46 |
| `nodes.rs` | 87 | 76 | 87% | 87 | 76 |
| `dates.rs` | 83 | 73 | 88% | 73 | 73 |
| `foundation/store/cache.rs` | 79 | 44 | 56% | 76 | 44 |
| `sanitize.rs` | 58 | 37 | 64% | 58 | 37 |
| `graph_read.rs` | 57 | 19 | 33% | 44 | 19 |
| `stop.rs` | 51 | 26 | 51% | 47 | 26 |
| `open_timing.rs` | 42 | 20 | 48% | 36 | 20 |

**Comes over in small part** (10): they reach under 30%.

| File | Lines | The 66 reach (low) | Share | High | Any tool |
|---|---:|---:|---:|---:|---:|
| `reasoning.rs` | 1,230 | 354 | 29% | 375 | 1,220 |
| `flow.rs` | 656 | 193 | 29% | 193 | 656 |
| `close_increment.rs` | 483 | 17 | 4% | 31 | 476 |
| `seam.rs` | 482 | 28 | 6% | 36 | 482 |
| `alternatives.rs` | 266 | 78 | 29% | 78 | 266 |
| `fielded.rs` | 228 | 7 | 3% | 14 | 221 |
| `schema.rs` | 177 | 26 | 15% | 38 | 116 |
| `agent.rs` | 132 | 38 | 29% | 109 | 50 |
| `llm.rs` | 100 | 12 | 12% | 43 | 22 |
| `attribution.rs` | 29 | 3 | 10% | 3 | 6 |

**In doubt** (9): they reach nothing on the low figure and something on the high one.

| File | Lines | The 66 reach (high) | The tools left out reach (low) |
|---|---:|---:|---:|
| `merge.rs` | 1,144 | 8 | 1,119 |
| `touch.rs` | 488 | 7 | 453 |
| `derived.rs` | 402 | 7 | 402 |
| `readiness.rs` | 380 | 13 | 301 |
| `topic.rs` | 317 | 3 | 314 |
| `fork.rs` | 246 | 6 | 246 |
| `corpus.rs` | 200 | 30 | 163 |
| `doubt.rs` | 166 | 6 | 166 |
| `relation_coverage.rs` | 102 | 6 | 96 |

**Stays behind** (9): no kept tool reaches it even on the high figure, and the tools left out reach half of it or more.

| File | Lines | The tools left out reach (low) |
|---|---:|---:|
| `ingest.rs` | 1,001 | 992 |
| `compose.rs` | 330 | 330 |
| `preserve.rs` | 299 | 299 |
| `neighbourhood.rs` | 207 | 207 |
| `prediction_order.rs` | 191 | 191 |
| `coverage.rs` | 151 | 151 |
| `regions.rs` | 85 | 85 |
| `manual_work.rs` | 83 | 83 |
| `fuzzy.rs` | 72 | 72 |

**Outside the tools** (5): no kept tool reaches it, and the tools left out reach under half of it. This method cannot judge it (section 1).

| File | Lines | The tools left out reach (low) |
|---|---:|---:|
| `ility.rs` | 287 | 0 |
| `inference/deep_walks.rs` | 236 | 0 |
| `consumption.rs` | 120 | 0 |
| `foundation/store/engine/embeddings.rs` | 73 | 0 |
| `graphalg/error.rs` | 22 | 0 |

**No function lines** (6): it holds types, constants or a list of modules, which this method does not follow.

`lib.rs` (248 lines of code), `foundation/core/error.rs` (51 lines of code), `graphalg/mod.rs` (17 lines of code), `foundation/store/mod.rs` (14 lines of code), `foundation/core/mod.rs` (11 lines of code), `foundation/mod.rs` (4 lines of code).

On the library's nine files in doubt: the left-out tools reach most of each, and the kept tools touch at most 30 lines of any, and only on the high figure. They most likely stay behind. Of the five outside the tools, `ility.rs` and `consumption.rs` are kept code of two tools reflow2 retired on 2026-10-30, `inference/deep_walks.rs` is the test module of section 1, `foundation/store/engine/embeddings.rs` is called only by tests, and `graphalg/error.rs` is the wording of an error type, which the script does not follow.

### The server (reflow2-mcp), 85 files

**Comes over whole** (11): the kept tools reach 95% or more of its lines, on the low figure.

| File | Lines | The 66 reach (low) | Share | High | Any tool |
|---|---:|---:|---:|---:|---:|
| `reply_budget.rs` | 701 | 683 | 97% | 686 | 698 |
| `saved_design.rs` | 408 | 408 | 100% | 408 | 408 |
| `upstream.rs` | 386 | 371 | 96% | 386 | 371 |
| `bulk_edges.rs` | 200 | 200 | 100% | 200 | 200 |
| `export_standing.rs` | 193 | 190 | 98% | 193 | 190 |
| `prose_currency.rs` | 177 | 177 | 100% | 177 | 177 |
| `lessons.rs` | 167 | 167 | 100% | 167 | 167 |
| `export_write.rs` | 108 | 103 | 95% | 108 | 103 |
| `field_terms.rs` | 92 | 92 | 100% | 92 | 92 |
| `writers.rs` | 71 | 71 | 100% | 71 | 71 |
| `dto.rs` | 19 | 19 | 100% | 19 | 19 |

**Comes over in part** (35): they reach 30% to 95%.

| File | Lines | The 66 reach (low) | Share | High | Any tool |
|---|---:|---:|---:|---:|---:|
| `tools/capture.rs` | 3,331 | 2,466 | 74% | 2,491 | 3,313 |
| `service.rs` | 2,401 | 1,343 | 56% | 1,423 | 1,484 |
| `tools/query.rs` | 1,892 | 1,229 | 65% | 1,251 | 1,752 |
| `tools/coherence.rs` | 1,638 | 1,142 | 70% | 1,142 | 1,551 |
| `tools/temporal_tools.rs` | 1,068 | 935 | 88% | 935 | 1,068 |
| `arguments.rs` | 782 | 701 | 90% | 701 | 701 |
| `tools/built.rs` | 780 | 692 | 89% | 692 | 749 |
| `registry_http.rs` | 671 | 285 | 42% | 319 | 296 |
| `tools/assure.rs` | 544 | 276 | 51% | 294 | 510 |
| `tools/operate_tools.rs` | 500 | 217 | 43% | 217 | 417 |
| `git.rs` | 473 | 281 | 59% | 305 | 449 |
| `sync_debt.rs` | 426 | 356 | 84% | 412 | 356 |
| `shared.rs` | 413 | 347 | 84% | 347 | 347 |
| `tools/ask.rs` | 388 | 262 | 68% | 268 | 382 |
| `tools/skills_tools.rs` | 376 | 191 | 51% | 191 | 376 |
| `mcp_http.rs` | 354 | 267 | 75% | 344 | 267 |
| `call_export.rs` | 334 | 239 | 72% | 253 | 239 |
| `read_only_client.rs` | 300 | 91 | 30% | 98 | 91 |
| `service/far.rs` | 226 | 201 | 89% | 201 | 201 |
| `describe_tool.rs` | 219 | 151 | 69% | 151 | 151 |
| `nudge.rs` | 201 | 183 | 91% | 183 | 183 |
| `skills.rs` | 199 | 176 | 88% | 176 | 186 |
| `measure.rs` | 178 | 153 | 86% | 178 | 153 |
| `settles.rs` | 177 | 105 | 59% | 144 | 105 |
| `tools/claims_tools.rs` | 161 | 51 | 32% | 51 | 161 |
| `registry.rs` | 144 | 58 | 40% | 91 | 58 |
| `nulls.rs` | 141 | 109 | 77% | 109 | 109 |
| `time_budget.rs` | 137 | 70 | 51% | 109 | 70 |
| `write_sanitize.rs` | 133 | 64 | 48% | 64 | 64 |
| `find_relations.rs` | 129 | 121 | 94% | 129 | 121 |
| `profile.rs` | 122 | 46 | 38% | 61 | 60 |
| `schema_budget.rs` | 96 | 77 | 80% | 96 | 77 |
| `service/unit.rs` | 92 | 56 | 61% | 69 | 56 |
| `drawn_edges.rs` | 82 | 44 | 54% | 82 | 44 |
| `opening.rs` | 18 | 15 | 83% | 15 | 18 |

**Comes over in small part** (21): they reach under 30%.

| File | Lines | The 66 reach (low) | Share | High | Any tool |
|---|---:|---:|---:|---:|---:|
| `service/view.rs` | 1,177 | 126 | 11% | 126 | 126 |
| `tools/exchange.rs` | 1,088 | 317 | 29% | 317 | 1,088 |
| `bearer.rs` | 1,052 | 12 | 1% | 162 | 12 |
| `deprecation.rs` | 821 | 224 | 27% | 237 | 262 |
| `client_measure.rs` | 578 | 12 | 2% | 29 | 12 |
| `proxy.rs` | 569 | 110 | 19% | 110 | 110 |
| `service/composed.rs` | 515 | 3 | 1% | 3 | 512 |
| `cues.rs` | 419 | 17 | 4% | 17 | 100 |
| `drain.rs` | 375 | 13 | 3% | 127 | 13 |
| `one_shot.rs` | 338 | 19 | 6% | 37 | 19 |
| `latent.rs` | 327 | 4 | 1% | 8 | 214 |
| `client_setup.rs` | 295 | 68 | 23% | 99 | 68 |
| `pointer.rs` | 219 | 38 | 17% | 94 | 38 |
| `caller.rs` | 194 | 6 | 3% | 69 | 6 |
| `receipt.rs` | 186 | 37 | 20% | 37 | 37 |
| `auto_export.rs` | 182 | 7 | 4% | 143 | 7 |
| `include_edges.rs` | 111 | 17 | 15% | 17 | 17 |
| `revise_route.rs` | 107 | 14 | 13% | 14 | 14 |
| `skill_variants.rs` | 86 | 25 | 29% | 25 | 25 |
| `wall_check.rs` | 84 | 24 | 29% | 24 | 84 |
| `content_policy.rs` | 75 | 3 | 4% | 18 | 3 |

**In doubt** (7): they reach nothing on the low figure and something on the high one.

| File | Lines | The 66 reach (high) | The tools left out reach (low) |
|---|---:|---:|---:|
| `main.rs` | 1,988 | 33 | 0 |
| `service/tracked.rs` | 438 | 80 | 96 |
| `degraded.rs` | 255 | 12 | 34 |
| `usage.rs` | 217 | 9 | 147 |
| `host_gate.rs` | 145 | 7 | 0 |
| `checkpoint.rs` | 139 | 44 | 0 |
| `handshake.rs` | 59 | 18 | 12 |

**Stays behind** (2): no kept tool reaches it even on the high figure, and the tools left out reach half of it or more.

| File | Lines | The tools left out reach (low) |
|---|---:|---:|
| `said_once.rs` | 139 | 139 |
| `tools/ingest_tools.rs` | 56 | 56 |

**Outside the tools** (7): no kept tool reaches it, and the tools left out reach under half of it. This method cannot judge it (section 1).

| File | Lines | The tools left out reach (low) |
|---|---:|---:|
| `file_handles.rs` | 219 | 0 |
| `readiness.rs` | 81 | 5 |
| `request_size.rs` | 73 | 0 |
| `verbs.rs` | 59 | 0 |
| `enum_schema.rs` | 45 | 0 |
| `tool_listing.rs` | 16 | 0 |
| `runtime.rs` | 6 | 0 |

**No function lines** (2): it holds types, constants or a list of modules, which this method does not follow.

`lib.rs` (66 lines of code), `tools/mod.rs` (12 lines of code).

On the server's files in doubt and outside the tools: most are code that runs outside any tool's handler. Starting the program: `main.rs`, `file_handles.rs`, `degraded.rs`, `verbs.rs`. Serving over HTTP: `host_gate.rs`, `request_size.rs`, `readiness.rs`, `checkpoint.rs`. Records kept about every call: `usage.rs`, `handshake.rs`. Whether flo2-core needs what they do is settled by the interface documents for `host` and `callpath`, not by this measurement. The same holds for the unreached part of `service.rs` and of the other files that come over in part.

## 5. What this settles, and what it does not

Settled:

- Finding 46: which of reflow2's files the kept tools rest on, for all 66, with how much of each.
- The two files step 2 named (`genesis.rs`, `closure.rs`) come over whole.
- The cost of the 22 added tools, measured together: a tenth more code than the 44 reached.

Not settled by this:

- **The code outside any tool's handler.** 36% of the server's lines. It is the subject of the
  interface documents for `host` and `callpath`, and its size is reported as those modules are built.
- **Types and constants.** A file that comes over brings the types its functions use; which ones was not counted.
- **Exact reach.** The low and the high figure differ by about 3,000 lines. Bringing code over piece by piece
  against its tests settles it in practice.
- **Which module of flo2-core each file's code goes to.** A first pass, as a proposal, is in
  [where reflow2's code goes](where-reflow2s-code-goes.md). Where the reasoning code goes was decided by the
  owner on 2026-12-03: the shared evaluator is not carried, to start, and 405 lines of guards and small rules go
  to `kinds` ([the reasoning rules](reasoning-rules.md), section 5). So 8,308 of the library lines counted here
  as reached do not come over, to start.
