//! The tool list (detailed design 11, choices L1 and L2; interface 7, section 2).
//!
//! `list.json` is reflow2 0.105.0's served `tools/list` entry for each of the 76 kept tools, captured from
//! `reflow2-mcp 0.105.0 --profile full` (66 at first, eight added on 2026-12-14, and `reasoning_report` and
//! `add_inference` on 2026-12-25 the same way) and identical to reflow2's own snapshots in `tools/toolsnaps/`. A
//! client is shown what reflow2 showed: name, title, description, marks, arguments and the settling declaration,
//! with one change: where a description names a tool flo2-core does not keep, it is edited to name only the 76, or
//! the sentence is removed (interface 10, section 8; `EDITS`). Since 2026-12-23, where one calls the program
//! reflow2 it says flo2-core (`OWN_NAME`). A tool is listed only once its handler is built.
//!
//! Since 2026-12-16 a tool may also be shown with an argument reflow2 does not take (`ADDED`; interface 10,
//! rule 8 and section 11): optional, marked in its words as flo2-core's own, and taking nothing of reflow2's away.
//! An argument every tool that writes takes is held once, in `ADDED_ON_EVERY_WRITE`, and laid over each entry
//! whose mark says it writes.

use hub::aim::MEMBER;
use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::{Map, Value};

/// Where reflow2's descriptions name a tool or a skill flo2-core does not keep, flo2-core's words: each is `(tool,
/// reflow2's words, flo2-core's)`, applied to the tool's description, to every description among its arguments and,
/// since build 6, step 6, to every description in the shape of its reply (`search_design`'s alone). Decided on
/// 2026-12-02 (interface 10, section 8) and done on the owner's word of 2026-12-09. Each of reflow2's words is found
/// exactly once in its tool's entry, which this module's tests hold. A tool flo2-core keeps but does not serve yet
/// stays named here, as reflow2 names it.
///
/// Where reflow2 points to the map of a proof search, which is not taken ([`NOT_TAKEN`]), the pointer is left out. An
/// epoch's status is moved with `add_epoch` (the owner's words of 2026-12-09).
///
/// `close_increment` is kept since 2026-12-14 and served since the first step after build 5 (increment B, step 1).
/// The two edits made while it was not kept, to the `status` of `add_epoch` and of `plan_epoch`, are taken out:
/// reflow2's sentence stands there again ("A close (deferred, dropped, superseded) is close_increment's alone.").
/// Its own description still says `add_epoch` where reflow2 says `set_epoch_status` reopens a closed increment.
/// `repair_report` is served since build 5 step 15, so the edit to the `repair` of `add_change_event`, which left
/// its name out, is taken out: reflow2's words stand, as they do deep in `snapshot_before_change`'s `repair`.
///
/// Since 2026-12-22 the table also holds where reflow2's words name a skill of its 36 that `get_skill` does not
/// serve: the kept skill that does the job is named (`revise-design`, whose first step runs `propagate_from`, for
/// impact-check), or the pointer is left out.
///
/// Since 2026-12-23 it also holds two sentences that say what reflow2 does and flo2-core does not (interface 10,
/// section 8): `external_dependency` asks no server over the network, and `reconcile_artifacts` measures no file. Since
/// the four faults copied from reflow2 were fixed, the same day, it says so too wherever a tool takes a checksum, and
/// `loop_status` names no setting of the server's; and `import_graph` says that it keeps what a node held and takes out
/// hidden characters. Since the owner's word of that day that a part is never read as the whole, `arrival_delta` says
/// where a requirement that waits on an answer is named.
pub const EDITS: &[(&str, &str, &str)] = &[
    (
        "acknowledge_gaps",
        "Each moves out of `detect_gaps` into `reviewed_gaps` — not deleted",
        "Each moves out of `detect_gaps` — not deleted",
    ),
    (
        "add_change_event",
        "nothing is written. `invalidates` still answers one after the fact.",
        "nothing is written.",
    ),
    (
        "add_change_event",
        "time. A `recalled`/`unknown` change is not counted as an examination of\na capability by \
         `confirmation_ledger`. Record who",
        "time. Record who",
    ),
    (
        "add_change_event",
        "by someone\nwho was there — the `why` skill's interviews), or `unknown`",
        "by someone\nwho was there), or `unknown`",
    ),
    (
        "add_change_event",
        "Its new checksum. Left out, it is measured where it can be read (a\nserver holding the tree, or a local \
         client); elsewhere pass it.",
        "Its new checksum (`sha256:<hex>`), worked out by you: flo2-core measures no\nfile, and refuses an item \
         with none.",
    ),
    (
        "add_change_event",
        "`{artifact_id, checksum?}`; a checksum left out is measured where it\ncan be read. Every artifact",
        "`{artifact_id, checksum}`, the checksum worked out by you. Every artifact",
    ),
    (
        "add_component",
        "then use contain_component to nest it — that pair is what gives hierarchy_issues something to check.",
        "then nest it with a `contain_component` item of `draw_edges`.",
    ),
    (
        "add_component",
        "is really an assembly — `hierarchy_issues` compares the levels either\nside of a containment, so leaving \
         everything at the default means there\nis no hierarchy to check.",
        "is really an assembly: leaving everything at the default means there\nis no hierarchy to read.",
    ),
    (
        "add_component",
        "for its category (establish-taxonomy). Optional:",
        "for its category. Optional:",
    ),
    (
        "add_constraint",
        "Then attach the spenders with `constrains` and read the rollup with `budget_report`; `composition`",
        "Then attach the spenders with `constrains`; `composition`",
    ),
    (
        "add_constraint",
        "names in `constrains`: `constrains`' own\nfields,",
        "names in `constrains`: a CONSTRAINS link's\nfields,",
    ),
    (
        "add_constraint",
        "HOW THE QUANTITY COMPOSES, which is what budget_report's verdict reads: `sum`",
        "HOW THE QUANTITY COMPOSES: `sum`",
    ),
    (
        "add_constraint",
        "each entry draws CONSTRAINS in this call, exactly\nas `constrains` draws it (on flo2.io 13 of 17 \
         constrains runs came\nright after an add_constraint).",
        "each entry draws CONSTRAINS in this call.",
    ),
    (
        "add_constraint",
        "Read by closure_report's budgets leg; budget_report judges the bare\nlimit.",
        "Read by closure_report's budgets leg.",
    ),
    (
        "add_constraint",
        "off a suffix of `quantity`. budget_report adds a contribution only when its unit matches\nthis one and \
         reports the rest; the unit sweep",
        "off a suffix of `quantity`. The unit sweep",
    ),
    (
        "add_constraint",
        "so ask the user first (the kpp-proposal skill).",
        "so ask the user first.",
    ),
    (
        "add_decision",
        "settles it (`collapse_decision` when a fork is chosen).",
        "settles it.",
    ),
    (
        "add_decision",
        "What kind of document, as `documents` takes it.",
        "What kind of document.",
    ),
    (
        "add_decision",
        "(stored when unsaid; `detect_defects`\nreports it as a contradiction)",
        "(stored when unsaid)",
    ),
    (
        "add_decision",
        "in this call, exactly as `documents` draws it.",
        "in this call.",
    ),
    (
        "add_decision",
        "this decision. reasoning_report's search map (`map: true`) places its\nroutes and failed routes under it.",
        "this decision.",
    ),
    (
        "add_epoch",
        "revise prose first, then set_epoch_status.",
        "revise prose first, then move its status with `add_epoch`.",
    ),
    (
        "add_interface",
        "\nSince 2026-09-19 this struct has ONE user, `add_interface`; `add_project`\nhas its own (`ProjectReq`), \
         because the two types had come to share a\nstruct where half the fields were \"ignored for the other\".",
        "",
    ),
    (
        "arrival_delta",
        "Read `notes` — it says what this computation cannot see.",
        "Read `notes` — it says what this computation cannot see — and `delivery_standing`, which names each \
         requirement that is outstanding only because nothing says how much of it is covered: ask that first.",
    ),
    (
        "claim_region",
        "is allowed and reported by claim_report, never refused.",
        "is allowed, never refused.",
    ),
    (
        "close_increment",
        "set_epoch_status reopens it.",
        "`add_epoch` reopens it.",
    ),
    (
        "closure_report",
        "says does_not_close, and release_report carries the verdict beside its own.",
        "says does_not_close.",
    ),
    (
        "coverage_report",
        "until an artifact declares one (set_artifact_intent) the two",
        "until an artifact declares one the two",
    ),
    (
        "create_edge",
        "(`satisfies`, `allocate`, `depends_on`, `verifies` …)",
        "(`governed_by`, `realizes`, `review_relations` …)",
    ),
    (
        "create_edge",
        "(`satisfies`, `allocate`, `depends_on` …)",
        "(`governed_by`, `realizes`, `review_relations` …)",
    ),
    (
        "create_edges",
        "(a `constrains` contribution and unit, a `governed_by` ruling,",
        "(a `governed_by` ruling,",
    ),
    (
        "delete_node",
        "shaped as they are; the retire-from-design skill forces that question first.",
        "shaped as they are.",
    ),
    (
        "delete_node",
        "there is no undo — see the retire-from-design skill before using this on anything with history.",
        "there is no undo — anything with history is retired on the record instead.",
    ),
    (
        "design_identity",
        "when they compose (mirror_surface).",
        "when they compose.",
    ),
    (
        "draw_edges",
        "(`allocate`,\n`constrains`, `governed_by`, …)",
        "(`governed_by`,\n`authored_by`, `realizes`, …). `contain_component` puts a part inside a part.",
    ),
    (
        "external_dependency",
        "This is what you MEAN to depend on; reconcile_dependencies compares it against what the build actually \
         resolves, and returns the manifest.",
        "This is what you MEAN to depend on.",
    ),
    (
        "external_dependency",
        "A declaration without a version is refused.",
        "A new one needs `name`, `source` and `version`. ONE ALREADY HERE NEEDS ONLY ITS `id`: that takes the \
         baseline of the design it watches again, after its export changed, and nothing else writes a baseline.",
    ),
    (
        "external_dependency",
        "as a mirrored Interface (`mirror_surface`) so",
        "as a mirrored Interface so",
    ),
    (
        "external_dependency",
        "organisation's own reflow2, or a local one. reflow2 asks that server for\nthe design NOW and records its \
         fingerprint; later `upstream_status`\nreads ask again and report whether it has moved, and a server that\n\
         cannot be reached or refuses is reported as exactly that, never as\nunchanged. The key sent is the one \
         `reflow2-mcp setup` stored for that\nserver; never put a key here.",
        "organisation's own server, or a local one. flo2-core asks no server over\nthe network: the design is read \
         when the server this call reaches holds\nit itself, and is `not_observed` otherwise, never unchanged. Never \
         put a\nkey here.",
    ),
    (
        "external_dependency",
        "this is a pointer this design supplies itself.",
        "this is a pointer this design supplies itself: write it from\nthe folder that holds this design's `.flo2` or `.reflow2`,\nand a \
         copy of that folder\non another machine reads it too.",
    ),
    ("get_skill", "by name (see list_skills) or", "by name or"),
    (
        "get_skill",
        "The skill's name, as `list_skills` reports it, or",
        "The skill's name, or",
    ),
    (
        "governed_by",
        "report it as PARKED and count it in detect_defects's `swept.parked`, instead",
        "report it as PARKED, instead",
    ),
    (
        "governed_by",
        "report it as parked and COUNT it\nin `detect_defects`'s `swept.parked`, instead",
        "report it as parked, instead",
    ),
    (
        "graph_report",
        "failed on it, the class manual_work_ledger met on 2026-09-28.",
        "failed on it.",
    ),
    (
        "import_graph",
        "so a property the document leaves out is removed (counted in `properties_removed` / `properties_changed`).",
        "so a property the document leaves out is removed (counted in `properties_removed` / `properties_changed`), \
         and what the node held before is kept (`prior_state_preserved` says where).",
    ),
    (
        "import_graph",
        "an edge whose endpoint is missing is reported, not dropped. IDENTITY:",
        "an edge whose endpoint is missing is reported, not dropped. Hidden characters are taken out of its text \
         and named in the reply (`hidden_characters`); an id that holds one is refused. IDENTITY:",
    ),
    (
        "link_artifact",
        "OMIT `checksum` for a file under the project root: the server measures it (sha256, never content) and \
         records `checksum_basis: measured`; a supplied one is `asserted` and the reply says whether it agrees.",
        "GIVE `checksum`, worked out by you (sha256 of the file): flo2-core measures no file itself, records yours \
         as `checksum_basis: asserted`, and registers a file given none with no baseline.",
    ),
    (
        "link_artifact",
        "compares against later. OMIT IT when the file is under the project root:\nsince 2026-09-18 the server \
         measures it (sha256) and records\n`checksum_basis: measured`; a supplied value is recorded as \
         `asserted`,\nand the reply says whether it agrees with what was measured. Supply one\nonly for a location \
         this server cannot reach.",
        "compares against later. GIVE IT, worked out by you (`sha256:<hex>`):\nflo2-core measures no file itself, \
         so it records your value as\n`checksum_basis: asserted`. Left out, the file is registered with \
         no\nbaseline, and a later edit to it cannot be told.",
    ),
    (
        "loop_status",
        "Bounded; `compare_designs` lists every change.",
        "Bounded.",
    ),
    (
        "loop_status",
        "it has (default 20,000, or the server's REFLOW2_LOOP_STATUS_BUDGET_MS).",
        "it has (default 20,000).",
    ),
    (
        "plan_epoch",
        "Call set_epoch_status when it arrives.",
        "Send `add_epoch` with `status: arrived` when it arrives.",
    ),
    (
        "plan_epoch",
        "revise prose first, then set_epoch_status.",
        "revise prose first, then move its status with `add_epoch`.",
    ),
    (
        "realizes",
        "merely describes it (`documents`).",
        "merely describes it (DOCUMENTS).",
    ),
    (
        "realizes",
        "rather than implements, use `documents`.",
        "rather than implements, draw DOCUMENTS with `create_edge`.",
    ),
    (
        "reasoning_report",
        "`map: true` reads A PROOF SEARCH AS ONE PAGE instead: the target, its holes and their routes (open, failed, \
         waiting), closed results in one line, rounds since progress and the branches to go back to; one reply at any \
         size. `what_this_means`",
        "`what_this_means`",
    ),
    (
        "reconcile_artifacts",
        "Called with NOTHING, reflow2 MEASURES every registered artifact that has a location under the project root \
         itself — presence and sha256, never content — and reports the divergences: files that vanished, files whose \
         content changed since they were registered, and files it could not reach, each named with why. The reply's \
         `measurement` block says the basis (measured or asserted), the root, and what was unmeasurable. Pass \
         `observed` only for a tree this server does not hold; a server holding no tree refuses an empty call by name \
         rather than reporting zero.",
        "flo2-core measures no file itself: called with NOTHING, it refuses the call by name rather than reporting \
         zero. Pass `observed`, what you saw for every registered artifact that has a location under the project root — \
         presence and sha256, never content — and it reports the divergences: files that vanished, and files whose \
         content changed since they were registered, each named with why. The reply's `measurement` block says the \
         basis (asserted, never measured: this server does not hold the tree).",
    ),
    (
        "reconcile_artifacts",
        "OPTIONAL since 2026-09-18: omitted, the server measures every\nregistered artifact that has a location \
         under the project root itself\n(basis `measured`) and the reply's `measurement` block says what it\ncould \
         and could not reach; supplied, your observations are used as\ngiven (basis `asserted`). A server that does \
         not hold the tree refuses\nan omitted sweep by name.",
        "flo2-core measures no file itself: your observations are used as given\n(basis `asserted`), and a call \
         that leaves them out is refused by name.",
    ),
    (
        "reconcile_verification",
        "this about the outcomes, reconcile_deployment about what runs.",
        "this about the outcomes.",
    ),
    (
        "release_claim",
        "so colleagues reading `claim_report` stop seeing it as held.",
        "so colleagues stop seeing it as held.",
    ),
    (
        "release_includes_all",
        "This is the bulk form of release_includes, which was the single largest line item in reflow2's recorded \
         usage — about 144 consecutive calls per release cut, all typing out something the graph already knew.",
        "Adding a release's manifest one item at a time was the single largest line item in reflow2's recorded \
         usage — about 144 consecutive calls per release cut, all typing out something the graph already knew.",
    ),
    (
        "release_includes_all",
        "without_checksum names the artifacts whose entry cannot say WHAT shipped.",
        "without_checksum names the artifacts whose entry cannot say WHAT shipped. `withdrawn` names those left out \
         as withdrawn.",
    ),
    (
        "release_includes_all",
        "previous release's), which changelog_view's balance reads: `status_snapshot`",
        "previous release's): `status_snapshot`",
    ),
    (
        "release_includes_all",
        "since the previous cut — the roll-call `release_includes` would otherwise need one call per item.",
        "since the previous cut.",
    ),
    (
        "review_relations",
        "a conflict, which `detect_defects` reports — unless",
        "a conflict — unless",
    ),
    (
        "review_relations",
        "(stored when unsaid; `detect_defects`\nreports it as a contradiction)",
        "(stored when unsaid)",
    ),
    (
        "set_artifact_checksums",
        "Omitted: measured by the server under the project root (basis\n`measured`); supplied: recorded as \
         `asserted`.",
        "The file's checksum (`sha256:<hex>`), worked out by you and recorded as\n`asserted`: flo2-core measures no \
         file, and refuses an item with none.",
    ),
    (
        "set_decision_status",
        "\n\nOptional, and absent means nobody said. `collapse_decision` remains the\ntool when the options are \
         REGISTERED alternatives; this is for the\ncommon case where they live in the decision's own prose.",
        "\n\nOptional, and absent means nobody said.",
    ),
    (
        "set_requirement_lineage",
        "(a 1:1 split of a parent, normally set for you by `decomposes`)",
        "(a 1:1 split of a parent)",
    ),
    (
        "snapshot_before_change",
        "LOAD THE `impact-check` SKILL FIRST",
        "LOAD THE `revise-design` SKILL FIRST",
    ),
    (
        "unclaimed_findings",
        "the ones your work made false with `invalidates`.",
        "the ones your work made false.",
    ),
    (
        "upstream_status",
        "and the half never built — reconcile_dependencies answers the other one, against the BUILD.",
        "and the half never built.",
    ),
];

/// Where a description calls the program reflow2, meaning the program the reader is talking to, flo2-core's own name:
/// each is `(tool, reflow2's words, flo2-core's)`, made after [`EDITS`]. The two differ in the name and in nothing
/// else, which this module's tests hold; where the words are of a design or a file of either program's, both are
/// named. A sentence about reflow2 itself keeps the name: what was measured on its own design, the version that wrote
/// a file, what it does and flo2-core does not (the owner's word of 2026-12-22, done on 2026-12-23; interface 10,
/// section 8). `tests/names_only_served.rs` reads every text served for the name.
pub const OWN_NAME: &[(&str, &str, &str)] = &[
    (
        "add_artifact",
        "reflow2 never reads the file.",
        "flo2-core never reads the file.",
    ),
    (
        "add_capability",
        "from this one, when reflow2",
        "from this one, when flo2-core",
    ),
    (
        "add_component",
        "from this one, when reflow2",
        "from this one, when flo2-core",
    ),
    (
        "add_decision",
        "Where reflow2 is served for",
        "Where flo2-core is served for",
    ),
    (
        "add_inference",
        "says why. reflow2 then CHECKS",
        "says why. flo2-core then CHECKS",
    ),
    (
        "add_inference",
        "kept record), never reflow2's.",
        "kept record), never flo2-core's.",
    ),
    (
        "choices_in_doubt",
        "harness text and reflow2 never",
        "harness text and flo2-core never",
    ),
    (
        "coverage_report",
        "(reflow2 does no file I/O)",
        "(flo2-core does no file I/O)",
    ),
    (
        "coverage_report",
        "(reflow2 takes no clock)",
        "(flo2-core takes no clock)",
    ),
    (
        "create_node",
        "can record what reflow2 never anticipated",
        "can record what flo2-core never anticipated",
    ),
    (
        "detect_gaps",
        "harness text and reflow2 never",
        "harness text and flo2-core never",
    ),
    (
        "export_graph",
        "migrate it across a reflow2 upgrade",
        "migrate it across a flo2-core upgrade",
    ),
    (
        "export_graph",
        "a stamp saying which reflow2 wrote it",
        "a stamp saying which flo2-core or reflow2 wrote it",
    ),
    (
        "external_dependency",
        "is ITSELF a reflow2 design",
        "is ITSELF a flo2-core or reflow2 design",
    ),
    (
        "external_dependency",
        "depends on moves. reflow2 reads",
        "depends on moves. flo2-core reads",
    ),
    (
        "external_dependency",
        "never searched for — reflow2 does no",
        "never searched for — flo2-core does no",
    ),
    (
        "external_dependency",
        "for the record. reflow2 takes no clock",
        "for the record. flo2-core takes no clock",
    ),
    (
        "external_dependency",
        "the dependency's OWN reflow2 design",
        "the dependency's OWN flo2-core or reflow2 design",
    ),
    (
        "external_dependency",
        "really is a reflow2 design",
        "really is a flo2-core or reflow2 design",
    ),
    (
        "find_tools",
        "Find the reflow2 tool for",
        "Find the flo2-core tool for",
    ),
    (
        "get_instructions",
        "work THIS project with reflow2:",
        "work THIS project with flo2-core:",
    ),
    (
        "get_instructions",
        "always matches the reflow2 you are talking to",
        "always matches the flo2-core you are talking to",
    ),
    (
        "get_skill",
        "Read one reflow2 skill in full",
        "Read one flo2-core skill in full",
    ),
    (
        "reconcile_artifacts",
        "(reflow2 takes no clock)",
        "(flo2-core takes no clock)",
    ),
    (
        "set_verification_status",
        "NOT VALIDATED: reflow2 records what you say a run found and never",
        "NOT VALIDATED: flo2-core records what you say a run found and never",
    ),
    (
        "set_verification_status",
        "NOT VALIDATED: reflow2 records what you say a run found and\nnever",
        "NOT VALIDATED: flo2-core records what you say a run found and\nnever",
    ),
    (
        "upstream_status",
        "naming another reflow2 design AND",
        "naming another flo2-core or reflow2 design AND",
    ),
];

/// Arguments reflow2 offered that flo2-core does not take, each `(tool, argument)`: left out of the tool's arguments,
/// so the argument check refuses one as it refuses any argument not offered. `reasoning_report`'s `map`, the page of a
/// proof search, is left out by the owner's word (interface 10, section 8).
pub(crate) const NOT_TAKEN: &[(&str, &str)] = &[("reasoning_report", "map")];

/// The sentence that ends the description of an argument flo2-core adds, so a client can tell it from reflow2's.
pub const ADDED_MARK: &str = "flo2-core's own: reflow2 0.105.0 does not take it.";

/// Arguments flo2-core adds to a tool reflow2 serves, each `(tool, argument, the argument's published description
/// as JSON text)`: its type, its items, its allowed values and its words. Each is put among the tool's arguments
/// when the list is read, after `NOT_TAKEN` and `EDITS`, so `list.json` stays as captured and no edit of reflow2's
/// words can touch an added description. An addition is optional, so the tool's required arguments are never
/// touched, and its words end with [`ADDED_MARK`]. The check of a call's arguments, the list a client is served
/// and `describe_schema` all read the entry made here, so the one row is what makes the argument accepted, checked
/// and shown. Each addition is set out whole in interface 10, section 11, whose table names exactly these rows
/// (`tests/added_one_place.rs`); the handler reads the argument (detailed design 11, "What flo2-core adds to a
/// reflow2 tool").
///
/// `plan_epoch`'s `steps` (2026-12-16; increment "increments have teeth", step 2): an increment's steps, each a
/// record of the design with the steps it needs first.
///
/// `scheduled_for` on the four tools that accept a requirement or a decision (2026-12-17; increment "increments
/// have teeth", step 7): the open increment the accepted record goes to. The four rows hold one description,
/// [`SCHEDULED_FOR`].
///
/// `export_graph`'s `words_and_answer_stamps` (2026-12-17; increment "a change leaves something owed", step 1):
/// with `stamps`, the export also carries the two times flo2-core keeps beside a record and reflow2 does not.
///
/// `snapshot_before_change`'s `rationale` (2026-12-23): why the change is made, as `add_change_event` takes it.
///
/// `add_capability`'s `coverage`, and `does_not_show` on the two tools that record a check's run (2026-12-23; the
/// owner's word that a part is never read as the whole). The two rows of the second hold one description,
/// [`DOES_NOT_SHOW`].
///
/// `record_finding`'s `root_cause` (2026-12-28; the owner's word that a defect is refused until it says whether its cause
/// was looked for).
///
/// `add_change_event`'s `finishes` (2026-12-28; increment "several sessions work one plan without losing each other's
/// work", step 2): the steps of an increment the change finishes.
///
/// `graph_report`'s `page` (2026-12-28; increment "a hub on one machine is read whole, linked and seen", step 3): a page that
/// shows the design and those it pins.
///
/// `reconcile_artifacts`' `source` (2026-12-28; increment "a thing is written once in the design it is about", part 4): which
/// version of its source the design describes, and what changed since.
///
/// `add_constraint`'s `calculation` and `add_decision`'s `calculations` (2026-12-31; increment "a decision shows what it
/// rests on and what undoing it costs"): a number worked out in the call that saves it, its calculation kept. And
/// `add_decision`'s `if_undone` (the same increment, step 5): what the person said of undoing it.
///
/// `add_requirement`'s `rationale` (2026-12-31; increment "what stops being true is seen", step 1): why the need exists. And
/// `add_decision`'s `moves_schema_to` (the same increment, step 4): the owner's word that a design may hold a risk.
///
/// `last_written` on `get_node` and `export_graph` (2027-01-01; increment "the rules of the two templates not yet met", rule
/// T2): who a record and a link was last written for, and through which agent.
///
/// `export_graph`'s `format` (2027-01-01; increment "a design goes to and from SysML, and is shown by concern", step 2): the
/// design as SysML version 2 text.
pub const ADDED: &[(&str, &str, &str)] = &[
    PLAN_EPOCH_STEPS,
    CALCULATION,
    CALCULATIONS,
    IF_UNDONE,
    MOVES_SCHEMA_TO,
    ("add_decision", "scheduled_for", SCHEDULED_FOR),
    ("add_requirement", "scheduled_for", SCHEDULED_FOR),
    ("set_decision_status", "scheduled_for", SCHEDULED_FOR),
    ("set_requirement_status", "scheduled_for", SCHEDULED_FOR),
    EXPORT_GRAPH_WORDS_AND_ANSWER_STAMPS,
    EXPORT_GRAPH_LAST_WRITTEN,
    EXPORT_GRAPH_FORMAT,
    GET_NODE_LAST_WRITTEN,
    SNAPSHOT_BEFORE_CHANGE_RATIONALE,
    ADD_REQUIREMENT_RATIONALE,
    ADD_CAPABILITY_COVERAGE,
    ("add_verification", "does_not_show", DOES_NOT_SHOW),
    ("set_verification_status", "does_not_show", DOES_NOT_SHOW),
    RECORD_FINDING_ROOT_CAUSE,
    ADD_CHANGE_EVENT_FINISHES,
    GRAPH_REPORT_PAGE,
    RECONCILE_ARTIFACTS_SOURCE,
];

/// `reconcile_artifacts`' `source`, as a row of [`ADDED`]: the version of its source a design describes, and what changed since.
const RECONCILE_ARTIFACTS_SOURCE: (&str, &str, &str) = (
    "reconcile_artifacts",
    "source",
    concat!(
        r#"{"additionalProperties": false, "default": null, "description": "WHICH VERSION OF ITS SOURCE THIS "#,
        r#"DESIGN DESCRIBES, and what changed in the source since. The source is what the design was read from or "#,
        r#"is built into and that moves on without it: a repository, a set of drawings, a supplier's document. "#,
        r#"Nothing here opens it: you say what version it is at now and what changed. The reply says which version "#,
        r#"the design describes; with `changed`, which records those files stand behind, and which files no record "#,
        r#"knows. Use it before you rely on the design of something others change. Pass it alone. flo2-core's own: "#,
        r#"reflow2 0.105.0 does not take it.", "properties": {"version": {"description": "The version the source "#,
        r#"is at now, whole, as the source names it: a commit, an issue of a drawing set, the date of a "#,
        r#"document.", "type": "string"}, "name": {"default": null, "description": "What the source is called. "#,
        r#"Needed the first time, and where the design describes several.", "type": ["string", "null"]}, "#,
        r#""changed": {"default": null, "description": "Each file that changed from the version the design "#,
        r#"describes to this one, by the path or name the design registers it under: added, altered, taken away, "#,
        r#"and both names of one renamed. An empty list says nothing changed.", "items": {"type": "string"}, "#,
        r#""type": ["array", "null"]}, "describes": {"default": false, "description": "True once the design agrees "#,
        r#"with `version`: from now on it says it describes that one.", "type": "boolean"}}, "required": "#,
        r#"["version"], "type": ["object", "null"]}"#,
    ),
);

/// `graph_report`'s `page`, as a row of [`ADDED`]: one file that shows a design and those it pins.
const GRAPH_REPORT_PAGE: (&str, &str, &str) = (
    "graph_report",
    "page",
    concat!(
        r#"{"additionalProperties": false, "default": null, "description": "ONE PAGE FILE FOR A PERSON WHO DOES NOT RUN "#,
        r#"THIS: written on this machine, opened in any browser, fetching nothing. It shows this design and each design it "#,
        r#"pins, how they stand to one another, the parts of each, and which part is told in a design of its own; and, "#,
        r#"where `lists` asks, what is decided, required or ruled in each. The reply says what is on it. Whoever has the "#,
        r#"file reads all of it, so ask the person what goes on it first. The same call makes it again. Pass it alone. "#,
        r#"flo2-core's own: reflow2 0.105.0 does not take it.", "properties": {"path": {"description": "Where the page "#,
        r#"goes, as `hub.html`. An earlier page there is replaced; anything else there is not.", "type": "string"}, "#,
        r#""lists": {"default": [], "description": "What is listed of each design, in its own words: `decisions` in force, "#,
        r#"`requirements` a person accepted, `rules` and constraints; and `standing`, how each design stands: counts of what is open and owed in it, with "#,
        r#"no names. Left out, none: the picture and the parts alone.", "#,
        r#""items": {"enum": ["decisions", "requirements", "rules", "standing"], "type": "string"}, "type": "array"}, "leave_out": "#,
        r#"{"default": [], "description": "Ids to hold back: a design (all of it), a part (with what is in it), a decision, "#,
        r#"a requirement or a rule. One that is nothing on the page is refused, and nothing is written.", "items": "#,
        r#"{"type": "string"}, "type": "array"}}, "required": ["path"], "type": ["object", "null"]}"#,
    ),
);

/// `add_capability`'s `coverage`, as a row of [`ADDED`]: what a `satisfies` item of `draw_edges` takes, beside the
/// `satisfies` that draws the same link here.
const ADD_CAPABILITY_COVERAGE: (&str, &str, &str) = (
    "add_capability",
    "coverage",
    concat!(
        r#"{"#,
        r#"  "default": null,"#,
        r#"  "description": "HOW MUCH of the requirement `satisfies` names this capability covers: `full` (all of "#,
        r#"it), `partial`, or `planned` (a promise). Kept on the SATISFIES link, whatever else it holds kept with "#,
        r#"it. Left out, the link does not say, and the requirement reads as not said, not as delivered, once this "#,
        r#"is built and checked: say it only as the person said it. Refused without `satisfies`. flo2-core's own: "#,
        r#"reflow2 0.105.0 does not take it.","#,
        r#"  "enum": ["full", "partial", "planned", null],"#,
        r#"  "type": ["string", "null"]"#,
        r#"}"#,
    ),
);

/// `record_finding`'s `root_cause`, as a row of [`ADDED`]: whether the cause of a defect was looked for.
const RECORD_FINDING_ROOT_CAUSE: (&str, &str, &str) = (
    "record_finding",
    "root_cause",
    concat!(
        r#"{"additionalProperties": false, "default": null, "description": "WHETHER THE CAUSE WAS LOOKED FOR. "#,
        r#"Asked of a finding whose `fact_type` is `defect`, which is refused without it: `{looked_for: "#,
        r#"false}` when nobody has looked yet (kept, and owed in loop_status until somebody does), or "#,
        r#"`{looked_for: true, candidates: [...]}` once the `root-cause` skill's steps are walked, three "#,
        r#"candidates at least, each with the measurement that could have ruled it out and what came back. Any "#,
        r#"other finding may carry it. flo2-core's own: reflow2 0.105.0 does not take it.", "properties": "#,
        r#"{"looked_for": {"type": "boolean"}, "candidates": {"items": {"additionalProperties": false, "#,
        r#""properties": {"candidate": {"description": "One possible cause, in a sentence.", "type": "#,
        r#""string"}, "would_refute": {"description": "The measurement that could have ruled it out, and the "#,
        r#"result that would have.", "type": "string"}, "came_back": {"description": "What the measurement "#,
        r#"gave.", "type": "string"}, "standing": {"description": "`refuted`, `kept`, or `not_told_apart` from "#,
        r#"another.", "enum": ["refuted", "kept", "not_told_apart"], "type": "string"}}, "required": "#,
        r#"["candidate", "would_refute", "came_back", "standing"], "type": "object"}, "type": "array"}}, "#,
        r#""required": ["looked_for"], "type": ["object", "null"]}"#,
    ),
);

/// `add_change_event`'s `finishes`, as a row of [`ADDED`]: the steps of an increment the change finishes.
const ADD_CHANGE_EVENT_FINISHES: (&str, &str, &str) = (
    "add_change_event",
    "finishes",
    concat!(
        r#"{"default": null, "description": "THE STEPS THIS CHANGE FINISHES: items scheduled for an open increment, "#,
        r#"each by its id. The reply's `finishes` says whether each now reads done and, if not, what is missing. "#,
        r#"Nothing is marked: a step reads done by its evidence (a function built and checked, a check that passes, "#,
        r#"a decision accepted). An idea scheduled as a step reads done when what it `became`, scheduled with it, is "#,
        r#"delivered. Left out, the reply asks about the open steps this change touches. flo2-core's own: reflow2 "#,
        r#"0.105.0 does not take it.", "items": {"additionalProperties": false, "properties": {"item_id": "#,
        r#"{"description": "The step's id.", "type": "string"}, "became": {"default": [], "description": "For an "#,
        r#"idea (a Decision): the functions or requirements that carry it out. Each is linked to it and scheduled "#,
        r#"with it.", "items": {"type": "string"}, "type": "array"}}, "required": ["item_id"], "type": "object"}, "#,
        r#""type": ["array", "null"]}"#,
    ),
);

/// The published description of `does_not_show`, the same on both tools that record a check's run.
const DOES_NOT_SHOW: &str = concat!(
    r#"{"#,
    r#"  "default": null,"#,
    r#"  "description": "WHAT THIS CHECK DID NOT SHOW, in words: the cases not tried, the parts left as they were. "#,
    r#"Put it here and not only in `findings`, which nothing reads: a requirement that reads delivered on this "#,
    r#"check then says so, in every report that says what is delivered. Left out, what stands stays, a later "#,
    r#"passing run included, and the reply says so. Send an empty string when a run has shown all of it. "#,
    r#"flo2-core's own: reflow2 0.105.0 does not take it.","#,
    r#"  "type": ["string", "null"]"#,
    r#"}"#,
);

/// `snapshot_before_change`'s `rationale`, as a row of [`ADDED`]: the words of `add_change_event`'s where they fit.
const SNAPSHOT_BEFORE_CHANGE_RATIONALE: (&str, &str, &str) = (
    "snapshot_before_change",
    "rationale",
    concat!(
        r#"{"#,
        r#"  "default": null,"#,
        r#"  "description": "WHY the change is made: the reasoning, the lesson, what guards against it happening "#,
        r#"again. Kept on the ChangeEvent as its `rationale`, as add_change_event keeps it. OPTIONAL, and leaving "#,
        r#"it out is a true answer: absent means nobody said, nothing is written in its place, and it is never "#,
        r#"inferred from `change_type`. A ChangeEvent that is already there keeps the one it holds when this is "#,
        r#"left out. flo2-core's own: reflow2 0.105.0 does not take it.","#,
        r#"  "type": ["string", "null"]"#,
        r#"}"#,
    ),
);

/// `export_graph`'s `words_and_answer_stamps`, as a row of [`ADDED`].
const EXPORT_GRAPH_WORDS_AND_ANSWER_STAMPS: (&str, &str, &str) = (
    "export_graph",
    "words_and_answer_stamps",
    concat!(
        r#"{"#,
        r#"  "default": null,"#,
        r#"  "description": "WITH `stamps`, ALSO CARRY THE TWO STAMPS reflow2 DOES NOT KEEP: when each node's "#,
        r#"words (its full-text fields) last changed, and when it last answered (a file's checksum accepted, a "#,
        r#"check's run recorded), as `server_words_changed_at` and `server_answered_at` beside the two `stamps` "#,
        r#"carries, on each node that holds them. For a backup or a move that flo2-core reads back: `import_graph` "#,
        r#"here restores them as stamps. Off by default, so an export with `stamps` alone is the file reflow2 "#,
        r#"0.105.0 writes; reflow2 reading a file made with this would keep the two as ordinary properties. It "#,
        r#"has meaning only with `stamps`: given without it, nothing more is carried. flo2-core's own: reflow2 "#,
        r#"0.105.0 does not take it.","#,
        r#"  "type": ["boolean", "null"]"#,
        r#"}"#,
    ),
);

/// The published description of `scheduled_for`, the same on each of the four tools that take it.
const SCHEDULED_FOR: &str = concat!(
    r#"{"#,
    r#"  "default": null,"#,
    r#"  "description": "THE OPEN INCREMENT THIS GOES TO, by its id: when the call leaves the record at status "#,
    r#"`accepted`, it is scheduled for that increment in the same call (SCHEDULED_FOR, `modality` `expected`). "#,
    r#"Left out or empty, nothing is scheduled, and on a design with an open increment the reply's `increment` "#,
    r#"says once that the record is accepted and scheduled for nothing. Refused, with nothing written, when the "#,
    r#"call leaves another status or the id is not an open DesignEpoch (`planned`). flo2-core's own: reflow2 "#,
    r#"0.105.0 does not take it.","#,
    r#"  "type": ["string", "null"]"#,
    r#"}"#,
);

/// The shape of one calculation, the same on both tools that take one. `$result` is what each says of `result`.
macro_rules! calculation {
    ($result:literal, $needed:literal) => {
        concat!(
            r#""additionalProperties": false,"#,
            r#""properties": {"#,
            r#"  "formula": {"description": "Over the names of `inputs`: `capacity / draw`. Also ( ) + - * ^, `min`, "#,
            r#"`max`, `abs`, `round(x, 2)`, `convert(x, km)`. A number that has a unit or an origin is an input, not "#,
            r#"part of the formula.", "type": "string"},"#,
            r#"  "result": {"default": null, "description": ""#,
            $result,
            r#"", "type": ["string", "null"]},"#,
            r#"  "unit": {"default": null, "description": "The unit the answer is wanted in.", "type": ["string", "null"]},"#,
            r#"  "inputs": {"items": {"additionalProperties": false, "properties": {"#,
            r#"    "name": {"description": "What the formula calls it.", "type": "string"},"#,
            r#"    "from": {"default": null, "description": "The id of the quantity (a Constraint with a `limit`) or "#,
            r#"kept calculation whose number it is; the answer then follows it when it changes. In place of `value`, "#,
            r#"`unit` and `source`.", "type": ["string", "null"]},"#,
            r#"    "value": {"default": null, "description": "`5200 mAh`, or a number with `unit` beside it.", "#,
            r#""type": ["string", "number", "null"]},"#,
            r#"    "unit": {"default": null, "type": ["string", "null"]},"#,
            r#"    "source": {"default": null, "description": "Where the value came from: a data sheet, a measurement, "#,
            r#"who said it.", "type": ["string", "null"]}"#,
            r#"  }, "required": ["name"], "type": "object"}, "type": "array"}"#,
            r#"}, "required": ["#,
            $needed,
            r#"]"#
        )
    };
}

/// `export_graph`'s `last_written`, as a row of [`ADDED`].
const EXPORT_GRAPH_LAST_WRITTEN: (&str, &str, &str) = (
    "export_graph",
    "last_written",
    concat!(
        r#"{"default": null, "description": "ALSO CARRY WHO EACH NODE AND EDGE WAS LAST WRITTEN FOR, and through which "#,
        r#"agent, as `last_written` beside its properties, where that is known. For a backup or a move that flo2-core "#,
        r#"reads back: `import_graph` here keeps it, marked as brought in. It names people, so leave it out of a file "#,
        r#"others will read. Outside `content_hash`, which stays the same, and left out by a program that does not "#,
        r#"know it. flo2-core's own: reflow2 0.105.0 does not take it.", "type": ["boolean", "null"]}"#,
    ),
);

/// `export_graph`'s `format`, as a row of [`ADDED`].
const EXPORT_GRAPH_FORMAT: (&str, &str, &str) = (
    "export_graph",
    "format",
    concat!(
        r#"{"default": null, "description": "`sysml`: THE DESIGN AS SysML VERSION 2 TEXT, to hand to somebody who works "#,
        r#"in that language, with a `report` of everything left out or written in another form. Tell the person what it "#,
        r#"says. A hand-over and not a backup: `import_graph` does not read it. People's records stay out; the words "#,
        r#"of a record may still name somebody, and the report says which. With `path` the text goes to that file. "#,
        r#"Left out or `json`, the design's own document. flo2-core's own: reflow2 0.105.0 does not take it.", "#,
        r#""enum": ["json", "sysml", null], "type": ["string", "null"]}"#,
    ),
);

/// `get_node`'s `last_written`, as a row of [`ADDED`].
const GET_NODE_LAST_WRITTEN: (&str, &str, &str) = (
    "get_node",
    "last_written",
    concat!(
        r#"{"default": null, "description": "ALSO SAY WHO THE NODE WAS LAST WRITTEN FOR, and through which agent: "#,
        r#"`last_written`, `{for, through}`, beside its properties, and beside those of each edge `include_edges` "#,
        r#"lists. `unknown` where nobody was named; `brought_in` where an imported file said it. The last write that "#,
        r#"changed it, whatever tool made it: who a claim or a decision is credited to is its AUTHORED_BY edge. "#,
        r#"flo2-core's own: reflow2 0.105.0 does not take it.", "type": ["boolean", "null"]}"#,
    ),
);

/// `add_constraint`'s `calculation`, as a row of [`ADDED`].
const CALCULATION: (&str, &str, &str) = (
    "add_constraint",
    "calculation",
    concat!(
        r#"{"default": null, "description": "WORK THE LIMIT OUT, exactly and with units, in place of `limit`: the "#,
        r#"calculation is kept as an Artifact, which `limit_source` then names, and the number is worked out again, in the "#,
        r#"same write, whenever a quantity it takes changes. The reply's `worked_out` gives the number and the working. "#,
        r#"Refused, with nothing written, when units do not go together. Roots, statistics and lists are flo2-calc's. "#,
        r#"flo2-core's own: reflow2 0.105.0 does not take it.","#,
        calculation!("What the answer is called.", r#""formula""#),
        r#","type": ["object", "null"]}"#,
    ),
);

/// `add_decision`'s `calculations`, as a row of [`ADDED`].
const CALCULATIONS: (&str, &str, &str) = (
    "add_decision",
    "calculations",
    concat!(
        r#"{"default": null, "description": "THE NUMBERS THIS DECISION RESTS ON, worked out here, exactly and with units, "#,
        r#"instead of beforehand: each calculation is kept as an Artifact that DOCUMENTS the decision, and is worked out "#,
        r#"again whenever a quantity it takes changes. The reply's `worked_out` gives each number and its working. Refused, "#,
        r#"with nothing written, when units do not go together. Roots, statistics and lists are flo2-calc's. flo2-core's "#,
        r#"own: reflow2 0.105.0 does not take it.","#,
        r#""items": {"#,
        calculation!(
            "What the number is called: `flight_time`. Sent again under this name, it is worked out anew.",
            r#""formula", "result""#
        ),
        r#","type": "object"},"type": ["array", "null"]}"#,
    ),
);

/// `add_requirement`'s `rationale`, as a row of [`ADDED`]: why the need exists.
const ADD_REQUIREMENT_RATIONALE: (&str, &str, &str) = (
    "add_requirement",
    "rationale",
    concat!(
        r#"{"default": null, "description": "WHY THIS IS WANTED, in the words of whoever wants it: what goes wrong without it, "#,
        r#"or what it makes possible. Later, when it is in the way of something, this is what says whether it may go. Ask for "#,
        r#"it, and never make one up: left out, nothing is written and `loop_status` counts it once the requirement is "#,
        r#"accepted. flo2-core's own: reflow2 0.105.0 does not take it.", "type": ["string", "null"]}"#,
    ),
);

/// `add_decision`'s `if_undone`, as a row of [`ADDED`]: what the person said of undoing a decision that much rests on.
const IF_UNDONE: (&str, &str, &str) = (
    "add_decision",
    "if_undone",
    concat!(
        r#"{"additionalProperties": false, "default": null, "description": "WHAT THE PERSON SAID OF UNDOING IT, in their own "#,
        r#"words, kept with the decision. A write that settles a decision five or more built things or other decisions rest "#,
        r#"directly on is refused until this is asked: if it is wrong, what does undoing it cost, and is that capped; if it "#,
        r#"is right, how far does it go. Never answered for them. flo2-core's own: reflow2 0.105.0 does not take it.", "#,
        r#""properties": {"undoing_costs": {"default": null, "type": ["string", "null"]}, "capped": {"default": null, "#,
        r#""type": ["boolean", "null"]}, "if_right": {"default": null, "type": ["string", "null"]}, "rather_not_say": "#,
        r#"{"default": false, "description": "They were asked, and would rather not say.", "type": "boolean"}}, "type": "#,
        r#"["object", "null"]}"#,
    ),
);

/// `add_decision`'s `moves_schema_to`, as a row of [`ADDED`]: the owner's word that the design may hold what a later version
/// of the schema brings.
const MOVES_SCHEMA_TO: (&str, &str, &str) = (
    "add_decision",
    "moves_schema_to",
    concat!(
        r#"{"default": null, "description": "THE OWNER'S WORD THAT THIS DESIGN MAY HOLD WHAT A LATER VERSION OF THE SCHEMA "#,
        r#"BRINGS, by that version's number. Version 2 brings the Risk. Only for a design made before that version: a write "#,
        r#"it refuses names the version and what to ask the owner. With `status` `accepted` and the owner as `approver` the "#,
        r#"decision is the move; nothing already in the design changes, and it can be taken back until the first such record "#,
        r#"is written. Never said for them. flo2-core's own: reflow2 0.105.0 does not take it.", "format": "uint32", "#,
        r#""minimum": 1, "type": ["integer", "null"]}"#,
    ),
);

/// `plan_epoch`'s `steps`, as a row of [`ADDED`].
const PLAN_EPOCH_STEPS: (&str, &str, &str) = (
    "plan_epoch",
    "steps",
    concat!(
        r#"{"#,
        r#"  "default": null,"#,
        r#"  "description": "THE INCREMENT'S STEPS: each a record of this design that is already there "#,
        r#"(a Requirement, Capability, Question, Verification or Decision), given by its id with the "#,
        r#"steps it needs first. Each is scheduled for this increment in this call (SCHEDULED_FOR), "#,
        r#"and each need is drawn from the step to the step it needs first (DEPENDS_ON), so an "#,
        r#"increment is not planned as a list in prose. Every step is checked before anything is "#,
        r#"written, and one refusal names every problem. A step already scheduled here keeps its "#,
        r#"claim. The reply's `plan` says what was scheduled, the needs drawn, how many items the "#,
        r#"increment holds and its critical path, the longest chain of needs. Left out or empty, the "#,
        r#"increment is planned as before, and `plan` says what it holds. flo2-core's own: reflow2 "#,
        r#"0.105.0 does not take it.","#,
        r#"  "items": {"#,
        r#"    "additionalProperties": false,"#,
        r#"    "description": "One step of an increment, for `plan_epoch`'s `steps`.","#,
        r#"    "properties": {"#,
        r#"      "item_id": {"#,
        r#"        "description": "The record that is the step: a Requirement, Capability, Question, "#,
        r#"Verification or Decision that is already there. Make it with its own tool first.","#,
        r#"        "type": "string""#,
        r#"      },"#,
        r#"      "item_type": {"#,
        r#"        "default": null,"#,
        r#"        "description": "The record's type. Optional: worked out from the id. Needed only "#,
        r#"when more than one type holds the id.","#,
        r#"        "type": ["#,
        r#"          "string","#,
        r#"          "null""#,
        r#"        ]"#,
        r#"      },"#,
        r#"      "modality": {"#,
        r#"        "default": null,"#,
        r#"        "description": "`expected` (a plan, the default) or `required` (an obligation whose "#,
        r#"miss at arrival is a violation). Left out for a step already scheduled here, the claim "#,
        r#"keeps the one it has.","#,
        r#"        "enum": ["#,
        r#"          "expected","#,
        r#"          "required","#,
        r#"          null"#,
        r#"        ],"#,
        r#"        "type": ["#,
        r#"          "string","#,
        r#"          "null""#,
        r#"        ]"#,
        r#"      },"#,
        r#"      "needs": {"#,
        r#"        "default": null,"#,
        r#"        "description": "The steps this one needs first, by id: each another step of this "#,
        r#"call, or an item already scheduled for this increment.","#,
        r#"        "items": {"#,
        r#"          "type": "string""#,
        r#"        },"#,
        r#"        "type": ["#,
        r#"          "array","#,
        r#"          "null""#,
        r#"        ]"#,
        r#"      }"#,
        r#"    },"#,
        r#"    "required": ["#,
        r#"      "item_id""#,
        r#"    ],"#,
        r#"    "type": "object""#,
        r#"  },"#,
        r#"  "type": ["#,
        r#"    "array","#,
        r#"    "null""#,
        r#"  ]"#,
        r#"}"#,
    ),
);

/// Arguments flo2-core adds to every tool that writes, each `(argument, the argument's published description as
/// JSON text)`, and no tool: a row is put among the arguments of every entry whose mark says it writes, after
/// [`ADDED`], so a tool that writes cannot be served without it and a tool that reads cannot be served with it
/// (detailed design 11, "An addition on every write"). A row is optional and its words end with [`ADDED_MARK`],
/// as a row of `ADDED` does. No handler reads it: it is one of `callpath`'s general arguments, taken out at stage 2
/// as `echo` is. The table "The additions on every write" of interface 10, section 11, names exactly these rows
/// (`tests/added_one_place.rs`).
///
/// `working_on` (2026-12-16; increment "increments have teeth", step 3): which open increment the session is
/// working on. Its words are short, since every client's tool list holds them once for each tool that writes; what
/// they leave out is in interface 10, section 11.
///
/// `as_read` (2026-12-28; increment "several sessions work one plan without losing each other's work", step 1): the
/// marks of the records the write rests on, as the caller read them ([`crate::as_read`]).
pub const ADDED_ON_EVERY_WRITE: &[(&str, &str)] = &[
    (
        crate::increment::ARGUMENT,
        concat!(
            r#"{"#,
            r#"  "default": null,"#,
            r#"  "description": "THE INCREMENT THIS SESSION IS WORKING ON: an open DesignEpoch's id, kept for its "#,
            r#"later writes; empty clears it. flo2-core's own: reflow2 0.105.0 does not take it.","#,
            r#"  "type": ["string", "null"]"#,
            r#"}"#,
        ),
    ),
    (
        crate::as_read::ARGUMENT,
        concat!(
            r#"{"#,
            r#"  "additionalProperties": {"type": "string"},"#,
            r#"  "default": null,"#,
            r#"  "description": "{id: the `as_read` a read gave}: refused if that record changed since, so nobody's "#,
            r#"work is overwritten unseen. flo2-core's own: reflow2 0.105.0 does not take it.","#,
            r#"  "type": ["object", "null"]"#,
            r#"}"#,
        ),
    ),
];

/// Arguments reflow2 requires and flo2-core does not, each `(tool, argument)`. The handler says when one is needed after
/// all. `external_dependency` (2026-12-31; field F-006): a pin already here is declared again by its `id` alone.
const NOT_REQUIRED: &[(&str, &str)] = &[
    ("external_dependency", "name"),
    ("external_dependency", "source"),
    ("external_dependency", "version"),
];

/// Every description in an entry's arguments, each to be edited in place.
pub(crate) fn descriptions_in<'a>(map: &'a mut Map<String, Value>, out: &mut Vec<&'a mut String>) {
    for (key, value) in map.iter_mut() {
        match value {
            Value::String(text) if key == "description" => out.push(text),
            Value::Object(inner) => descriptions_in(inner, out),
            Value::Array(items) => {
                for item in items {
                    if let Value::Object(inner) = item {
                        descriptions_in(inner, out);
                    }
                }
            }
            _ => {}
        }
    }
}

/// An entry with `NOT_TAKEN` left out, `NOT_REQUIRED` no longer required, `EDITS` and then `OWN_NAME` made, `ADDED` put in and, on a tool that writes,
/// `ADDED_ON_EVERY_WRITE` put in, in that order.
fn edited(mut entry: Entry) -> Entry {
    for (_, argument) in NOT_TAKEN.iter().filter(|(t, _)| *t == entry.name) {
        if let Some(Value::Object(properties)) = entry.input_schema.get_mut("properties") {
            properties.remove(*argument);
        }
    }
    if let Some(Value::Array(required)) = entry.input_schema.get_mut("required") {
        let tool = entry.name.as_str();
        required.retain(|r| {
            !NOT_REQUIRED
                .iter()
                .any(|(t, argument)| *t == tool && r.as_str() == Some(argument))
        });
    }
    let edits: Vec<&(&str, &str, &str)> = EDITS
        .iter()
        .chain(OWN_NAME)
        .filter(|(t, _, _)| *t == entry.name)
        .collect();
    if !edits.is_empty() {
        let mut texts = vec![&mut entry.description];
        descriptions_in(&mut entry.input_schema, &mut texts);
        if let Some(output) = entry.output_schema.as_mut() {
            descriptions_in(output, &mut texts);
        }
        for text in texts {
            for (_, reflow2s, ours) in &edits {
                if text.contains(reflow2s) {
                    *text = text.replace(reflow2s, ours);
                }
            }
        }
    }
    for (_, argument, description) in ADDED.iter().filter(|(t, _, _)| *t == entry.name) {
        let description: Value = serde_json::from_str(description)
            .expect("an added argument's description is JSON, which this module's tests hold");
        // A tool that takes no argument holds no list of them until one is added.
        let properties = entry
            .input_schema
            .entry("properties")
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(properties) = properties {
            properties.insert((*argument).to_string(), description);
        }
    }
    if entry.access() == Access::Writes {
        for (argument, description) in ADDED_ON_EVERY_WRITE {
            let description: Value = serde_json::from_str(description).expect(
                "an argument added on every write is described in JSON, which this module's tests hold",
            );
            let properties = entry
                .input_schema
                .entry("properties")
                .or_insert_with(|| Value::Object(Map::new()));
            if let Value::Object(properties) = properties {
                properties.insert((*argument).to_string(), description);
            }
        }
    }
    entry
}

/// reflow2 0.105.0's words for `member`, as its hub's listing declares the argument on every tool
/// (`reflow2-mcp/src/service/view.rs`, `MEMBER_DESCRIPTION` and `declare_member`).
const MEMBER_AS_REFLOW2_SAYS: &str = "THROUGH A HUB'S ADDRESS ONLY: the graph_id of one design of this hub's view (a \
     member, or the hub itself) to run this tool on, alone. It reaches every tool, the ones that take no node id \
     included (loop_status, detect_gaps with no scope, describe_schema, get_skill, claim_region, usage_report …), and \
     a search or scan then covers that design only. Ids in the reply carry the design's graph_id as a prefix \
     ('<graph_id>:<id>'). Omit it and the call routes by the '<graph_id>:' prefix on the ids it names, or, naming \
     none, a read runs over every design in the view.";

/// Where reflow2's words for `member` name a tool flo2-core does not keep, flo2-core's words: `usage_report` is left
/// out of the tools they list, as [`EDITS`] does in a tool's own words (interface 10, rule 7 and section 8). Found
/// exactly once, which this module's tests hold.
const MEMBER_EDIT: (&str, &str) = (", usage_report …)", " …)");

/// The description of `member` a hub's list serves: reflow2's type and default, and its words with [`MEMBER_EDIT`].
fn member_argument() -> Value {
    let mut argument = Map::new();
    argument.insert("default".into(), Value::Null);
    argument.insert(
        "description".into(),
        Value::String(MEMBER_AS_REFLOW2_SAYS.replace(MEMBER_EDIT.0, MEMBER_EDIT.1)),
    );
    argument.insert(
        "type".into(),
        Value::Array(vec![
            Value::String("string".into()),
            Value::String("null".into()),
        ]),
    );
    Value::Object(argument)
}

const LIST_JSON: &str = include_str!("../list.json");

/// Whether a tool reads or writes (interface 7, section 2: always stated).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// The tool is handed a read view.
    Reads,
    /// The tool is handed a write batch.
    Writes,
}

/// One tool's entry, as reflow2 0.105.0 served it. A key of `list.json` it does not hold fails the build's first
/// read of the list, so nothing reflow2 published is dropped unseen.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The tool's name.
    pub name: String,
    /// Its title.
    #[serde(default)]
    pub title: Option<String>,
    /// Its description.
    pub description: String,
    /// Its marks (`readOnlyHint`, `destructiveHint`, ...).
    #[serde(default)]
    pub annotations: Map<String, Value>,
    /// Its arguments, in the form they are checked.
    #[serde(rename = "inputSchema")]
    pub input_schema: Map<String, Value>,
    /// The settling declaration and any other `_meta` reflow2 served.
    #[serde(rename = "_meta", default)]
    pub meta: Option<Map<String, Value>>,
    /// The shape of its reply, where reflow2 published one: `search_design` alone of the 76. Served as captured;
    /// until build 6, step 6, it was read and then dropped from the list.
    #[serde(rename = "outputSchema", default)]
    pub output_schema: Option<Map<String, Value>>,
}

impl Entry {
    /// Reads or writes, from the read-only mark reflow2 serves on every tool.
    pub fn access(&self) -> Access {
        match self.annotations.get("readOnlyHint") {
            Some(Value::Bool(true)) => Access::Reads,
            _ => Access::Writes,
        }
    }

    /// The entry as reflow2 served it: the arguments with the aliases the check reads taken out
    /// (choice L1: captured in the checked form, served with the aliases taken out).
    pub fn as_served(&self) -> Value {
        let mut out = Map::new();
        if let Some(meta) = &self.meta {
            out.insert("_meta".into(), Value::Object(meta.clone()));
        }
        out.insert(
            "annotations".into(),
            Value::Object(self.annotations.clone()),
        );
        out.insert(
            "description".into(),
            Value::String(self.description.clone()),
        );
        out.insert(
            "inputSchema".into(),
            Value::Object(crate::arguments::strip_internal(&self.input_schema)),
        );
        out.insert("name".into(), Value::String(self.name.clone()));
        if let Some(output) = &self.output_schema {
            out.insert("outputSchema".into(), Value::Object(output.clone()));
        }
        if let Some(title) = &self.title {
            out.insert("title".into(), Value::String(title.clone()));
        }
        Value::Object(out)
    }

    /// The entry as a hub's list serves it: [`Entry::as_served`] with `member` among its arguments, as reflow2
    /// 0.105.0's hub listing declares it on every tool, a tool that takes no argument included; nothing else differs
    /// (choice L2; interface 10, rule 3).
    pub fn as_served_on_a_hub(&self) -> Value {
        let mut out = self.as_served();
        if let Some(Value::Object(schema)) = out.get_mut("inputSchema") {
            // A tool that takes no argument holds no list of them until `member` is put in.
            let properties = schema
                .entry("properties")
                .or_insert_with(|| Value::Object(Map::new()));
            if let Value::Object(properties) = properties {
                properties.insert(MEMBER.into(), member_argument());
            }
        }
        out
    }
}

/// The tools a read or a write of which never leaves a hub's own design unless the call names a member (interface 8,
/// rule 8): those of reflow2 0.105.0's `NOT_VIEWED` (`reflow2-mcp/src/service/view.rs`) that are among the 76. Each
/// acts on one design's own affairs (its record written or read whole, its releases, who holds what on it, seats),
/// names its other design itself, or answers the same on every design (served text).
const STAYS_ON_THE_HUB: &[&str] = &[
    "export_graph",
    "import_graph",
    "add_release",
    "release_includes_all",
    "claim_region",
    "release_claim",
    "mint_seat",
    "get_instructions",
    "get_skill",
    "find_tools",
    "describe_schema",
    "send_to_design",
    "receive_from_design",
];

impl Entry {
    /// Whether the tool stays on a hub's own design unless the call names a member; otherwise a read of it runs on
    /// every design of the hub, and a write lands in the hub's own (interface 7, section 2; interface 8, rule 8).
    pub fn stays_on_the_hub(&self) -> bool {
        STAYS_ON_THE_HUB.contains(&self.name.as_str())
    }
}

#[derive(Deserialize)]
struct ListFile {
    tools: Vec<Entry>,
}

/// Every one of the 76 entries captured from reflow2 0.105.0, in the order it served them, with `NOT_TAKEN` left
/// out, `EDITS` and `OWN_NAME` made, `ADDED` put in and, on each tool that writes, `ADDED_ON_EVERY_WRITE` put in.
pub fn captured() -> &'static [Entry] {
    static LIST: OnceLock<Vec<Entry>> = OnceLock::new();
    LIST.get_or_init(|| as_captured().into_iter().map(edited).collect())
}

/// The 76 entries exactly as list.json holds them.
fn as_captured() -> Vec<Entry> {
    serde_json::from_str::<ListFile>(LIST_JSON)
        .expect("list.json is reflow2 0.105.0's served list, checked by this crate's tests")
        .tools
}

/// The captured entry of one tool.
pub fn captured_entry(name: &str) -> Option<&'static Entry> {
    captured().iter().find(|e| e.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_edit_finds_reflow2s_words_once_in_its_tool_and_changes_nothing_else() {
        let reflow2s = as_captured();
        for (tool, words, ours) in EDITS {
            let mut entry = reflow2s
                .iter()
                .find(|e| e.name == *tool)
                .unwrap_or_else(|| panic!("{tool} is not one of the 76"))
                .clone();
            let mut texts = vec![&mut entry.description];
            descriptions_in(&mut entry.input_schema, &mut texts);
            if let Some(output) = entry.output_schema.as_mut() {
                descriptions_in(output, &mut texts);
            }
            let found: usize = texts.iter().map(|t| t.matches(words).count()).sum();
            assert_eq!(found, 1, "{tool}: {words:?} is found {found} times");
            assert_ne!(words, ours, "{tool}: an edit that changes nothing");
        }
        // Its own name is put in after those, and is all that changes then.
        for (tool, words, ours) in OWN_NAME {
            let entry = reflow2s.iter().find(|e| e.name == *tool);
            let mut entry = entry
                .unwrap_or_else(|| panic!("{tool} is not one of the 76"))
                .clone();
            let mut texts = vec![&mut entry.description];
            descriptions_in(&mut entry.input_schema, &mut texts);
            let found: usize = texts.iter().map(|t| t.matches(words).count()).sum();
            assert_eq!(found, 1, "{tool}: {words:?} is found {found} times");
            let back = ours
                .replace("flo2-core or reflow2", "reflow2")
                .replace("flo2-core", "reflow2");
            assert_eq!(back, *words, "{tool}: more than the name is changed");
            assert_ne!(words, ours, "{tool}: an edit that changes nothing");
        }
        // With the three tables laid over it, an entry's name, title, marks and settling declaration are reflow2's;
        // so is everything about its arguments but the arguments themselves, the required ones included; its
        // arguments are reflow2's without those not taken and with exactly those added; and where no edit is made,
        // its description and each argument reflow2 offers are reflow2's.
        for (before, after) in reflow2s.iter().zip(captured()) {
            let tool = before.name.as_str();
            assert_eq!(before.name, after.name);
            assert_eq!(before.title, after.title);
            assert_eq!(before.annotations, after.annotations);
            assert_eq!(before.meta, after.meta);
            // `$defs` holds descriptions, which an edit may change; nothing else beside the arguments does.
            let around = |e: &Entry, defs: bool| -> Map<String, Value> {
                let mut schema = e.input_schema.clone();
                schema.remove("properties");
                if let Some(Value::Array(required)) = schema.get_mut("required") {
                    required.retain(|r| {
                        !NOT_REQUIRED
                            .iter()
                            .any(|(t, a)| *t == tool && r.as_str() == Some(a))
                    });
                }
                if !defs {
                    schema.remove("$defs");
                }
                schema
            };
            let edited = EDITS.iter().chain(OWN_NAME).any(|(t, _, _)| *t == tool);
            assert_eq!(around(before, !edited), around(after, !edited), "{tool}");
            // Two of the 76 take no argument and hold no list of them.
            let arguments = |e: &Entry| -> Map<String, Value> {
                e.input_schema
                    .get("properties")
                    .and_then(Value::as_object)
                    .cloned()
                    .unwrap_or_default()
            };
            let mut expected = arguments(before);
            for (_, argument) in NOT_TAKEN.iter().filter(|(t, _)| *t == tool) {
                assert!(
                    expected.remove(*argument).is_some(),
                    "{tool} offered {argument}"
                );
            }
            let mut ours = arguments(after);
            for (_, argument, _) in ADDED.iter().filter(|(t, _, _)| *t == tool) {
                assert!(
                    ours.remove(*argument).is_some(),
                    "{tool}: `{argument}` is added and is not among its arguments"
                );
            }
            // An argument added on every write is among a writing tool's arguments, and not among a reading one's.
            for (argument, _) in ADDED_ON_EVERY_WRITE {
                assert_eq!(
                    ours.remove(*argument).is_some(),
                    after.access() == Access::Writes,
                    "{tool}: `{argument}` is on every tool that writes and on no tool that reads"
                );
            }
            let names = |m: &Map<String, Value>| -> Vec<String> { m.keys().cloned().collect() };
            assert_eq!(names(&ours), names(&expected), "{tool}");
            if !edited {
                assert_eq!(before.output_schema, after.output_schema);
                assert_eq!(before.description, after.description);
                assert_eq!(ours, expected, "{tool}");
            }
        }
    }

    #[test]
    fn each_added_argument_is_one_reflow2_does_not_take_is_optional_and_says_it_is_flo2_cores_own()
    {
        let reflow2s = as_captured();
        let mut rows = std::collections::BTreeSet::new();
        for (tool, argument, description) in ADDED {
            assert!(
                rows.insert((tool, argument)),
                "`{argument}` of {tool} is added twice"
            );
            let before = reflow2s
                .iter()
                .find(|e| e.name == *tool)
                .unwrap_or_else(|| panic!("{tool} is not one of the 76"));
            // reflow2 reads no argument of this name: neither one it offers, nor another's alias.
            let offered = before.input_schema["properties"].as_object().unwrap();
            assert!(
                !offered.contains_key(*argument),
                "{tool}: reflow2 offers `{argument}`"
            );
            for (name, schema) in offered {
                let aliases = schema
                    .get(crate::arguments::ALIASES)
                    .and_then(Value::as_array);
                assert!(
                    !aliases
                        .into_iter()
                        .flatten()
                        .any(|a| a.as_str() == Some(*argument)),
                    "{tool}: `{argument}` is an alias of reflow2's `{name}`"
                );
            }
            // Its text is the description of one argument, whose words end with the mark of an addition.
            let description: Value = serde_json::from_str(description)
                .unwrap_or_else(|e| panic!("{tool}: `{argument}` is not JSON: {e}"));
            let description = description.as_object().unwrap_or_else(|| {
                panic!("{tool}: `{argument}` is not one argument's description")
            });
            assert!(description.contains_key("type"), "{tool}: `{argument}`");
            let words = description["description"].as_str().unwrap();
            assert!(
                words.ends_with(ADDED_MARK),
                "{tool}: the words of `{argument}` do not end with {ADDED_MARK:?}"
            );
            // It is shown, as written, and it is not required.
            let after = captured_entry(tool).unwrap();
            assert_eq!(
                after.input_schema["properties"][*argument],
                Value::Object(description.clone())
            );
            assert_eq!(
                after.as_served()["inputSchema"]["properties"][*argument]["description"],
                words
            );
            let required = |e: &Entry| e.input_schema.get("required").cloned();
            assert_eq!(required(after), required(before), "{tool}");
            assert!(
                !required(after)
                    .as_ref()
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .any(|r| r.as_str() == Some(*argument)),
                "{tool}: `{argument}` is required"
            );
        }
        // No argument reflow2 offers says it is flo2-core's own.
        for entry in &reflow2s {
            assert!(
                !Value::Object(entry.input_schema.clone())
                    .to_string()
                    .contains(ADDED_MARK),
                "{}",
                entry.name
            );
        }
    }

    #[test]
    fn an_argument_added_on_every_write_is_on_each_writing_tool_alike_and_on_no_reading_one() {
        let reflow2s = as_captured();
        let mut rows = std::collections::BTreeSet::new();
        for (argument, description) in ADDED_ON_EVERY_WRITE {
            assert!(rows.insert(argument), "`{argument}` is added twice");
            assert!(
                !ADDED.iter().any(|(_, a, _)| a == argument),
                "`{argument}` is also a row of ADDED"
            );
            // reflow2 reads no argument of this name on any of the 76: neither one it offers, nor another's alias.
            for before in &reflow2s {
                let Some(offered) = before
                    .input_schema
                    .get("properties")
                    .and_then(Value::as_object)
                else {
                    continue;
                };
                assert!(
                    !offered.contains_key(*argument),
                    "{}: reflow2 offers `{argument}`",
                    before.name
                );
                for (name, schema) in offered {
                    let aliases = schema
                        .get(crate::arguments::ALIASES)
                        .and_then(Value::as_array);
                    assert!(
                        !aliases
                            .into_iter()
                            .flatten()
                            .any(|a| a.as_str() == Some(*argument)),
                        "{}: `{argument}` is an alias of reflow2's `{name}`",
                        before.name
                    );
                }
            }
            // Its text is the description of one argument, whose words end with the mark of an addition.
            let description: Value = serde_json::from_str(description)
                .unwrap_or_else(|e| panic!("`{argument}` is not JSON: {e}"));
            let description = description
                .as_object()
                .unwrap_or_else(|| panic!("`{argument}` is not one argument's description"));
            assert!(description.contains_key("type"), "`{argument}`");
            let words = description["description"].as_str().unwrap();
            assert!(
                words.ends_with(ADDED_MARK),
                "the words of `{argument}` do not end with {ADDED_MARK:?}"
            );
            // Every tool that writes shows it as written and does not require it; no tool that reads shows it.
            let (mut writing, mut reading) = (0, 0);
            for (before, after) in reflow2s.iter().zip(captured()) {
                let shown = after
                    .input_schema
                    .get("properties")
                    .and_then(|p| p.get(*argument));
                if after.access() == Access::Writes {
                    writing += 1;
                    assert_eq!(
                        shown,
                        Some(&Value::Object(description.clone())),
                        "{}",
                        after.name
                    );
                    assert_eq!(
                        after.as_served()["inputSchema"]["properties"][*argument]["description"],
                        words,
                        "{}",
                        after.name
                    );
                } else {
                    reading += 1;
                    assert_eq!(shown, None, "{}: a tool that reads", after.name);
                }
                let required = |e: &Entry| e.input_schema.get("required").cloned();
                if !NOT_REQUIRED.iter().any(|(t, _)| *t == after.name) {
                    assert_eq!(required(after), required(before), "{}", after.name);
                }
                assert!(
                    !required(after)
                        .as_ref()
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .any(|r| r.as_str() == Some(*argument)),
                    "{}: `{argument}` is required",
                    after.name
                );
            }
            assert_eq!(
                (writing, reading),
                (53, 23),
                "of the 76, 53 write and 23 read"
            );
        }
    }

    #[test]
    fn what_the_arguments_added_on_every_write_add_to_the_list_as_served_is_counted() {
        // Interface 10, section 11, choice 15, says the number: the list as a client is served it, with the rows of
        // `ADDED_ON_EVERY_WRITE` and without them, as the bytes of its JSON.
        let size = |entries: &[Entry]| -> usize {
            entries
                .iter()
                .map(|e| e.as_served().to_string().len())
                .sum()
        };
        let with: Vec<Entry> = captured().to_vec();
        let without: Vec<Entry> = with
            .iter()
            .cloned()
            .map(|mut e| {
                if let Some(Value::Object(properties)) = e.input_schema.get_mut("properties") {
                    for (argument, _) in ADDED_ON_EVERY_WRITE {
                        properties.remove(*argument);
                    }
                }
                e
            })
            .collect();
        let writing = with.iter().filter(|e| e.access() == Access::Writes).count();
        let added = size(&with) - size(&without);
        assert_eq!(writing, 53);
        assert_eq!(
            added, 26_765,
            "the bytes `working_on` and `as_read` add to the list"
        );
        assert_eq!(
            added / writing,
            234 + 271,
            "to each entry of a tool that writes"
        );
        for (_, description) in ADDED_ON_EVERY_WRITE {
            let description: Value = serde_json::from_str(description).unwrap();
            let words = description["description"].as_str().unwrap().chars().count();
            assert!(words <= 170, "{words} characters, and 170 is the most");
        }
    }

    #[test]
    fn the_capture_holds_the_66_kept_tools_once_each() {
        let names: std::collections::BTreeSet<&str> =
            captured().iter().map(|e| e.name.as_str()).collect();
        assert_eq!(captured().len(), 76);
        assert_eq!(names.len(), 76);
        assert!(
            names.contains("add_requirement")
                && names.contains("get_node")
                && names.contains("draw_edges")
        );
        assert!(
            !names.contains("use_another_tool"),
            "the tool that calls another by name is not kept"
        );
    }

    #[test]
    fn the_capture_is_the_checked_form_and_the_served_form_strips_it() {
        let has = |v: &Value| v.to_string().contains("x-reflow2-");
        let checked: Vec<&str> = captured()
            .iter()
            .filter(|e| has(&Value::Object(e.input_schema.clone())))
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(
            checked.len(),
            22,
            "22 of the 76 take an alias or a name that is not a field: {checked:?}"
        );
        assert!(checked.contains(&"get_node"));
        for entry in captured() {
            assert!(
                !has(&entry.as_served()),
                "`{}` is served with an internal mark",
                entry.name
            );
        }
    }

    #[test]
    fn every_keyword_and_format_is_one_the_check_understands() {
        // reflow2 enforced this on its whole surface (`arguments.rs`): a schema construct the check
        // does not read cannot ship silently unchecked.
        use crate::arguments::{ANNOTATIONS, CHECKED, FORMATS};
        fn walk(v: &Value, at: &str, faults: &mut Vec<String>) {
            let Value::Object(map) = v else { return };
            for (key, sub) in map {
                match key.as_str() {
                    "properties" | "$defs" => {
                        if let Value::Object(children) = sub {
                            for (name, child) in children {
                                walk(child, &format!("{at}/{key}/{name}"), faults);
                            }
                        }
                    }
                    "items" | "additionalProperties" => walk(sub, &format!("{at}/{key}"), faults),
                    "format" => {
                        if !sub.as_str().is_some_and(|f| FORMATS.contains(&f)) {
                            faults.push(format!("{at}: format {sub}"));
                        }
                    }
                    k if CHECKED.contains(&k) || ANNOTATIONS.contains(&k) => {}
                    other => faults.push(format!("{at}: keyword `{other}`")),
                }
            }
        }
        let mut faults = Vec::new();
        for entry in captured() {
            walk(
                &Value::Object(entry.input_schema.clone()),
                &entry.name,
                &mut faults,
            );
        }
        assert!(faults.is_empty(), "the check does not read: {faults:?}");
    }

    #[test]
    fn a_hubs_form_is_the_plain_form_with_member_on_every_tool_and_nothing_else() {
        // reflow2's words for `member` are edited in one place, found once, and the edit changes them.
        assert_eq!(MEMBER_AS_REFLOW2_SAYS.matches(MEMBER_EDIT.0).count(), 1);
        let words = member_argument()["description"]
            .as_str()
            .unwrap()
            .to_string();
        assert_ne!(words, MEMBER_AS_REFLOW2_SAYS);
        assert!(!words.contains("usage_report"));
        assert!(words.contains("claim_region …)"));
        for entry in captured() {
            let plain = entry.as_served();
            let on_a_hub = entry.as_served_on_a_hub();
            // reflow2 offers no argument of that name on any of the 76, so nothing of a tool's own is covered.
            assert!(
                plain["inputSchema"]
                    .get("properties")
                    .and_then(|p| p.get(MEMBER))
                    .is_none(),
                "{} takes `member` of its own",
                entry.name
            );
            let mut taken = on_a_hub.clone();
            let schema = taken["inputSchema"].as_object_mut().unwrap();
            let properties = schema["properties"].as_object_mut().unwrap();
            assert_eq!(
                properties.remove(MEMBER),
                Some(member_argument()),
                "{}",
                entry.name
            );
            // A tool that takes no argument is given a list of them for `member` alone.
            if properties.is_empty() && plain["inputSchema"].get("properties").is_none() {
                schema.remove("properties");
            }
            assert_eq!(taken, plain, "{}", entry.name);
            // Optional: the required arguments are the plain form's.
            assert_eq!(
                on_a_hub["inputSchema"].get("required"),
                plain["inputSchema"].get("required"),
                "{}",
                entry.name
            );
        }
    }

    /// Interface 8, rule 8: of the 76, exactly reflow2's own stay on the hub. A tool that reads and names another
    /// design itself would, sent to every member, compare each with that same design: none that takes such an argument
    /// is left out, as reflow2's own test holds of its whole list.
    #[test]
    fn the_tools_that_stay_on_the_hub_are_reflow2s_and_every_one_is_served() {
        for name in STAYS_ON_THE_HUB {
            assert!(
                captured_entry(name).is_some(),
                "{name} is not one of the 76"
            );
        }
        // reflow2 0.105.0's `NOT_VIEWED`, whole.
        let reflow2s = "export_graph import_graph export_surface add_release release_includes release_includes_all \
                        release_report changelog_view claim_region release_claim claim_report mint_seat writes_for \
                        get_instructions get_skill list_skills find_tools find_skills describe_schema \
                        compare_designs compose_and_analyse describe_designs pair_designs seam_report fork_point \
                        merge_designs apply_merge certify_preservation analyze_alternatives send_to_design \
                        receive_from_design";
        for entry in captured() {
            assert_eq!(
                entry.stays_on_the_hub(),
                reflow2s.split_whitespace().any(|t| t == entry.name),
                "{}",
                entry.name
            );
            let names_another = |a: &&str| {
                entry
                    .input_schema
                    .get("properties")
                    .and_then(Value::as_object)
                    .is_some_and(|p| p.contains_key(*a))
            };
            let named = [
                "other_graph_id",
                "other_graph_ids",
                "base_graph_id",
                "base_path",
                "other_path",
                "ours_path",
                "theirs_path",
                "paths",
                "export_path",
                "design",
            ]
            .into_iter()
            .find(names_another);
            assert!(
                entry.access() == Access::Writes || entry.stays_on_the_hub() || named.is_none(),
                "{} reads, takes {named:?}, and would be sent to every member",
                entry.name
            );
        }
    }

    #[test]
    fn reads_and_writes_follow_reflow2s_read_only_mark() {
        assert_eq!(captured_entry("get_node").unwrap().access(), Access::Reads);
        assert_eq!(
            captured_entry("add_requirement").unwrap().access(),
            Access::Writes
        );
    }
}
