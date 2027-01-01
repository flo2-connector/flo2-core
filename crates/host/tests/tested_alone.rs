//! Which modules are tested alone: every module of docs/modules.md, each with the answer and what shows it.
//!
//! The owner's requirement of 2026-12-23: each module can be tested with stand-ins for every module it uses, on the
//! writing side as well as the reading side; a test lists every module and says for each whether it is; the list of
//! those that are not only gets shorter, and a new module is on it from its first change. The answers stand in the
//! two tables below, [`ALONE`] and [`NOT_YET`], and nothing in a table is taken at its word: each is held to what the
//! code says.
//!
//! **What is read.** A module needs the real code of a module below it when its own source names something of that
//! module which a test could not make for itself. So this file reads, by Rust's own tokens, every name of another
//! module that a module's source uses, in a path or in a `use`, and sorts each into two kinds:
//!
//! - **plain**: a trait, which a stand-in answers as well as the real thing; a value a test writes out itself; a
//!   constant; or a small function of its arguments alone that keeps nothing and reads no design. [`PLAIN`] lists
//!   them by module. `schema` is plain whole: it is data fixed when the program is built, and it uses nothing.
//! - **real**: everything else. A name on no list is real, so a new name is real until somebody says why it is not.
//!
//! **Tested alone** ([`ALONE`]) means all of this:
//!
//! - no real name stands in the module's source, except in the functions the table names, whose whole job is to open
//!   or hand back the real thing below; the module has another way in, which takes a stand-in;
//! - the test files the table names, which run its checks with nothing real below, name nothing real either, call
//!   none of those functions, and use a stand-in; a module that uses nothing has all its tests read;
//! - between them they ask every function the module offers, but for the ones the table lists. The functions are the
//!   ones the interface documents list, which `public_names.rs` holds equal to the code.
//!
//! **A joining file.** A module that asks many things of the real code below it may state them as one trait of its own,
//! and answer that trait with the real modules in one file, which the table names ([`Alone::joining_file`]). That file may
//! name anything real, and is held to this: each function in it is one ask handed on, a body of one expression that
//! chooses nothing, repeats nothing and fails nothing of itself, and beside them it may keep one place that is made empty;
//! no other file of the module names what the file makes or hands on, but the crate's root (`lib.rs`, which offers it, or
//! `main.rs`, where the program starts on it), and the default of a type parameter; and no test alone names any of it. So
//! what a test on stand-ins does not run is a list of asks, and nothing that could be wrong in a way it would not show.
//! A function of that trait is what the module asks, and not one it offers: it is known by being answered in both places, in
//! that file and in a stand-in of the tests alone, and one that is answered in the first only is held as any other is.
//!
//! **Not yet** ([`NOT_YET`]) names the modules below whose real code the module needs, and why. The test fails when
//! the module needs one more or one fewer, and when it needs none: then it is taken off the list, and its tests are
//! named in the other table. The list holds [`ALLOWED_NOT_YET`] modules and that number only goes down.
//!
//! **A program.** `host` is a program and offers no module anything, so no interface document lists its functions. Its own
//! are the ones its files make public, by file and name, and its tests alone are held to asking those.
//!
//! What this file cannot see: a method called on a value whose type is never named, and what a plain type's own
//! method does, but for the ones that read a design, which are listed by name ([`READS_A_DESIGN`]) and are real. A
//! function counts as asked when one of its name is called in those tests: which type it was called on is not read.
//! `store`'s stand-in holds the real in-memory store inside, with failures put in, and the stand-ins for
//! the results of `views` build and read with the functions of `views` itself: a module tested on them is tested with
//! no name of the real thing, not with none of its lines run.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

// =================================================================================================================
// The tables
// =================================================================================================================

/// A module that is tested alone, and what shows it.
struct Alone {
    module: &'static str,
    /// The functions that may name something real, by that name: they open the real thing below or hand it back.
    joins: &'static [(&'static str, &'static [&'static str])],
    /// The functions that go through one of those, so that no test alone may call them either.
    through_a_join: &'static [&'static str],
    /// The one file that answers the module's own trait with the real modules below, and decides nothing.
    joining_file: Option<&'static str>,
    /// The files of the crate whose tests run with nothing real below. Under `src/` the part built for tests is
    /// read. Empty for a module that uses no module: every test it has is then one.
    tests: &'static [&'static str],
    /// The functions the module offers that those tests do not ask.
    not_asked: &'static [&'static str],
}

const ALONE: &[Alone] = &[
    // They use no module, in their tests either.
    Alone {
        module: "store",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &[],
        not_asked: &[],
    },
    Alone {
        module: "schema",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &[],
        not_asked: &[],
    },
    Alone {
        module: "calc",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &[],
        not_asked: &[],
    },
    Alone {
        module: "skills",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &[],
        not_asked: &[],
    },
    // Its words and its settings, on `store`'s stand-in and in memory. What it hands on is tested alone where it is kept,
    // in the repository of shared modules.
    Alone {
        module: "graph",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &["tests/a_design_is_kept.rs", "src/words.rs"],
        not_asked: &[],
    },
    // On `graph`'s stand-in design and reader. No function of it opens anything: it is registered with a design, and
    // asked about a view, through the traits `graph` states for its consumers. `tests/the_real_design.rs` holds the
    // stand-in and the real design to the same answers, and the checks run on the real one over RocksDB too.
    Alone {
        module: "views",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &[
            "tests/common/mod.rs",
            "tests/a_design_that_fails.rs",
            "tests/derived_results.rs",
            "tests/list_of_changes.rs",
            "src/centrality.rs",
            "src/chains.rs",
            "src/discontinued.rs",
            "src/neighbours.rs",
            "src/network.rs",
            "src/stand_in.rs",
            "src/state.rs",
        ],
        not_asked: &[],
    },
    // On the stand-in design and reader of `graph` and the stand-in results of `views`; the index is its own, over
    // Tantivy, in every test. `tests/the_real_design.rs` holds the stand-ins and the real two to the same answers.
    Alone {
        module: "search",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &[
            "tests/common/mod.rs",
            "tests/a_design_that_fails.rs",
            "tests/left_out.rs",
            "tests/like_reflow2.rs",
            "tests/list_of_changes.rs",
            "tests/one_writer.rs",
            "tests/text_search.rs",
            "src/follow.rs",
            "src/hits.rs",
            "src/index.rs",
            "src/rebuild.rs",
        ],
        not_asked: &[],
    },
    // On the stand-in design, whose batch it writes through, the stand-in results of `views` and the stand-in for the one
    // ask it makes of the text index. No function of it opens anything. `tests/the_real_design.rs` runs the checks of
    // `tests/common/mod.rs` on the real three too and holds what they leave to be the same.
    Alone {
        module: "kinds",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &[
            "tests/common/mod.rs",
            "tests/alone.rs",
            "tests/built_reading.rs",
            "tests/handed_in.rs",
            "src/artifact/checksums.rs",
            "src/artifact/drift.rs",
            "src/artifact/register.rs",
            "src/calculation/tests.rs",
            "src/capability.rs",
            "src/change_event.rs",
            "src/claims.rs",
            "src/common/bulk.rs",
            "src/common/credit.rs",
            "src/common/definitions.rs",
            "src/common/described_source.rs",
            "src/common/fields.rs",
            "src/common/held_elsewhere.rs",
            "src/common/keep_prior.rs",
            "src/common/last_written.rs",
            "src/common/owners_word.rs",
            "src/common/pin.rs",
            "src/common/prose.rs",
            "src/common/resolve.rs",
            "src/common/who_acted.rs",
            "src/component.rs",
            "src/constraint.rs",
            "src/decision.rs",
            "src/decision/acknowledge.rs",
            "src/epoch.rs",
            "src/epoch/includes_all.rs",
            "src/finding.rs",
            "src/interface.rs",
            "src/project_start.rs",
            "src/question.rs",
            "src/requirement.rs",
            "src/requirement/handoff.rs",
            "src/testing.rs",
            "src/typed_links.rs",
            "src/typed_links/draw.rs",
            "src/typed_links/flow_step.rs",
            "src/typed_links/schedule.rs",
            "src/typed_links/spine.rs",
            "src/verification.rs",
            "src/verification/hypothesis_test.rs",
            "src/verification/record_test.rs",
            "src/verification/reconciled.rs",
        ],
        not_asked: &[],
    },
    // On the stand-in reader of `graph` and the stand-in kept results of `views`. It uses `kinds` too, and only for rules
    // that are handed what `checks` read itself (`src/reads.rs`), so nothing of `kinds` reads a design below it.
    // `src/reads/held_to_kinds.rs` holds what it reads for them to what `kinds` and `views` read for themselves.
    Alone {
        module: "checks",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &[
            "tests/asked_as_the_tools_ask.rs",
            "tests/a_function_built_with_no_requirement.rs",
            "tests/a_cause_not_looked_for_is_owed.rs",
            "tests/a_part_and_its_own_design.rs",
            "tests/what_is_drawn.rs",
            "tests/one_reply_never_says_two_things.rs",
            "tests/runs_on_stand_ins.rs",
            "tests/whether_it_looked.rs",
            "tests/delivery_handed_on.rs",
            "tests/the_reports_asked_alone.rs",
            "tests/shared/no_plans.rs",
            "tests/shared/one_thread.rs",
            "tests/unanswered_behind_a_source.rs",
            "tests/verification_and_validation_apart.rs",
            "tests/what_is_withdrawn_of_every_type_is_in_no_report.rs",
            "tests/what_nobody_wants_is_in_no_report.rs",
            "tests/what_may_belong_to_a_design_below.rs",
            "tests/a_number_with_no_origin.rs",
            "tests/what_a_records_text_names.rs",
            "tests/how_a_budget_stands.rs",
            "tests/what_rests_on_a_decision.rs",
            "tests/what_requirements_do_not_say.rs",
            "tests/what_may_go_wrong.rs",
            "tests/what_rested_on_a_belief.rs",
            "tests/what_a_failed_run_takes_back.rs",
            "tests/one_part_with_many_functions.rs",
            "tests/what_a_change_works_within.rs",
            "tests/work_in_other_parts.rs",
            "src/communities.rs",
            "src/defects/duplicate.rs",
            "src/defects/mod.rs",
            "src/defects/refused_by_schema.rs",
            "src/defects/structure.rs",
            "src/finding.rs",
            "src/reasoning/lines.rs",
            "src/reasoning/links.rs",
            "src/reasoning/memo.rs",
            "src/reasoning/mod.rs",
            "src/reasoning/rules.rs",
            "src/reasoning/says.rs",
            "src/reasoning/tests/as_walked.rs",
            "src/reasoning/tests/captured.rs",
            "src/reasoning/tests/change_costs.rs",
            "src/reasoning/tests/changes.rs",
            "src/reasoning/tests/circles.rs",
            "src/reasoning/tests/delivery.rs",
            "src/reasoning/tests/far.rs",
            "src/reasoning/tests/mod.rs",
            "src/reasoning/tests/objections.rs",
            "src/reasoning/tests/premises.rs",
            "src/reasoning/tests/reach.rs",
            "src/reasoning/tests/read_back.rs",
            "src/reasoning/tests/records.rs",
            "src/reasoning/tests/reflow2s_answers.rs",
            "src/reasoning/tests/reflow2s_changes.rs",
            "src/reasoning/tests/reflow2s_records.rs",
            "src/reasoning/tests/reflow2s_whole.rs",
            "src/reasoning/tests/refuted.rs",
            "src/reasoning/tests/rulings.rs",
            "src/reasoning/tests/steps.rs",
            "src/reasoning/tests/who_asks.rs",
            "src/reasoning/tests/whole.rs",
            "src/reasoning/tests/whole_costs.rs",
            "src/reasoning/tests/withdrawn.rs",
            "src/reasoning/truth.rs",
            "src/reports/gaps.rs",
            "src/reports/loop_status.rs",
            "src/reports/loop_status/follow_ups.rs",
            "src/reports/loop_status/kept_record.rs",
            "src/reports/loop_status/owed.rs",
            "src/reports/propagate/direction.rs",
            "src/reports/propagate/stale_wording.rs",
            "src/shown.rs",
            "src/size.rs",
        ],
        // What the reports ask of whoever reads the increments, which `planning` answers: the tests run on a stand-in's
        // answers, and `planning`'s hold the real ones.
        not_asked: &[
            "checks::plans::ReadsPlans::increments_now",
            "checks::plans::ReadsPlans::open_increments",
        ],
    },
    // On the stand-in design of `graph` and a stand-in for the trait `Below`, which holds what it asks of `checks` and
    // `kinds`: how each thing stands is what its record says (`tests/alone/stand_in.rs`). `src/as_it_runs.rs` answers that
    // trait with the real ones, and the tests beside `tests/alone` run every reading over them.
    Alone {
        module: "planning",
        joins: &[],
        through_a_join: &[],
        joining_file: Some("src/as_it_runs.rs"),
        tests: &[
            "tests/alone/main.rs",
            "tests/alone/left_unmarked.rs",
            "tests/alone/moved_sooner.rs",
            "tests/alone/stand_in.rs",
        ],
        not_asked: &[],
    },
    // On the stand-in design of `graph` and the stand-in results of `views`.
    Alone {
        module: "sysml",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &["tests/a_design_in_sysml.rs", "src/units.rs"],
        not_asked: &[],
    },
    // On the stand-in design, whose batch for an import it writes through. `import_asking` opens a real batch, asks what it
    // was handed to ask first, and hands the batch to
    // `import_into_batch`, which the tests ask. `tests/the_real_design.rs` holds an import into the real design and one into
    // the stand-in to the same answers.
    Alone {
        module: "exchange",
        joins: &[("graph::Design", &["import", "import_asking"])],
        through_a_join: &[],
        joining_file: None,
        tests: &[
            "tests/common/mod.rs",
            "tests/interface_11.rs",
            "tests/restated_from_reflow2.rs",
            "tests/two_exports_joined.rs",
            "tests/who_wrote_it_last.rs",
            "src/conversions.rs",
            "src/document.rs",
            "src/layout.rs",
        ],
        not_asked: &[],
    },
    // On a view of two lists and a stand-in for what the kinds say, both written in its own tests.
    Alone {
        module: "reconcile",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &[
            "src/lib.rs",
            "src/stand_in.rs",
            "src/changed/tests.rs",
            "src/files/tests.rs",
            "src/paths/tests.rs",
            "src/run/tests.rs",
        ],
        // `reconcile` asks these of its caller; the stand-in answers them.
        not_asked: &[
            "reconcile::WhatTheKindsSay::agree",
            "reconcile::WhatTheKindsSay::one_form",
        ],
    },
    // On the stand-in reader for a view, and stand-ins of its own tests for the rest: the finder `host` answers, the open
    // designs `tools` puts together, the export files, and the functions of `kinds` and `exchange` that `tools` hands in.
    // `crates/tools/tests/reflow2_pins.rs` and `crates/host/tests/reflow2_hub.rs` with the files beside it hold the same
    // rules to reflow2's answers over real designs.
    Alone {
        module: "hub",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &[
            "tests/alone/main.rs",
            "tests/alone/handed_over.rs",
            "tests/alone/picture.rs",
            "tests/alone/pins.rs",
            "tests/alone/places.rs",
            "tests/alone/replies.rs",
            "tests/alone/rests_on.rs",
            "tests/alone/stand_ins.rs",
            "tests/alone/tied.rs",
            "tests/alone/twice.rs",
            "tests/alone/walks.rs",
            "src/aim.rs",
            "src/clock.rs",
            "src/far.rs",
            "src/finder.rs",
            "src/together.rs",
        ],
        // What `places` and `twice` ask of an open design, which `tools` answers: the tests of both run on a stand-in's answers,
        // and `crates/host/tests/over_http.rs` holds the real ones.
        not_asked: &[
            "hub::place::SaysOfOthers::accepted",
            "hub::place::SaysOfOthers::called",
            "hub::place::SaysOfOthers::drawn",
            "hub::place::SaysOfOthers::open_now",
            "hub::place::SaysOfOthers::pins_of",
            "hub::place::SaysOfOthers::records",
            "hub::place::SaysOfOthers::stands",
            "hub::twice::HoldsAlike::held_alike",
        ],
    },
    // On `graph`'s stand-in design, tools of its own tests over it, a finder of theirs, and a stand-in for the trait that
    // holds what the steps ask of the modules below. `src/as_it_runs.rs` answers that trait with the real ones.
    // `crates/host/tests/the_stages.rs`, `reflow2_hub.rs` and the files beside them hold the steps on the real modules to
    // reflow2's answers.
    Alone {
        module: "callpath",
        joins: &[],
        through_a_join: &[],
        joining_file: Some("src/as_it_runs.rs"),
        tests: &[
            "tests/alone/main.rs",
            "tests/alone/on_a_hub.rs",
            "tests/alone/pinned.rs",
            "tests/alone/session.rs",
            "tests/alone/stages.rs",
            "tests/alone/stand_ins.rs",
            "src/receipt.rs",
        ],
        not_asked: &[],
    },
    // On stand-ins for all it asks: `graph`'s stand-in design, and a stand-in for the trait `Below`, which states what a
    // handler asks of the modules below (`tests/alone/stand_ins.rs`, with one file for `kinds` and one for `checks`).
    // `src/as_it_runs.rs` answers that trait with the real ones. The tests beside `tests/alone` run the tools on the real
    // modules and hold them to reflow2's answers.
    Alone {
        module: "tools",
        joins: &[],
        through_a_join: &[],
        joining_file: Some("src/as_it_runs.rs"),
        tests: &[
            "tests/alone/main.rs",
            "tests/alone/asks_of_checks.rs",
            "tests/alone/asks_of_kinds.rs",
            "tests/alone/files.rs",
            "tests/alone/pages.rs",
            "tests/alone/put_together.rs",
            "tests/alone/replies_from_checks.rs",
            "tests/alone/replies_from_kinds.rs",
            "tests/alone/stand_in_for_checks.rs",
            "tests/alone/stand_in_for_kinds.rs",
            "tests/alone/stand_in_for_planning.rs",
            "tests/alone/stand_in_for_sysml.rs",
            "tests/alone/stand_ins.rs",
            "tests/alone/the_asks.rs",
            "tests/alone/what_is_offered.rs",
            "src/answer.rs",
            "src/answer/budget.rs",
            "src/arguments.rs",
            "src/hints.rs",
            "src/link_tools.rs",
            "src/list.rs",
            "src/opening.rs",
            "src/writers.rs",
        ],
        not_asked: &[],
    },
    // On a stand-in for the trait that holds what the program asks of the modules below: a store that is a folder with one
    // file, a design that is what the file holds, and a call path with seven tools. `src/as_it_runs.rs` answers that trait with
    // the real ones. The tests beside each file that need the real store, and the ones in `tests/`, run the same ways on it.
    Alone {
        module: "host",
        joins: &[],
        through_a_join: &[],
        joining_file: Some("src/as_it_runs.rs"),
        tests: &[
            "src/alone/beside_an_agent.rs",
            "src/alone/copies.rs",
            "src/alone/door.rs",
            "src/alone/exports.rs",
            "src/alone/finder.rs",
            "src/alone/many_designs.rs",
            "src/alone/mod.rs",
            "src/alone/own_machine.rs",
            "src/alone/sessions.rs",
            "src/alone/shell.rs",
            "src/alone/stand_in.rs",
            "src/backup.rs",
            "src/command.rs",
            "src/door.rs",
            "src/files.rs",
            "src/folder.rs",
            "src/making.rs",
            "src/probes.rs",
            "src/roots.rs",
            "src/session.rs",
            "src/shell.rs",
            "src/stopping.rs",
            "src/threads.rs",
        ],
        // These act on the process itself: its signals, its input and output, its environment. The tests in `tests/` that
        // start the program hold them.
        not_asked: &[
            "host::local::pass",
            "host::local::session_through_the_holder",
            "host::roots::plugin_folder",
            "host::roots::session",
            "host::stopping::end_now",
            "host::stopping::next",
            "host::stopping::second_ends_at_once",
            "host::stopping::signal",
        ],
    },
];

/// A module that is not tested alone yet: the modules below whose real code it needs, and why.
struct NotYet {
    module: &'static str,
    needs: &'static [&'static str],
    why: &'static str,
    /// The one file it already hands some of its asks on in, if it has one, held as [`Alone::joining_file`] is; and the
    /// tests that run it on stand-ins so far, which name nothing that file makes.
    joining_file: Option<&'static str>,
    tests: &'static [&'static str],
}

/// How many modules may stand in [`NOT_YET`]. Lower it with each one taken off; never raise it: a new module is
/// written so that it is tested alone from its first change.
const ALLOWED_NOT_YET: usize = 0;

const NOT_YET: &[NotYet] = &[];

/// The names of each module that are plain, beside its constants. A name stands for what is below it too
/// (`graph::Value` for `graph::Value::as_str`). What is not here is real.
const PLAIN: &[(&str, &[&str])] = &[
    // Data fixed when the program is built: every name of it.
    ("schema", &["schema"]),
    (
        "store",
        &[
            // The two traits a stand-in answers.
            "store::OpenStore",
            "store::StoreView",
            // Values: what is asked, what is answered, and a list of writes that does nothing until a store takes it.
            "store::Batch",
            "store::CommitNumber",
            "store::Direction",
            "store::Found",
            "store::KeyRange",
            "store::MemoryUse",
            "store::KeySpace",
            "store::OpenMode",
            "store::Place",
            "store::ReadBy",
            "store::StoreError",
            "store::StoreStats",
        ],
    ),
    (
        "graph",
        &[
            // The traits a stand-in answers, or a module answers for `graph`.
            "graph::CommitView",
            "graph::ImportWriter",
            "graph::InStepConsumer",
            "graph::Reader",
            "graph::RunsRules",
            "graph::TellsFollowers",
            "graph::TellsInStep",
            "graph::Writer",
            // Values. A bell is a function the module below is handed, a read counter a count a test begins at zero, a rule
            // a name, a type and a function, which does nothing until a batch runs it, and what is put beside a reader
            // whatever a test puts there.
            "graph::Bell",
            "graph::Beside",
            "graph::ById",
            "graph::Change",
            "graph::ChangeList",
            "graph::Changes",
            "graph::CommitNumber",
            "graph::ConsumerFailure",
            "graph::ConsumerId",
            "graph::DerivedState",
            "graph::Established",
            "graph::Expect",
            "graph::Fields",
            "graph::FollowerId",
            "graph::GraphError",
            "graph::Identity",
            "graph::ImportReport",
            "graph::ImportWrite",
            "graph::ImportedTimes",
            "graph::LastWriter",
            "graph::Link",
            "graph::LinkPut",
            "graph::ListsAfter",
            "graph::Place",
            "graph::Properties",
            "graph::Reading",
            "graph::ReadCounter",
            "graph::ReadKind",
            "graph::Record",
            "graph::RecordPut",
            "graph::Rule",
            "graph::SanitizeReport",
            "graph::Scope",
            "graph::StampOrigin",
            "graph::Stamps",
            "graph::StopSignal",
            "graph::Stream",
            "graph::Value",
            "graph::WriterFacts",
            "graph::Written",
            // What a design, or a stand-in for one, is opened with, and why something was refused: data, handed in or
            // read. `settings` makes the first from the schema.
            "graph::Reason",
            "graph::Refused",
            "graph::Schema",
            "graph::Settings",
            "graph::Versions",
            "graph::settings",
            // Functions of their arguments alone. `props` writes properties out, and `dates` is the reckoning of days: both
            // are `schema`'s, handed on. `sanitize_text` takes hidden characters out of a text.
            "graph::content_hash",
            "graph::dates",
            "graph::fnv1a",
            "graph::props",
            "graph::sanitize_text",
            // Which version of the schema a design is under, and what it holds beyond one: read through the `Reader` they are
            // given, which a stand-in answers, and of one record.
            "graph::held_beyond",
            "graph::moves_to",
            "graph::written_under",
        ],
    ),
    (
        "views",
        &[
            // The traits a stand-in answers, and the two typed asks of the first.
            "views::Kept",
            "views::Results",
            "views::keep",
            "views::kept",
            // Values. The definitions are the tables `kinds` writes out for `views`.
            "views::Chains",
            "views::Count",
            "views::Definitions",
            "views::Derived",
            "views::Direction",
            "views::Neighbour",
            "views::Network",
            "views::NetworkDefinition",
            "views::ViewsError",
            "views::Withdrawn",
        ],
    ),
    (
        "search",
        &[
            // The trait a stand-in answers.
            "search::ReadsAlike",
            // Values: the table `kinds` writes out for `search`, a record handed in to be scored, and what is said of a
            // rebuild.
            "search::Alike",
            "search::BatchRecord",
            "search::Definitions",
            "search::Rebuilt",
            // And what an ask answers, why it did not, and where an index is kept.
            "search::Hit",
            "search::IndexPlace",
            "search::ReadAlike",
            "search::SearchError",
            "search::SearchResult",
            "search::Why",
        ],
    ),
    // It opens nothing and keeps nothing: values, and functions of their arguments alone.
    ("calc", &["calc"]),
    (
        "kinds",
        &[
            // Values: parts of what a write of a kind answers, which `tools` puts in its reply and a test writes out itself.
            "kinds::artifact::checksums::Accepted",
            "kinds::common::held_elsewhere::HeldAlike",
            "kinds::common::near_match::NearMatch",
            "kinds::common::prose::AbsorbedMarkup",
            "kinds::common::prose::NameStillReadsOpen",
            "kinds::common::prose::ProseCurrency",
            "kinds::common::prose::SettledQuestionProse",
            "kinds::epoch::includes_all::Outcome",
            "kinds::epoch::includes_all::SnapshotReport",
            "kinds::typed_links::draw::Failure",
            // Values `checks` is handed or answers with.
            "kinds::artifact::BuildState",
            "kinds::artifact::ComponentBuild",
            "kinds::artifact::Evidence",
            "kinds::common::definitions::ThreadItem",
            "kinds::common::described_source::DescribedSource",
            "kinds::common::definitions::ThreadRow",
            "kinds::common::definitions::ThreadSource",
            "kinds::common::pin::Pin",
            "kinds::root_cause::RootCause",
            "kinds::undoing::IfUndone",
            // What `hub` is handed of other designs, and what it answers with: a call's arguments, a pin or a reference as it
            // was read, what a write did, and a refusal's words.
            "kinds::Refused",
            "kinds::common::design_reference::Reference",
            "kinds::common::keep_prior::Revision",
            "kinds::common::held_elsewhere::Written",
            "kinds::common::pin::Declared",
            "kinds::common::pin::WatchedAt",
            "kinds::requirement::handoff::Handoff",
            "kinds::requirement::handoff::ReceiveFromDesign",
            "kinds::requirement::handoff::Received",
            "kinds::requirement::handoff::SendToDesign",
            "kinds::requirement::handoff::Sent",
            "kinds::typed_links::schedule::Plan",
            "kinds::typed_links::schedule::ScheduleFor",
            // What a tool hands a kind and is answered with: a call's arguments as they were decoded, what a write did, and the
            // parts of a reply. A test writes each out field by field.
            "kinds::artifact::BuiltReading",
            "kinds::artifact::checksums::Checksums",
            "kinds::artifact::checksums::SetChecksums",
            "kinds::artifact::drift::DependsOn",
            "kinds::artifact::drift::DriftEvent",
            "kinds::artifact::register::AddArtifact",
            "kinds::artifact::register::Added",
            "kinds::artifact::register::LinkArtifact",
            "kinds::artifact::register::Linked",
            "kinds::artifact::register::Realizes",
            "kinds::calculation::Followed",
            "kinds::calculation::InputOf",
            "kinds::calculation::ToWorkOut",
            "kinds::calculation::WorkedOut",
            // The formula of a kept calculation, read from the record alone.
            "kinds::calculation::formula_kept",
            "kinds::capability::AddCapability",
            "kinds::capability::Added",
            "kinds::capability::SetCapabilityStatus",
            "kinds::capability::StatusMoved",
            "kinds::change_event::AddChangeEvent",
            "kinds::change_event::ChangeAdded",
            "kinds::change_event::Recorded",
            "kinds::change_event::ScopeChange",
            "kinds::change_event::SnapshotBeforeChange",
            "kinds::claims::Claim",
            "kinds::claims::ClaimRegion",
            "kinds::claims::Here",
            "kinds::claims::Liveness",
            "kinds::common::bulk::Failure",
            "kinds::common::drawn::Drawn",
            "kinds::common::keep_prior::Kept",
            "kinds::common::last_written::LastWritten",
            "kinds::common::near_match::JudgedDistinct",
            "kinds::common::near_match::SearchFirst",
            "kinds::common::near_match::Supersession",
            "kinds::common::owners_word::SettleWhen",
            "kinds::common::owners_word::Unsigned",
            "kinds::common::resolve::Unresolved",
            "kinds::common::who_acted::WhoActed",
            "kinds::component::AddComponent",
            "kinds::component::Added",
            "kinds::constraint::AddConstraint",
            "kinds::constraint::Added",
            "kinds::decision::AddDecision",
            "kinds::decision::DecisionAdded",
            "kinds::decision::SetDecisionStatus",
            "kinds::decision::SetQualityTarget",
            "kinds::decision::StatusMoved",
            "kinds::decision::acknowledge::Acknowledge",
            "kinds::epoch::AddEpoch",
            "kinds::epoch::AddRelease",
            "kinds::epoch::Asks",
            "kinds::epoch::Written",
            "kinds::epoch::includes_all::IncludesAll",
            "kinds::epoch::includes_all::Manifest",
            "kinds::finding::RecordFinding",
            "kinds::finding::Recorded",
            "kinds::interface::AddInterface",
            "kinds::interface::Added",
            "kinds::interface::SetInterfaceSpec",
            "kinds::project_start::Genesis",
            "kinds::project_start::SetClosureCriterion",
            "kinds::project_start::Started",
            "kinds::question::AnswerQuestion",
            "kinds::question::Answered",
            "kinds::question::AskQuestion",
            "kinds::question::Asked",
            "kinds::question::PutForFinding",
            "kinds::requirement::AddRequirement",
            "kinds::requirement::Added",
            "kinds::requirement::SetRequirementLineage",
            "kinds::requirement::SetRequirementStatus",
            "kinds::requirement::StatusMoved",
            "kinds::typed_links::draw::Drawn",
            "kinds::typed_links::draw::Drew",
            "kinds::typed_links::draw::Item",
            "kinds::typed_links::govern::AuthoredBy",
            "kinds::typed_links::govern::Governed",
            "kinds::typed_links::govern::GovernedBy",
            "kinds::typed_links::link_tools::DependsOn",
            "kinds::typed_links::link_tools::Linked",
            "kinds::typed_links::review::Review",
            "kinds::typed_links::review::Reviewed",
            "kinds::typed_links::step::AddInference",
            "kinds::typed_links::step::StepWritten",
            "kinds::verification::AddVerification",
            "kinds::verification::Added",
            "kinds::verification::SetVerificationStatus",
            "kinds::verification::StatusMoved",
            // The tables `kinds` writes out, each made anew when it is asked for.
            "kinds::common::definitions::chains_definition",
            "kinds::common::definitions::network_definition",
            "kinds::common::definitions::part_network_definition",
            "kinds::common::definitions::view_definitions",
            "kinds::common::definitions::withdrawn_definition",
            "kinds::common::definitions::settle_definitions",
            // Rules of their arguments alone: words, a status, or records and links the caller has read. None is handed a
            // reader, so none can read a design.
            "kinds::claims::mint_seat",
            "kinds::artifact::checksums::canonical_checksum",
            "kinds::artifact::checksums::checksums_agree",
            "kinds::claims::seat_liveness",
            "kinds::common::bulk::checked_note",
            "kinds::common::bulk::rejected_words",
            "kinds::common::drawn::sentence",
            "kinds::common::fields::not_found",
            "kinds::common::fields::refuse_what_a_null_cannot_unset",
            "kinds::common::owners_word::gate",
            "kinds::common::owners_word::newly_settles",
            "kinds::common::owners_word::settles_intent",
            "kinds::common::resolve::type_named_by_prefix",
            "kinds::common::who_acted::is_an_agent_record",
            "kinds::common::who_acted::of_answer",
            "kinds::common::who_acted::of_author_link",
            "kinds::decision::landing_hint",
            "kinds::requirement::route_to",
            "kinds::root_cause::cause_said",
            "kinds::root_cause::refused",
            "kinds::common::pin::fingerprint_by_hand",
            "kinds::typed_links::says_nothing_of_coverage",
            "kinds::artifact::is_built_status",
            "kinds::common::held_elsewhere::said_once",
            "kinds::common::described_source::described_source_id",
            "kinds::common::design_reference::design_of_reference",
            "kinds::common::design_reference::is_of_the_design_itself",
            "kinds::common::design_reference::reference_id",
            "kinds::common::keep_prior::content_digits",
            "kinds::common::keep_prior::keeps_earlier_content",
            "kinds::common::keep_prior::oldest_first",
            "kinds::common::owners_word::authored_roles",
            "kinds::common::owners_word::role_via",
            "kinds::common::pin::may_declare",
            "kinds::common::pin::stated",
            "kinds::common::prose::name_leads_with_open",
            // What one check's record says of its own last run, read from the record alone.
            "kinds::verification::reconciled::failed_when_it_last_ran",
            "kinds::epoch::CLOSED_STATUSES",
            "kinds::epoch::is_closed_status",
            "kinds::typed_links::may_stand_for_another",
            "kinds::typed_links::schedule::modality_of_claim",
            "kinds::typed_links::schedule::snapshot_plan",
            "kinds::typed_links::spine::ladder_of",
            "kinds::typed_links::stands_for",
            // A statistical test and the lock of its criteria, read from a check's own values and from nothing else.
            "kinds::verification::hypothesis_test::AlphaSpent",
            "kinds::verification::hypothesis_test::CriteriaLock",
            "kinds::verification::hypothesis_test::HypothesisTest",
            "kinds::verification::hypothesis_test::LockedField",
        ],
    ),
    (
        "checks",
        &[
            // The trait of one check: the list of them is handed on, and what is handed it answers for the run.
            "checks::Check",
            // Values: why a check did not answer, how long it may take, what one finds, what was not run, and what is set apart;
            // a reference to another design's record and what was read of it there; and each report, which a test writes out
            // itself.
            "checks::Acknowledgement",
            "checks::ChecksError",
            "checks::Finding",
            "checks::FindingName",
            "checks::Found",
            "checks::WhetherLooked",
            "checks::NotComputed",
            "checks::Scope",
            "checks::SetApart",
            "checks::Until",
            // What `planning` is answered of a planned thing, and what three reports are answered of increments.
            "checks::delivered::NotWanted",
            "checks::delivered::Reads",
            "checks::delivered::ReadsDelivery",
            "checks::delivered::SPLIT_DEPTH",
            "checks::plans::IncrementsNow",
            "checks::plans::IncrementsReached",
            "checks::plans::Open",
            "checks::plans::ReadsPlans",
            "checks::far::FarReading",
            "checks::far::FarReadings",
            "checks::far::Reference",
            "checks::reports::behind::Allowance",
            "checks::reports::behind::RecordedAnswer",
            "checks::reports::behind::Unanswered",
            "checks::reports::behind::UnansweredItem",
            "checks::reports::beliefs::Ended",
            "checks::reports::beliefs::Rested",
            "checks::reports::risks::AnsweredOfARisk",
            "checks::reports::risks::Happened",
            "checks::reports::risks::InThisIncrement",
            "checks::reports::risks::Watched",
            "checks::reports::risks::Lack",
            "checks::reports::risks::Risks",
            "checks::reports::risks::ToAsk",
            "checks::reports::budgets::BudgetMoved",
            "checks::reports::budgets::BudgetStands",
            "checks::reports::causes_not_looked_for::Owed",
            "checks::reports::closure::ClosurePhase",
            "checks::reports::closure::ClosureReading",
            "checks::reports::closure::ClosureReport",
            "checks::reports::closure::ClosureVerdict",
            "checks::reports::doubt::DoubtReport",
            "checks::reports::drawn::Drawn",
            "checks::reports::drawn::Part",
            "checks::reports::drawn::Said",
            "checks::reports::functions::BuiltFunction",
            "checks::reports::functions::BuiltWithNoRequirement",
            "checks::reports::functions::WithNoModule",
            "checks::reports::graph_report::GraphReport",
            "checks::reports::lives_lower::LivesLower",
            "checks::reports::lives_lower::Sign",
            "checks::reports::many_functions::ManyFunctions",
            "checks::reports::many_functions::OneBox",
            "checks::reports::not_tied::NotTied",
            "checks::reports::not_said_of_requirements::Answered",
            "checks::reports::not_said_of_requirements::NotSaid",
            "checks::reports::not_said_of_requirements::Unexplained",
            "checks::reports::not_said_of_requirements::Unsaid",
            "checks::reports::named_in_text::Named",
            "checks::reports::named_in_text::Names",
            // What a text names, read from the text alone, and whose repository it is, by the pins handed in.
            "checks::is_an_acknowledgement",
            "checks::reports::named_in_text::written_as_ids",
            "checks::reports::pull_requests::Asked",
            "checks::reports::pull_requests::Repositories",
            "checks::reports::pull_requests::asked",
            "checks::reports::numbers_with_no_origin::NoOrigin",
            "checks::reports::numbers_with_no_origin::NumberAsked",
            "checks::reports::rests_on::Resting",
            "checks::reports::rests_on::RestsOn",
            "checks::reports::work_elsewhere::Elsewhere",
            "checks::reports::work_elsewhere::WorkElsewhere",
            "checks::reports::work_elsewhere::WorkedElsewhere",
            "checks::reports::works_within::Called",
            "checks::reports::works_within::FunctionAt",
            "checks::reports::works_within::InterfaceOf",
            "checks::reports::works_within::PartAt",
            "checks::reports::works_within::WorksWithin",
            "checks::reports::loop_status::InvalidatedCheck",
            "checks::reports::loop_status::LoopStatus",
            "checks::reports::loop_status::LoopStatusError",
            "checks::reports::loop_status::DONE_BUT_NOT_CLOSED",
            "checks::reports::loop_status::EMPTY",
            "checks::reports::loop_status::OVERTAKEN",
            "checks::reports::loop_status::OpenIncrement",
            "checks::reports::loop_status::OpenIncrements",
            "checks::reports::loop_status::READS",
            "checks::reports::loop_status::SinceMoved",
            "checks::reports::loop_status::ReaderLens",
            "checks::reports::open_now::AtWork",
            "checks::reports::open_now::LISTED",
            "checks::reports::open_now::day_of",
            "checks::reports::open_now::Item",
            "checks::reports::open_now::LastMoved",
            "checks::reports::open_now::Listed",
            "checks::reports::open_now::Moved",
            "checks::reports::open_now::OpenNow",
            "checks::reports::open_now::Waits",
            "checks::reports::propagate::Arriving",
            "checks::reports::propagate::BlastRadius",
            "checks::reports::propagate::EdgeProseReport",
            "checks::reports::propagate::Hop",
            "checks::reports::propagate::ImpactDirection",
            "checks::reports::propagate::ImpactedNode",
            "checks::reports::propagate::StaleEdgeEvidence",
            "checks::reports::questions::AskedRecord",
            "checks::reports::reasoning_report::Asked",
            "checks::reports::repair::RepairReport",
            "checks::reports::said_of_delivery::APart",
            "checks::reports::said_of_delivery::Asked",
            "checks::reports::said_of_delivery::HandedToAPart",
            "checks::reports::said_of_delivery::Less",
            "checks::reports::said_of_delivery::Planned",
            "checks::reports::said_of_delivery::SaidOfDelivery",
            "checks::reports::said_of_delivery::Withdrawn",
            "checks::reports::unclaimed::UnclaimedFindings",
            "checks::reports::what_checks_show::Claimed",
            "checks::reports::what_checks_show::NoLongerShown",
            "checks::reports::what_checks_show::ShownOrClaimed",
            "checks::reports::what_checks_show::Unshown",
            "checks::reports::what_next::WhatNext",
            // Of their arguments alone, each handed what a report already read: the same readings again, to be put beside another
            // design; the findings cut to a reply's size, or to the part of a design a call names; a report as a document or a
            // digest; the ids of the checks it names; the sentences about the reader; and what one record says. The one about
            // parking is a text put together once from constants.
            // The ids a person's answers about a design of a hub are given under are hashes of that design's id.
            "checks::belongs_to_nothing_id",
            "checks::belongs_here_id",
            "checks::no_part_is_it_id",
            "checks::one_box_is_right_id",
            "checks::meant_to_be_in_id",
            "checks::cut_to_size",
            // What an id a person answers under is about: hashes of the ids named beside it.
            "checks::reports::beliefs::answered",
            "checks::reports::risks::answered_of_a_risk",
            "checks::reports::risks::Lack::name",
            "checks::reports::not_said_of_requirements::answered",
            // What one record is called in a list, and what one says of itself, read from the record alone.
            "checks::cut_name",
            "checks::is_a_statement",
            "checks::name_as_shown",
            "checks::far::beside_another_design",
            "checks::reports::gaps::in_scope",
            "checks::reports::gaps::parks",
            "checks::reports::gaps::parks_route",
            "checks::reports::graph_report::markdown",
            "checks::reports::loop_status::attention_ids",
            "checks::reports::loop_status::digest",
            "checks::reports::loop_status::lens_field",
            "checks::reports::loop_status::lens_line",
            "checks::reports::loop_status::needing_attention",
            "checks::reports::reasoning::says_both_intent_and_delivery",
        ],
    ),
    (
        "planning",
        &[
            // Values: what each reading answers and each write is handed and did, which `tools` puts in a reply and a test
            // writes out itself.
            "planning::arrival::ArrivalDelta",
            "planning::arrival::BaselineSource",
            "planning::arrival::ScheduleOutcome",
            "planning::arrival::ScheduledItem",
            "planning::close::CloseIncrement",
            "planning::close::Closed",
            "planning::close::Unfinished",
            "planning::increment::Current",
            "planning::increment::NextInCurrent",
            "planning::increment::NextItem",
            "planning::increment::NotOpen",
            "planning::increment::Scheduled",
            "planning::plan::IncrementPlan",
            "planning::plan::Planned",
            "planning::plan::Step",
            "planning::sooner::Named",
            "planning::sooner::NeededFirst",
            "planning::leaving::Unmarked",
            "planning::sooner::Sooner",
            "planning::step::Missing",
            "planning::step::Step",
            "planning::unscheduled::AcceptedUnscheduled",
            "planning::unscheduled::UnscheduledItem",
        ],
    ),
    (
        "sysml",
        &[
            // Values: a design's text with its report, and why none was made.
            "sysml::NotTranslated",
            "sysml::Report",
            "sysml::Translated",
        ],
    ),
    (
        "exchange",
        &[
            // Values: a design's fingerprint as it was worked out, and why it was not.
            "exchange::ExchangeError",
            "exchange::Fingerprint",
            // An export read from its text or made of the files of a folder, which is what it says and no more; what an import
            // is asked, what it is told of the values that settle intent and of what a record held, the two functions it is
            // handed to ask as it goes, and what it reports.
            "exchange::Asks",
            "exchange::EarlierContent",
            "exchange::ExportDocument",
            "exchange::ExportedEdge",
            "exchange::WrittenFor",
            "exchange::ImportOptions",
            "exchange::ImportReport",
            "exchange::ItemLayout",
            "exchange::SettleRule",
            "exchange::SettleWhen",
            "exchange::WouldWrite",
            // Two documents joined, by their three documents and the answers alone: it reads no design and keeps nothing.
            "exchange::Side",
            "exchange::merge",
        ],
    ),
    (
        "hub",
        &[
            // The traits a stand-in answers: how a call finds another design, and the export files of a person's own
            // machine.
            "hub::finder::Exports",
            "hub::finder::Finder",
            "hub::finder::Held",
            // And the four an open design answers for the others of its hub, which `tools` answers for the ones it puts
            // together.
            "hub::far::AnswersForOthers",
            "hub::place::SaysOfOthers",
            "hub::twice::HoldsAlike",
            "hub::walk::Walkable",
            // Values: what was named and found, a clock begun at an instant it is given, the answers of several designs as
            // they come in, and what the designs were read to say of one another.
            "hub::aim::Aim",
            "hub::aim::AimAtPins",
            "hub::aim::Asked",
            "hub::clock::Clock",
            "hub::far::NamedElsewhere",
            "hub::far::Until",
            "hub::finder::Alone",
            "hub::finder::Exported",
            "hub::finder::Members",
            "hub::finder::NotALayout",
            "hub::finder::NotFound",
            "hub::finder::Unread",
            "hub::flowdown::ReceiveFromDesign",
            "hub::flowdown::SendToDesign",
            "hub::picture::Picture",
            "hub::picture::Pinned",
            "hub::picture::Read",
            "hub::picture::Shown",
            "hub::pins::Baseline",
            "hub::pins::Declaration",
            "hub::pins::ExternalDependency",
            "hub::pins::KeptOfOthers",
            "hub::pins::NotSearched",
            "hub::pins::Pinned",
            "hub::pins::Pins",
            "hub::pins::ReadAt",
            "hub::pins::UpstreamReport",
            "hub::place::OpenAcross",
            "hub::place::OpenIn",
            "hub::place::Places",
            "hub::place::Says",
            "hub::place::Stands",
            "hub::names_others::NamesOthers",
            "hub::tied::A_LIST",
            "hub::tied::Pair",
            "hub::tied::Said",
            "hub::tied::Tie",
            "hub::tied::Tied",
            "hub::twice::HeldElsewhere",
            "hub::twice::HeldIn",
            "hub::together::Answers",
            "hub::together::Part",
            "hub::walk::Across",
            "hub::walk::Carried",
            "hub::walk::Reached",
            // Rules of their arguments alone: where a call is aimed, the words of a note or a refusal, which pins, handed
            // in as they were read, lack a link, and what the records of an export, handed in, name of other designs. None is handed a reader or a finder.
            "hub::aim::aim",
            "hub::aim::aim_at_pins",
            "hub::aim::alone",
            "hub::aim::hub_not_served",
            "hub::aim::member_sent",
            "hub::aim::no_hub",
            "hub::aim::pinned_not_read",
            "hub::aim::take_marks_off",
            "hub::names_others::is_its_own_work",
            "hub::names_others::of_the_records",
            "hub::pins::not_searched",
            "hub::pins::not_searched_note",
            "hub::pins::unlinked",
            "hub::together::held_to",
            "hub::together::ran_on",
            "hub::together::read_from_its_export",
        ],
    ),
    (
        "reconcile",
        &[
            // The trait a module answers for `reconcile`: what the kinds say of a file.
            "reconcile::WhatTheKindsSay",
            // Values: what a caller saw and asked, the names of the types compared, what a comparison comes to with what is
            // to be recorded, and why it did not answer.
            "reconcile::ChangedCompared",
            "reconcile::StandsBehind",
            "reconcile::DependsOn",
            "reconcile::EventToWrite",
            "reconcile::Failed",
            "reconcile::FilesAsked",
            "reconcile::FilesCompared",
            "reconcile::ObservedFile",
            "reconcile::ObservedOutcome",
            "reconcile::ObservedPath",
            "reconcile::ObservedTestFile",
            "reconcile::PathsCompared",
            "reconcile::RunAsked",
            "reconcile::RunCompared",
            "reconcile::ToRecord",
            "reconcile::Types",
        ],
    ),
    (
        "skills",
        &[
            // Texts fixed when the program is built: a skill, a section of the instructions, which version of a marked line is
            // read, and finding one by its name.
            "skills::Section",
            "skills::Served",
            "skills::Skill",
            "skills::alias_hint",
            "skills::commands",
            "skills::find",
            "skills::pointer_section",
            "skills::sections",
        ],
    ),
    (
        "callpath",
        &[
            // Values: a session's facts and what a call brings, where a call stands before it needs a design, and the
            // reply that is a refusal's words.
            "callpath::Folders",
            "callpath::Stage",
            // And what came of two exports joined: a text, and what is asked.
            "callpath::Joined",
            // And a skill as a set-up lists it: words.
            "callpath::SkillOffer",
            "callpath::reply::refused_before_running",
            "callpath::session::Allows",
            "callpath::session::CallFacts",
            "callpath::session::Connection",
            "callpath::session::Counts",
            "callpath::session::Established",
            "callpath::session::Increments",
            "callpath::session::Named",
            "callpath::session::Stop",
            "callpath::session::WayOfRunning",
        ],
    ),
    (
        "tools",
        &[
            // The trait a stand-in answers: an open design.
            "tools::served::Opened",
            // Values: a tool, which is an entry and a function a test writes itself; what a handler is handed; what it
            // answers; and what a session holds.
            "tools::answer::Answer",
            "tools::answer::Reply",
            "tools::arguments::Transport",
            "tools::as_read::AsRead",
            "tools::held_elsewhere::Made",
            "tools::hints::HeldBack",
            "tools::hints::Memory",
            "tools::hints::Offer",
            "tools::increment::Held",
            "tools::increment::Said",
            "tools::increment::Wrote",
            "tools::list::Access",
            "tools::list::Entry",
            "tools::served::AsksForAPicture",
            "tools::served::Files",
            "tools::served::Folders",
            "tools::served::Given",
            "tools::served::Handler",
            "tools::served::Session",
            "tools::served::Tool",
            // Rules of their arguments alone: a call's arguments held to a tool's own form, the hints read off a reply, and
            // a reply held to a size.
            "tools::answer::budget::chars_of",
            "tools::answer::budget::fair_share",
            "tools::answer::budget::hold_a_merged_search",
            "tools::answer::budget::hold_every_design",
            "tools::answer::structured_only",
            "tools::arguments::check",
            "tools::arguments::refusal",
            "tools::hints::ids",
            "tools::hints::offers",
            "tools::held_elsewhere::field",
            "tools::hints::put_block",
            "tools::on_checks::propagate::size_held",
        ],
    ),
];

/// The functions of a plain value that are not plain themselves: each reads a design, so whoever calls one runs the
/// real code of that module. The second word says whether it is called on a value, `definition.is_withdrawn_in(`, where
/// the type is not written: then the call alone names it.
const READS_A_DESIGN: &[(&str, bool)] = &[
    ("views::Network::build", false),
    ("views::Withdrawn::is_withdrawn_in", true),
];

fn reads_a_design(name: &str) -> bool {
    READS_A_DESIGN.iter().any(|(of, _)| *of == name)
}

/// Whether a name of another module, written whole, is plain.
fn is_plain(name: &str) -> bool {
    if reads_a_design(name) {
        return false;
    }
    let last = name.rsplit("::").next().unwrap_or(name);
    let a_constant = last.len() > 1
        && last.starts_with(|c: char| c.is_ascii_uppercase())
        && last
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    let module = name.split("::").next().unwrap_or(name);
    a_constant
        || PLAIN
            .iter()
            .filter(|(of, _)| *of == module)
            .flat_map(|(_, names)| names.iter())
            .any(|plain| {
                name == *plain
                    || name
                        .strip_prefix(plain)
                        .is_some_and(|r| r.starts_with("::"))
            })
}

// =================================================================================================================
// Reading the code
// =================================================================================================================

/// A name of another module as a file uses it: the name written whole, and the function it stands in ("" outside
/// one). A name brought in by a `use` stands wherever the file writes it afterwards.
type Uses = BTreeMap<String, BTreeSet<String>>;

/// What one file, or a part of one, says.
#[derive(Default)]
struct Read {
    uses: Uses,
    /// Every function called: the words before an opening bracket.
    calls: BTreeSet<String>,
    /// Every function called on a type or a value, `Design::open(` or `.into_store(`.
    called_on: BTreeSet<String>,
    /// The last two steps of every path of more than one, `Program::new` or `callpath::OpenDesign`.
    pairs: BTreeSet<String>,
    /// How many items carry `#[test]`.
    tests: usize,
    /// Whether the word `stand_in` is written.
    names_a_stand_in: bool,
    /// The modules this file declares for tests only, `#[cfg(test)] mod name;`.
    test_modules: Vec<String>,
}

/// Which part of a file is read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    /// What the program is built from: nothing under `#[cfg(test)]`, `#[test]` or the `stand-in` switch.
    Program,
    /// What is built for tests alone.
    Tests,
    /// All of it but what the switch `rocksdb` turns on, which runs on the real store.
    Whole,
}

fn is_punct(tree: Option<&TokenTree>, c: char) -> bool {
    matches!(tree, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

fn word(tree: Option<&TokenTree>) -> Option<String> {
    match tree {
        Some(TokenTree::Ident(word)) => Some(word.to_string()),
        _ => None,
    }
}

fn two_colons(trees: &[TokenTree], at: usize) -> bool {
    is_punct(trees.get(at), ':') && is_punct(trees.get(at + 1), ':')
}

/// The attribute that begins at `at`, its spaces taken out, and where the next token stands.
fn attribute(trees: &[TokenTree], at: usize) -> Option<(String, usize)> {
    if !is_punct(trees.get(at), '#') {
        return None;
    }
    let group_at = at + 1 + usize::from(is_punct(trees.get(at + 1), '!'));
    match trees.get(group_at) {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Bracket => {
            let text = group.stream().to_string();
            Some((
                text.chars().filter(|c| !c.is_whitespace()).collect(),
                group_at + 1,
            ))
        }
        _ => None,
    }
}

/// The words an item or a statement begins with. What begins with another is a field, a variant or an arm, which
/// ends at its comma too.
const BEGINS: [&str; 15] = [
    "async",
    "const",
    "enum",
    "extern",
    "fn",
    "impl",
    "let",
    "macro_rules",
    "mod",
    "static",
    "struct",
    "trait",
    "type",
    "unsafe",
    "use",
];

/// Where the item that begins at `at` ends: past its body in braces, or past its `;`, or its `,` when it is a
/// field, a variant or an arm.
fn end_of_item(trees: &[TokenTree], from: usize) -> usize {
    let first = (from..trees.len())
        .find_map(|at| word(trees.get(at)).filter(|w| w != "pub"))
        .unwrap_or_default();
    let is_a_use = first == "use";
    let to_the_comma = !BEGINS.contains(&first.as_str());
    let mut at = from;
    while at < trees.len() {
        match &trees[at] {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace && !is_a_use => {
                return at + 1;
            }
            TokenTree::Punct(p) if p.as_char() == ';' => return at + 1,
            TokenTree::Punct(p) if p.as_char() == ',' && to_the_comma => return at + 1,
            _ => at += 1,
        }
    }
    at
}

/// The names a `use` brings in: each whole, with the word the file writes for it.
fn brought_in(trees: &[TokenTree], before: &str, out: &mut Vec<(String, String)>) {
    for part in trees.split(|tree| is_punct(Some(tree), ',')) {
        let mut name = before.to_string();
        let mut at = 0;
        let mut local = None;
        let mut a_list = false;
        while at < part.len() {
            match &part[at] {
                TokenTree::Ident(as_word) if as_word == "as" => {
                    local = word(part.get(at + 1));
                    break;
                }
                TokenTree::Ident(step) => {
                    if step != "self" {
                        if !name.is_empty() {
                            name.push_str("::");
                        }
                        name.push_str(&step.to_string());
                    }
                }
                TokenTree::Group(group) => {
                    let inner: Vec<TokenTree> = group.stream().into_iter().collect();
                    brought_in(&inner, &name, out);
                    a_list = true;
                }
                TokenTree::Punct(p) if p.as_char() == '*' => name.push_str("::*"),
                _ => {}
            }
            at += 1;
        }
        if !a_list && !part.is_empty() {
            let last = name.rsplit("::").next().unwrap_or("").to_string();
            out.push((name, local.unwrap_or(last)));
        }
    }
}

/// The reading of one file.
struct Reader<'a> {
    /// The modules whose names are looked for.
    below: &'a BTreeSet<String>,
    part: Part,
    found: Read,
    /// The words that stand for names brought in, the names, and whether the `use` stands in the part read.
    local: BTreeMap<String, (String, bool)>,
    /// Every other word that stands where a name could: the word, and the function it is in.
    words: Vec<(String, String)>,
}

impl Reader<'_> {
    fn read(&mut self, stream: TokenStream, function: &str, for_tests: bool) {
        let trees: Vec<TokenTree> = stream.into_iter().collect();
        let mut function = function.to_string();
        let outer = function.clone();
        let mut at = 0;
        let mut attributes: Vec<String> = Vec::new();
        while at < trees.len() {
            if let Some((text, next)) = attribute(&trees, at) {
                attributes.push(text);
                at = next;
                continue;
            }
            if !attributes.is_empty() {
                let is = |a: &str| attributes.iter().any(|held| held == a);
                let test = is("test")
                    || attributes
                        .iter()
                        .any(|held| held.starts_with("tokio::test"));
                let tests_on_the_disk = attributes.iter().any(|held| {
                    held.starts_with("cfg(all(test,") && held.contains("feature=\"rocksdb\"")
                });
                let only_tests =
                    test || tests_on_the_disk || is("cfg(test)") || is("cfg(feature=\"stand-in\")");
                let on_the_disk = tests_on_the_disk || is("cfg(feature=\"rocksdb\")");
                attributes.clear();
                if test {
                    self.found.tests += 1;
                }
                // What tests run on the real store alone is no test alone, wherever it stands.
                if on_the_disk
                    && (self.part == Part::Whole
                        || for_tests
                        || self.part == Part::Tests && tests_on_the_disk)
                {
                    at = end_of_item(&trees, at);
                    continue;
                }
                if only_tests && !for_tests {
                    let end = end_of_item(&trees, at);
                    let item = &trees[at..end];
                    let named = item
                        .iter()
                        .position(|t| matches!(t, TokenTree::Ident(w) if w == "mod"));
                    if let (Some(named), true) = (named, is_punct(item.last(), ';')) {
                        self.found.test_modules.extend(word(item.get(named + 1)));
                    }
                    if self.part != Part::Program {
                        self.read(item.iter().cloned().collect(), &function, true);
                    }
                    at = end;
                    continue;
                }
            }
            let counts = self.part != Part::Tests || for_tests;
            match &trees[at] {
                TokenTree::Ident(w) if w == "use" => {
                    let end = end_of_item(&trees, at);
                    let mut names = Vec::new();
                    brought_in(&trees[at + 1..end - 1], "", &mut names);
                    for (name, local) in names {
                        self.bring_in(name, local, counts);
                    }
                    at = end;
                    continue;
                }
                TokenTree::Ident(w) if w == "fn" && word(trees.get(at + 1)).is_some() => {
                    function = word(trees.get(at + 1)).unwrap_or_default();
                    at += 2;
                    continue;
                }
                TokenTree::Ident(_) if counts => {
                    at = self.name(&trees, at, &function);
                    continue;
                }
                TokenTree::Group(group) => {
                    self.read(group.stream(), &function, for_tests);
                    // A function's body ends it.
                    if group.delimiter() == Delimiter::Brace {
                        function.clone_from(&outer);
                    }
                }
                // A function with no body, of a trait, ends here.
                TokenTree::Punct(p) if p.as_char() == ';' => function.clone_from(&outer),
                _ => {}
            }
            at += 1;
        }
    }

    fn use_in(&mut self, name: String, function: &str) {
        let functions = self.found.uses.entry(name).or_default();
        functions.insert(function.to_string());
    }

    fn bring_in(&mut self, name: String, local: String, counts: bool) {
        if counts && name.split("::").any(|step| step == "stand_in") {
            self.found.names_a_stand_in = true;
        }
        let module = name.split("::").next().unwrap_or("").to_string();
        if !self.below.contains(&module) {
            return;
        }
        if local == "*" || name == module {
            // Everything in it, or the module itself: nothing says which names are used.
            self.use_in(name, "");
        } else {
            self.local.insert(local, (name, counts));
        }
    }

    /// Read the path that begins at `at`, and answer where it ends.
    fn name(&mut self, trees: &[TokenTree], at: usize, function: &str) -> usize {
        let after_a_dot = at > 0 && is_punct(trees.get(at - 1), '.');
        let after_colons = at > 1 && two_colons(trees, at - 2);
        let mut steps = vec![word(trees.get(at)).unwrap_or_default()];
        let mut next = at + 1;
        while two_colons(trees, next) {
            let Some(step) = word(trees.get(next + 2)) else {
                break;
            };
            steps.push(step);
            next += 3;
        }
        let last = steps.last().cloned().unwrap_or_default();
        self.found
            .pairs
            .extend(steps.windows(2).map(|two| two.join("::")));
        let bracket = |tree: Option<&TokenTree>| matches!(tree, Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis);
        // `name(` or `name::<T>(`; a macro's `name!(` is not a function.
        if bracket(trees.get(next))
            || (two_colons(trees, next) && is_punct(trees.get(next + 2), '<'))
        {
            if after_a_dot || steps.len() > 1 {
                self.found.called_on.insert(last.clone());
            }
            let on_a_value = READS_A_DESIGN.iter().filter(|(_, by_a_dot)| *by_a_dot);
            for (whole, _) in on_a_value.filter(|_| after_a_dot) {
                let module = whole.split("::").next().unwrap_or("");
                if whole.ends_with(&format!("::{last}")) && self.below.contains(module) {
                    self.use_in((*whole).to_string(), function);
                }
            }
            self.found.calls.insert(last);
        }
        if steps.iter().any(|step| step == "stand_in") {
            self.found.names_a_stand_in = true;
        }
        if !after_a_dot && !after_colons {
            if steps.len() > 1 && self.below.contains(&steps[0]) {
                self.use_in(steps.join("::"), function);
            } else {
                self.words.push((steps.join("::"), function.to_string()));
            }
        }
        next
    }

    /// The words that stand for a name brought in are that name, wherever they are written.
    /// One written nowhere else is handed on, or not used, and is taken as used where it is brought in.
    fn finish(mut self) -> Read {
        let mut written = BTreeSet::new();
        for (words, function) in std::mem::take(&mut self.words) {
            let first = words.split("::").next().unwrap_or(&words).to_string();
            if let Some((name, _)) = self.local.get(&first) {
                let whole = format!("{name}{}", &words[first.len()..]);
                self.use_in(whole, &function);
                written.insert(first);
            }
        }
        for (local, (name, counts)) in std::mem::take(&mut self.local) {
            if counts && !written.contains(&local) {
                self.use_in(name, "");
            }
        }
        self.found
    }
}

fn read_text(text: &str, below: &BTreeSet<String>, part: Part) -> Read {
    let mut reader = Reader {
        below,
        part,
        found: Read::default(),
        local: BTreeMap::new(),
        words: Vec::new(),
    };
    let tokens = text.parse().expect("the source reads as Rust tokens");
    reader.read(tokens, "", false);
    reader.finish()
}

/// A name cut back to the shortest that says what it is: a type for its method, a function for itself. A step
/// after a type (`Store::open`) says nothing more about the module.
fn cut_to_a_type(name: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for step in name.split("::") {
        out.push(step);
        if step.starts_with(|c: char| c.is_ascii_uppercase()) {
            break;
        }
    }
    out.join("::")
}

/// The real names among `uses`, each cut back to its type, with the functions that use it.
fn real(uses: &Uses) -> Uses {
    let mut out = Uses::new();
    for (name, functions) in uses {
        let a_stand_in = name.split("::").nth(1) == Some("stand_in");
        if !is_plain(name) && !a_stand_in {
            let said = if reads_a_design(name) {
                name.clone()
            } else {
                cut_to_a_type(name)
            };
            out.entry(said)
                .or_default()
                .extend(functions.iter().cloned());
        }
    }
    out
}

/// One crate as it stands: each file under it by its place in the crate, its manifest, and the functions its
/// interface documents list.
struct Crate {
    files: BTreeMap<String, String>,
    /// The modules its manifest names, in any section but the one for tests.
    below: BTreeSet<String>,
    /// The modules its manifest names for its tests.
    below_in_tests: BTreeSet<String>,
    offers: BTreeSet<String>,
}

/// What the program's source of a crate says of the modules below it.
struct Source {
    real: Uses,
    /// The files that hold tests and nothing else.
    only_for_tests: BTreeSet<String>,
}

/// `joining` is the module's joining file, whose names are not its source's: what it may say is held elsewhere.
fn source_of(held: &Crate, joining: Option<&str>) -> Source {
    let mut found: Vec<(&String, Read)> = Vec::new();
    let mut folders: Vec<String> = Vec::new();
    for (place, text) in &held.files {
        if !place.starts_with("src/") {
            continue;
        }
        let read = read_text(text, &held.below, Part::Program);
        let below = match place
            .strip_suffix("/lib.rs")
            .or(place.strip_suffix("/main.rs"))
            .or(place.strip_suffix("/mod.rs"))
        {
            Some(folder) => folder.to_string(),
            None => place.trim_end_matches(".rs").to_string(),
        };
        for module in &read.test_modules {
            folders.push(format!("{below}/{module}.rs"));
            folders.push(format!("{below}/{module}/"));
        }
        found.push((place, read));
    }
    let for_tests = |place: &str| {
        folders
            .iter()
            .any(|f| place == f || (f.ends_with('/') && place.starts_with(f.as_str())))
    };
    let mut uses = Uses::new();
    for (place, read) in &found {
        if for_tests(place) || Some(place.as_str()) == joining {
            continue;
        }
        for (name, functions) in &read.uses {
            uses.entry(name.clone())
                .or_default()
                .extend(functions.iter().cloned());
        }
    }
    Source {
        real: real(&uses),
        only_for_tests: held
            .files
            .keys()
            .filter(|p| for_tests(p))
            .cloned()
            .collect(),
    }
}

// =================================================================================================================
// The judgement
// =================================================================================================================

fn joined(names: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let names: Vec<String> = names
        .into_iter()
        .map(|n| format!("`{}`", n.as_ref()))
        .collect();
    if names.is_empty() {
        "nothing".to_string()
    } else {
        names.join(", ")
    }
}

/// What a joining file makes or hands on: types and functions by name, and each function of its own on a type of the
/// module as `Program::new`.
struct Joined {
    names: BTreeSet<String>,
    of_types: BTreeSet<String>,
}

/// The words with which a function chooses, repeats, or ends early.
const DECIDES: [&str; 8] = [
    "if", "match", "while", "loop", "else", "return", "break", "unsafe",
];

/// Whether these tokens choose, repeat or end early anywhere: one of those words, a `for` loop, `?`, `&&` or `||` between
/// two values.
fn decides(stream: TokenStream) -> bool {
    let trees: Vec<TokenTree> = stream.into_iter().collect();
    trees.iter().enumerate().any(|(at, tree)| match tree {
        TokenTree::Group(group) => decides(group.stream()),
        TokenTree::Ident(w) => DECIDES.iter().any(|d| w == d) || w == "for",
        TokenTree::Punct(p) => {
            // `||` begins a closure of no argument where no value stands before it.
            let after_a_value = at > 0 && !matches!(&trees[at - 1], TokenTree::Punct(_));
            let twice = is_punct(trees.get(at + 1), p.as_char());
            p.as_char() == '?' || (after_a_value && twice && matches!(p.as_char(), '&' | '|'))
        }
        TokenTree::Literal(_) => false,
    })
}

/// A piece of a file as its tokens.
fn written(piece: &impl syn::spanned::Spanned) -> TokenStream {
    let text = piece
        .span()
        .source_text()
        .expect("`proc-macro2` is built with `span-locations` for this");
    text.parse().expect("a piece of the source reads as Rust")
}

/// Read a joining file: what it makes or hands on, with every function in it that is more than one ask handed on.
fn joining(place: &str, text: &str, wrong: &mut Vec<String>) -> Joined {
    let mut found = Joined {
        names: BTreeSet::new(),
        of_types: BTreeSet::new(),
    };
    let mut held = |name: &syn::Ident, block: &syn::Block| {
        let tokens = written(block);
        if block.stmts.len() != 1 || decides(tokens) {
            wrong.push(format!(
                "`{name}` in {place} is more than one ask handed on: a joining file decides nothing, so put what it \
                 decides where a test on stand-ins runs it"
            ));
        }
    };
    let file = syn::parse_file(text).expect("the joining file reads as Rust");
    let public = |vis: &syn::Visibility| !matches!(vis, syn::Visibility::Inherited);
    let mut others = Vec::new();
    for item in &file.items {
        match item {
            syn::Item::Use(used) => {
                if public(&used.vis) {
                    let trees: Vec<TokenTree> = written(&used.tree).into_iter().collect();
                    let mut names = Vec::new();
                    brought_in(&trees, "", &mut names);
                    found
                        .names
                        .extend(names.into_iter().map(|(_, local)| local));
                }
            }
            syn::Item::Struct(made) => drop(found.names.insert(made.ident.to_string())),
            syn::Item::Type(named) => drop(found.names.insert(named.ident.to_string())),
            syn::Item::Static(place) if made_empty(&place.expr) => {
                found.names.insert(place.ident.to_string());
            }
            syn::Item::Fn(function) => {
                found.names.insert(function.sig.ident.to_string());
                held(&function.sig.ident, &function.block);
            }
            syn::Item::Impl(block) => {
                let on = match block.self_ty.as_ref() {
                    syn::Type::Path(on) => on.path.segments.last().map(|s| s.ident.to_string()),
                    _ => None,
                };
                for one in &block.items {
                    match one {
                        syn::ImplItem::Fn(function) => {
                            held(&function.sig.ident, &function.block);
                            if let (None, Some(on)) = (&block.trait_, &on) {
                                found
                                    .of_types
                                    .insert(format!("{on}::{}", function.sig.ident));
                            }
                        }
                        syn::ImplItem::Type(_) => {}
                        _ => others.push("something in an `impl` that is neither"),
                    }
                }
            }
            _ => others.push("an item that is none of these"),
        }
    }
    for other in others {
        wrong.push(format!(
            "{place} holds {other}: a joining file holds what it uses and hands on, a type to answer for, and functions"
        ));
    }
    found
}

/// Whether this makes a thing with nothing in it, `Name::new()`: a place kept until a function fills it, which decides nothing.
fn made_empty(expression: &syn::Expr) -> bool {
    let syn::Expr::Call(call) = expression else {
        return false;
    };
    let syn::Expr::Path(made) = call.func.as_ref() else {
        return false;
    };
    let last = made.path.segments.last();
    call.args.is_empty() && last.is_some_and(|step| step.ident == "new")
}

/// These tokens without each default of a type parameter that names something at the crate's root, `= crate::Name` before
/// a `>` or a `,`: a default chooses for whoever names the type with none, and nobody in the crate does.
fn without_defaults(stream: TokenStream) -> TokenStream {
    let trees: Vec<TokenTree> = stream.into_iter().collect();
    let mut out: Vec<TokenTree> = Vec::new();
    let mut at = 0;
    while at < trees.len() {
        let a_default = is_punct(trees.get(at), '=')
            && word(trees.get(at + 1)).as_deref() == Some("crate")
            && two_colons(&trees, at + 2)
            && word(trees.get(at + 4)).is_some()
            && (is_punct(trees.get(at + 5), '>') || is_punct(trees.get(at + 5), ','));
        if a_default {
            at += 5;
            continue;
        }
        out.push(match &trees[at] {
            TokenTree::Group(group) => TokenTree::Group(proc_macro2::Group::new(
                group.delimiter(),
                without_defaults(group.stream()),
            )),
            other => other.clone(),
        });
        at += 1;
    }
    out.into_iter().collect()
}

/// What is wrong with a module's joining file, and with who names what it makes.
fn wrongly_joined(
    module: &str,
    joining_file: Option<&str>,
    tests: &[&str],
    held: &Crate,
    only_for_tests: &BTreeSet<String>,
) -> Vec<String> {
    let mut wrong = Vec::new();
    let Some(place) = joining_file else {
        return wrong;
    };
    let Some(text) = held.files.get(place) else {
        return vec![format!(
            "`{module}` has no file {place}, which its entry names"
        )];
    };
    let made = joining(&format!("crates/{module}/{place}"), text, &mut wrong);
    let stem = place.rsplit('/').next().unwrap_or(place);
    let stem = stem.trim_end_matches(".rs");
    let roots: BTreeSet<String> = ["crate", "self", "super"].map(str::to_string).into();
    for (file, text) in &held.files {
        let of_the_source = file.starts_with("src/") && !only_for_tests.contains(file);
        let the_root = file == "src/lib.rs" || file == "src/main.rs";
        if !of_the_source || file == place || the_root {
            continue;
        }
        let tokens = without_defaults(text.parse().expect("the source reads as Rust tokens"));
        for name in read_text(&tokens.to_string(), &roots, Part::Program)
            .uses
            .keys()
        {
            let named = name
                .split("::")
                .find(|step| !roots.contains(*step))
                .unwrap_or("");
            if named == stem || made.names.contains(named) {
                wrong.push(format!(
                    "crates/{module}/{file} names `{name}`, which {place} makes or hands on: only the crate's root names that, \
                     and what a step needs of it is asked through the module's own trait"
                ));
            }
        }
    }
    let itself = BTreeSet::from([module.to_string()]);
    for file in tests {
        let Some(text) = held.files.get(*file) else {
            continue;
        };
        let whole = !file.starts_with("src/") || only_for_tests.contains(*file);
        let part = if whole { Part::Whole } else { Part::Tests };
        let below = if file.starts_with("src/") {
            &roots
        } else {
            &itself
        };
        let read = read_text(text, below, part);
        let mut names: Vec<String> = Vec::new();
        for name in read.uses.keys() {
            let step = name
                .split("::")
                .find(|s| *s != module && !roots.contains(*s));
            if step.is_some_and(|step| step == stem || made.names.contains(step)) {
                names.push(name.clone());
            }
        }
        names.extend(read.pairs.intersection(&made.of_types).cloned());
        for name in names {
            wrong.push(format!(
                "crates/{module}/{file} is named as a test of `{module}` alone and uses `{name}`, which {place} \
                 answers with the real modules below"
            ));
        }
    }
    wrong
}

/// Whether a function the module offers is its joining file's, so that no test alone may ask it.
fn is_joined(entry: &Alone, held: &Crate, name: &str) -> bool {
    let text = entry.joining_file.and_then(|place| held.files.get(place));
    text.is_some_and(|text| {
        let made = joining("", text, &mut Vec::new());
        let mut steps = name.split("::").skip(1);
        let first = steps.next().unwrap_or("");
        made.names.contains(first)
            || made
                .of_types
                .iter()
                .any(|of| name.ends_with(&format!("::{of}")))
    })
}

/// The traits a module's source declares, by name.
fn declared_traits(held: &Crate) -> BTreeSet<String> {
    held.files
        .iter()
        .filter(|(place, text)| place.starts_with("src/") && text.contains("trait "))
        .filter_map(|(_, text)| syn::parse_file(text).ok())
        .flat_map(|file| file.items)
        .filter_map(|item| match item {
            syn::Item::Trait(made) => Some(made.ident.to_string()),
            _ => None,
        })
        .collect()
}

/// The functions of these traits that a file answers, as `Below::all`.
fn answered_in(text: &str, declared: &BTreeSet<String>) -> BTreeSet<String> {
    let file = syn::parse_file(text).expect("a file of the module reads as Rust");
    let mut out = BTreeSet::new();
    for item in &file.items {
        let syn::Item::Impl(block) = item else {
            continue;
        };
        let of = block
            .trait_
            .as_ref()
            .and_then(|(_, path, _)| path.segments.last())
            .map(|step| step.ident.to_string());
        let Some(of) = of.filter(|name| declared.contains(name)) else {
            continue;
        };
        for one in &block.items {
            if let syn::ImplItem::Fn(function) = one {
                out.insert(format!("{of}::{}", function.sig.ident));
            }
        }
    }
    out
}

/// The functions that are what the module asks of the ones below it, and none it offers: of a trait of its own, answered in
/// its joining file with the real modules and in a file of its tests alone with a stand-in.
fn asked_below(entry: &Alone, held: &Crate) -> BTreeSet<String> {
    let text = |place: &str| held.files.get(place);
    let Some(joining) = entry.joining_file.and_then(text) else {
        return BTreeSet::new();
    };
    let declared = declared_traits(held);
    let with_the_real = answered_in(joining, &declared);
    entry
        .tests
        .iter()
        .filter_map(|place| text(place))
        .flat_map(|test| answered_in(test, &declared))
        .filter(|function| with_the_real.contains(function))
        .collect()
}

/// What is wrong with the claim that a module is tested alone.
fn not_alone(entry: &Alone, held: &Crate) -> Vec<String> {
    let module = entry.module;
    let mut wrong = Vec::new();
    let source = source_of(held, entry.joining_file);
    for (name, functions) in &source.real {
        let allowed = entry.joins.iter().find(|(n, _)| n == name);
        for function in functions {
            if !allowed.is_some_and(|(_, fns)| fns.contains(&function.as_str())) {
                let place = if function.is_empty() {
                    "outside any function".to_string()
                } else {
                    format!("in `{function}`")
                };
                wrong.push(format!(
                    "`{module}` is listed as tested alone and its source names `{name}` {place}: that is \
                     the real thing below it. Reach it through what a stand-in answers too, or list the name \
                     as plain with the reason"
                ));
            }
        }
    }
    for (name, functions) in entry.joins {
        for function in *functions {
            if !source
                .real
                .get(*name)
                .is_some_and(|f| f.contains(*function))
            {
                wrong.push(format!(
                    "`{module}`'s `{function}` no longer names `{name}`: take it off the entry"
                ));
            }
        }
    }

    wrong.extend(wrongly_joined(
        module,
        entry.joining_file,
        entry.tests,
        held,
        &source.only_for_tests,
    ));

    // The tests that show it.
    let joins: BTreeSet<&str> = entry
        .joins
        .iter()
        .flat_map(|(_, functions)| functions.iter())
        .chain(entry.through_a_join)
        .copied()
        .collect();
    let mut places: Vec<String> = entry.tests.iter().map(|t| (*t).to_string()).collect();
    if places.is_empty() {
        let below: BTreeSet<&String> = held.below.union(&held.below_in_tests).collect();
        if !below.is_empty() {
            wrong.push(format!(
                "`{module}` is listed with no test files, which is for a module that uses none, and its \
                 manifest names {}",
                joined(below)
            ));
        }
        places = held.files.keys().cloned().collect();
    }
    let all_below: BTreeSet<String> = held.below.union(&held.below_in_tests).cloned().collect();
    let (mut asked, mut tests, mut a_stand_in) = (BTreeSet::new(), 0, false);
    for place in &places {
        let Some(text) = held.files.get(place) else {
            wrong.push(format!(
                "`{module}` has no file {place}, which its entry names"
            ));
            continue;
        };
        let whole = !place.starts_with("src/") || source.only_for_tests.contains(place);
        let read = read_text(
            text,
            &all_below,
            if whole { Part::Whole } else { Part::Tests },
        );
        for name in real(&read.uses).keys() {
            wrong.push(format!(
                "crates/{module}/{place} is named as a test of `{module}` alone and uses `{name}`, which is real"
            ));
        }
        for function in &joins {
            if read.called_on.contains(*function) {
                wrong.push(format!(
                    "crates/{module}/{place} is named as a test of `{module}` alone and calls `{function}`, \
                     which opens or hands back the real thing below"
                ));
            }
        }
        asked.extend(read.calls);
        tests += read.tests;
        a_stand_in |= read.names_a_stand_in;
    }
    if tests == 0 {
        wrong.push(format!(
            "`{module}` is listed as tested alone and the files named hold no test"
        ));
    }
    if !held.below.is_empty() && !a_stand_in {
        wrong.push(format!(
            "`{module}` is listed as tested alone and no file named uses a stand-in"
        ));
    }
    let asked_below = asked_below(entry, held);
    for name in &held.offers {
        let function = name.rsplit("::").next().unwrap_or(name);
        let listed = entry.not_asked.contains(&name.as_str());
        if asked_below
            .iter()
            .any(|of| name.ends_with(&format!("::{of}")))
        {
            if listed {
                wrong.push(format!(
                    "`{name}` is what `{module}` asks of the modules below, which its stand-in answers: take it off \
                     `not_asked`"
                ));
            }
            continue;
        }
        // No test alone may ask a join, and the module's own stand-in is for the modules above it.
        if joins.contains(function) || name.contains("::stand_in::") || is_joined(entry, held, name)
        {
            continue;
        }
        match (asked.contains(function), listed) {
            (false, false) => wrong.push(format!(
                "`{name}` is offered and no test of `{module}` alone asks it: ask it there, or list it in \
                 `not_asked`"
            )),
            (true, true) => wrong.push(format!(
                "`{name}` is asked by a test of `{module}` alone: take it off `not_asked`"
            )),
            _ => {}
        }
    }
    for name in entry.not_asked {
        if !held.offers.contains(*name) {
            wrong.push(format!(
                "`{name}` is in `not_asked` and `{module}` offers no such function"
            ));
        }
    }
    wrong
}

/// What is wrong with a module's place on the list of those not tested alone yet.
fn not_yet_is_wrong(entry: &NotYet, held: &Crate) -> Vec<String> {
    let module = entry.module;
    let source = source_of(held, entry.joining_file);
    let found = source.real;
    let of = |name: &String| name.split("::").next().unwrap_or("").to_string();
    let needs: BTreeSet<String> = found.keys().map(of).collect();
    let stated: BTreeSet<String> = entry.needs.iter().map(|n| (*n).to_string()).collect();
    if needs.is_empty() {
        return vec![format!(
            "`{module}` needs nothing real below it any more: take it off the list of modules not tested \
             alone, lower the number allowed, and name its tests in the list of those that are"
        )];
    }
    let mut wrong = wrongly_joined(
        module,
        entry.joining_file,
        entry.tests,
        held,
        &source.only_for_tests,
    );
    for file in entry.tests {
        if !held.files.contains_key(*file) {
            wrong.push(format!(
                "`{module}` has no test file {file}, which its entry names"
            ));
        }
    }
    for one in stated.difference(&needs) {
        wrong.push(format!(
            "`{module}` no longer needs anything real of `{one}`: take `{one}` off its entry"
        ));
    }
    for one in needs.difference(&stated) {
        let names = found.keys().filter(|name| of(name) == *one);
        wrong.push(format!(
            "`{module}` needs one module more than its entry says, `{one}`, for {}: reach it through what a \
             stand-in answers too",
            joined(names)
        ));
    }
    if entry.why.trim().is_empty() {
        wrong.push(format!("`{module}` is on the list with no reason"));
    }
    wrong
}

/// Everything wrong with the two tables, held against the module list and the crates.
fn judge(
    modules: &[String],
    crates: &BTreeMap<String, Crate>,
    alone: &[Alone],
    not_yet: &[NotYet],
    allowed: usize,
) -> Vec<String> {
    let mut wrong = Vec::new();
    for module in modules {
        let listed = alone.iter().filter(|e| e.module == module).count()
            + not_yet.iter().filter(|e| e.module == module).count();
        match listed {
            1 => {}
            0 => wrong.push(format!(
                "`{module}` is in docs/modules.md and on neither list: say whether it is tested alone"
            )),
            _ => wrong.push(format!("`{module}` is listed {listed} times")),
        }
    }
    let named = alone
        .iter()
        .map(|e| e.module)
        .chain(not_yet.iter().map(|e| e.module));
    for module in named {
        if !modules.iter().any(|m| m == module) {
            wrong.push(format!(
                "`{module}` is listed and is no module of docs/modules.md"
            ));
        }
    }
    if not_yet.len() > allowed {
        wrong.push(format!(
            "{} modules are listed as not tested alone and {allowed} are allowed: the number only goes down. \
             A new module is tested alone from its first change",
            not_yet.len()
        ));
    }
    if not_yet.len() < allowed {
        wrong.push(format!(
            "{} modules are listed as not tested alone and {allowed} are allowed: lower the number allowed",
            not_yet.len()
        ));
    }
    for entry in alone {
        if let Some(held) = crates.get(entry.module) {
            wrong.extend(not_alone(entry, held));
        }
    }
    for entry in not_yet {
        if let Some(held) = crates.get(entry.module) {
            wrong.extend(not_yet_is_wrong(entry, held));
        }
    }
    wrong
}

// =================================================================================================================
// The repository
// =================================================================================================================

#[path = "shared/the_modules.rs"]
#[allow(dead_code)]
mod the_modules;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/host sits two folders below the workspace root")
        .to_path_buf()
}

/// The modules of section 2 of docs/modules.md, in its order.
fn modules_of(modules_md: &str) -> Vec<String> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in modules_md.lines() {
        if line.starts_with("## ") {
            inside = line.starts_with("## 2.");
        } else if let Some(rest) = line.strip_prefix("### ").filter(|_| inside)
            && !rest.contains("not a crate")
        {
            out.extend(rest.split_whitespace().next().map(str::to_string));
        }
    }
    out
}

fn rust_files(root: &Path, folder: &Path, into: &mut BTreeMap<String, String>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries {
        let path = entry.expect("a folder entry can be read").path();
        if path.is_dir() {
            rust_files(root, &path, into);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let place = path.strip_prefix(root).expect("a file of the crate");
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{} cannot be read: {e}", path.display()));
            into.insert(place.to_string_lossy().into_owned(), text);
        }
    }
}

/// The modules a manifest names: outside the section for tests, and in it.
fn named_by(manifest: &str, modules: &[String]) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut below, mut in_tests) = (BTreeSet::new(), BTreeSet::new());
    let mut section = "";
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
            continue;
        }
        let name = line.split(['=', '.']).next().unwrap_or("").trim();
        if section.ends_with("dependencies]") && modules.iter().any(|m| m == name) {
            if section.ends_with("dev-dependencies]") {
                in_tests.insert(name.to_string());
            } else {
                below.insert(name.to_string());
            }
        }
    }
    (below, in_tests)
}

/// The functions the interface documents list, by the module each belongs to. `public_names.rs` holds the lists
/// equal to the code.
fn offered() -> BTreeMap<String, BTreeSet<String>> {
    let root = workspace_root();
    let folder = root.join("docs/interfaces");
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in fs::read_dir(&folder).expect("docs/interfaces") {
        let path = entry.expect("an interface document can be listed").path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let text = the_modules::document(&root, &path);
        let (mut inside, mut fenced) = (false, false);
        for line in text.lines() {
            if line.starts_with("## ") && !fenced {
                inside = line.ends_with("How each function is called");
            } else if line.starts_with("```") {
                fenced = inside && !fenced;
            } else if fenced && inside {
                let line = line
                    .trim_start_matches("async ")
                    .trim_start_matches("unsafe ");
                let name: String = line
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == ':')
                    .collect();
                if name.contains("::") && !line.starts_with(' ') {
                    let module = name.split("::").next().unwrap_or("").to_string();
                    out.entry(module).or_default().insert(name);
                }
            }
        }
    }
    out
}

/// The public functions of a program's own files, `host::designs::hold` for `hold` in `src/designs.rs`: outside its tests,
/// and outside its joining file, whose functions no test alone may ask.
fn own_functions(module: &str, files: &BTreeMap<String, String>) -> BTreeSet<String> {
    fn of(items: &[syn::Item], out: &mut Vec<String>) {
        let for_tests = |attributes: &[syn::Attribute]| {
            attributes.iter().any(|a| {
                let text = written(a).to_string();
                a.path().is_ident("cfg") && text.contains("test")
            })
        };
        let public = |vis: &syn::Visibility| !matches!(vis, syn::Visibility::Inherited);
        for item in items {
            match item {
                syn::Item::Fn(f) if public(&f.vis) && !for_tests(&f.attrs) => {
                    out.push(f.sig.ident.to_string());
                }
                syn::Item::Impl(block) if !for_tests(&block.attrs) => {
                    for one in &block.items {
                        if let syn::ImplItem::Fn(f) = one
                            && public(&f.vis)
                            && !for_tests(&f.attrs)
                        {
                            out.push(f.sig.ident.to_string());
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let mut found = BTreeSet::new();
    for (place, text) in files {
        let stem = place
            .strip_prefix("src/")
            .and_then(|p| p.strip_suffix(".rs"));
        let Some(stem) = stem.filter(|stem| !stem.contains('/') && *stem != "as_it_runs") else {
            continue;
        };
        let mut names = Vec::new();
        of(
            &syn::parse_file(text)
                .expect("the source reads as Rust")
                .items,
            &mut names,
        );
        found.extend(names.iter().map(|name| format!("{module}::{stem}::{name}")));
    }
    found
}

fn every_crate(modules: &[String]) -> BTreeMap<String, Crate> {
    let mut offers = offered();
    let folders = the_modules::crate_folders(&workspace_root());
    let mut out = BTreeMap::new();
    for module in modules {
        // A module with no crate yet is for `module_uses.rs` to say; here it is on neither list.
        let Some(root) = folders.get(module) else {
            continue;
        };
        let manifest = fs::read_to_string(root.join("Cargo.toml")).expect("a crate has a manifest");
        let (below, below_in_tests) = named_by(&manifest, modules);
        let mut files = BTreeMap::new();
        rust_files(root, &root.join("src"), &mut files);
        rust_files(root, &root.join("tests"), &mut files);
        let offers = offers
            .remove(module)
            .unwrap_or_else(|| own_functions(module, &files));
        let held = Crate {
            files,
            below,
            below_in_tests,
            offers,
        };
        out.insert(module.clone(), held);
    }
    out
}

fn the_modules() -> Vec<String> {
    let text =
        fs::read_to_string(workspace_root().join("docs/modules.md")).expect("docs/modules.md");
    modules_of(&text)
}

#[test]
fn every_module_is_tested_alone_or_on_the_list_that_only_gets_shorter() {
    let modules = the_modules();
    assert!(modules.len() >= 14, "the module list is read: {modules:?}");
    let crates = every_crate(&modules);
    let wrong = judge(&modules, &crates, ALONE, NOT_YET, ALLOWED_NOT_YET);
    assert!(
        wrong.is_empty(),
        "what this file says of a module and what its code says differ:\n{}",
        wrong.join("\n")
    );
}

/// Prints, for each module, what stands in the way: `cargo test -p host --test tested_alone -- --ignored --nocapture`.
#[test]
#[ignore = "prints what each module needs of the real code below it; it checks nothing"]
fn print_what_each_module_needs() {
    let modules = the_modules();
    for (module, held) in every_crate(&modules) {
        let real = source_of(&held, None).real;
        println!("## {module}: {} real names", real.len());
        for (name, functions) in real {
            println!("{name}: {}", joined(functions));
        }
    }
}

// =================================================================================================================
// The judgement on made-up modules: each failure is seen to fail
// =================================================================================================================

/// A made-up crate of these files, which uses these modules and offers these functions.
fn made_up(files: &[(&str, &str)], below: &[&str], offers: &[&str]) -> Crate {
    let set = |names: &[&str]| names.iter().map(|n| (*n).to_string()).collect();
    Crate {
        files: files
            .iter()
            .map(|(place, text)| ((*place).to_string(), (*text).to_string()))
            .collect(),
        below: set(below),
        below_in_tests: BTreeSet::new(),
        offers: set(offers),
    }
}

/// `views`, made up: `lib` is its source, and one test file asks its one function on a stand-in.
fn views_of(lib: &str) -> BTreeMap<String, Crate> {
    let test =
        "use graph::stand_in::StandInReader; #[test] fn t() { views::ask(&StandInReader::new()); }";
    let files = [("src/lib.rs", lib), ("tests/alone.rs", test)];
    let held = made_up(&files, &["graph"], &["views::ask"]);
    BTreeMap::from([("views".to_string(), held)])
}

const ON_A_READER: &str = "use graph::Reader; pub fn ask(of: &dyn Reader) {}";
const ON_A_VIEW: &str = "use graph::{Reader, View}; pub fn ask(of: &View) {}";

fn views_is_alone() -> Alone {
    Alone {
        module: "views",
        joins: &[],
        through_a_join: &[],
        joining_file: None,
        tests: &["tests/alone.rs"],
        not_asked: &[],
    }
}

fn views_is_not_yet(needs: &'static [&'static str]) -> NotYet {
    NotYet {
        module: "views",
        needs,
        why: "made up",
        joining_file: None,
        tests: &[],
    }
}

fn views_alone() -> Vec<String> {
    vec!["views".to_string()]
}

/// That there is exactly one thing wrong, and that it says this.
fn says(wrong: &[String], this: &str) {
    assert_eq!(wrong.len(), 1, "{wrong:#?}");
    assert!(wrong[0].contains(this), "{wrong:#?}");
}

#[test]
fn a_module_listed_right_passes_on_either_list() {
    let judged = judge(
        &views_alone(),
        &views_of(ON_A_READER),
        &[views_is_alone()],
        &[],
        0,
    );
    assert_eq!(judged, Vec::<String>::new());
    let judged = judge(
        &views_alone(),
        &views_of(ON_A_VIEW),
        &[],
        &[views_is_not_yet(&["graph"])],
        1,
    );
    assert_eq!(judged, Vec::<String>::new());
}

#[test]
fn a_module_on_neither_list_on_both_or_of_no_document_fails() {
    let crates = views_of(ON_A_READER);
    let mut modules = views_alone();
    modules.push("new".to_string());
    says(
        &judge(&modules, &crates, &[views_is_alone()], &[], 0),
        "`new` is in docs/modules.md and on neither list",
    );
    let both = judge(
        &views_alone(),
        &crates,
        &[views_is_alone(), views_is_alone()],
        &[],
        0,
    );
    says(&both, "`views` is listed 2 times");
    let none = judge(&[], &BTreeMap::new(), &[views_is_alone()], &[], 0);
    says(&none, "`views` is listed and is no module");
}

#[test]
fn a_module_put_on_the_not_yet_list_beyond_the_number_fails_and_so_does_a_number_not_lowered() {
    let crates = views_of(ON_A_VIEW);
    let entry = || [views_is_not_yet(&["graph"])];
    says(
        &judge(&views_alone(), &crates, &[], &entry(), 0),
        "0 are allowed: the number only goes down",
    );
    says(
        &judge(&views_alone(), &crates, &[], &entry(), 2),
        "lower the number allowed",
    );
}

#[test]
fn a_module_that_has_become_testable_alone_is_taken_off_the_not_yet_list() {
    let judged = judge(
        &views_alone(),
        &views_of(ON_A_READER),
        &[],
        &[views_is_not_yet(&["graph"])],
        1,
    );
    says(
        &judged,
        "`views` needs nothing real below it any more: take it off",
    );
}

#[test]
fn a_module_that_needs_one_module_fewer_or_one_more_than_its_entry_says_fails() {
    let crates = views_of(ON_A_VIEW);
    let judged = judge(
        &views_alone(),
        &crates,
        &[],
        &[views_is_not_yet(&["graph", "store"])],
        1,
    );
    says(&judged, "no longer needs anything real of `store`");
    let judged = judge(&views_alone(), &crates, &[], &[views_is_not_yet(&[])], 1);
    says(
        &judged,
        "needs one module more than its entry says, `graph`, for `graph::View`",
    );
}

#[test]
fn a_real_name_in_the_source_of_a_module_listed_as_alone_fails_wherever_it_stands() {
    let judged = |lib: &str| judge(&views_alone(), &views_of(lib), &[views_is_alone()], &[], 0);
    says(&judged(ON_A_VIEW), "names `graph::View` in `ask`");
    says(
        &judged("pub struct Held { of: graph::Design }"),
        "names `graph::Design` outside any function",
    );
    // Under another name, called in full, inside a macro, handed on, or brought in with everything else.
    says(
        &judged("use graph::View as Seen; fn f(x: Seen) {}"),
        "`graph::View` in `f`",
    );
    says(
        &judged("fn f() { graph::Design::in_memory(); }"),
        "`graph::Design` in `f`",
    );
    says(
        &judged("fn f() { vec![graph::key_spaces()]; }"),
        "`graph::key_spaces` in `f`",
    );
    says(
        &judged("pub use graph::Batch;"),
        "`graph::Batch` outside any function",
    );
    says(&judged("use graph::*;"), "`graph::*` outside any function");
    // Code built for tests, and a module's own name that reads the same, are not it.
    let own = "#[cfg(test)] mod tests { use graph::View; fn f(x: View) {} } fn g() { crate::graph::View; }";
    assert_eq!(judged(own), Vec::<String>::new());
}

#[test]
fn a_function_of_a_plain_value_that_reads_a_design_is_real() {
    let judged = |lib: &str| {
        let files = [("src/lib.rs", lib)];
        source_of(&made_up(&files, &["views"], &[]), None).real
    };
    let named = |lib: &str| judged(lib).into_keys().collect::<Vec<_>>();
    let table = "use views::Withdrawn; fn table() -> Withdrawn { Withdrawn { by_type: t() } }";
    assert_eq!(named(table), Vec::<String>::new());
    let asked = "fn f(d: &views::Withdrawn) { d.is_withdrawn_in(view, id); }";
    assert_eq!(named(asked), ["views::Withdrawn::is_withdrawn_in"]);
    let built = "use views::Network; fn f(n: &Network) { Network::build(view, def); }";
    assert_eq!(named(built), ["views::Network::build"]);
}

#[test]
fn a_join_is_allowed_in_the_functions_named_and_in_no_other() {
    let entry = |functions| Alone {
        joins: functions,
        ..views_is_alone()
    };
    let lib = "use graph::Design; pub fn open() -> Design { Design::open() } pub fn ask(of: &dyn graph::Reader) {}";
    let judged = |lib, joins| judge(&views_alone(), &views_of(lib), &[entry(joins)], &[], 0);
    assert_eq!(
        judged(lib, &[("graph::Design", &["open"])]),
        Vec::<String>::new()
    );
    let more = "use graph::Design; fn open() -> Design { Design::open() } fn also(of: Design) {}";
    says(
        &judged(more, &[("graph::Design", &["open"])]),
        "`graph::Design` in `also`",
    );
    says(
        &judged(ON_A_READER, &[("graph::Design", &["open"])]),
        "`views`'s `open` no longer names `graph::Design`",
    );
}

/// What is wrong when the made-up `views` is listed as alone on the word of this test file.
fn shown_by(test: &str, entry: Alone) -> Vec<String> {
    let files = [("src/lib.rs", ON_A_READER), ("tests/alone.rs", test)];
    let held = made_up(&files, &["graph"], &["views::ask"]);
    judge(
        &views_alone(),
        &BTreeMap::from([("views".to_string(), held)]),
        &[entry],
        &[],
        0,
    )
}

#[test]
fn a_test_that_does_not_show_it_fails() {
    let real = "use graph::stand_in::StandInReader; #[test] fn t() { views::ask(&graph::Design::in_memory()); }";
    says(
        &shown_by(real, views_is_alone()),
        "uses `graph::Design`, which is real",
    );
    let no_stand_in = "#[test] fn t() { views::ask(&Mine); }";
    says(
        &shown_by(no_stand_in, views_is_alone()),
        "no file named uses a stand-in",
    );
    let no_test =
        "use graph::stand_in::StandInReader; fn t() { views::ask(&StandInReader::new()); }";
    says(
        &shown_by(no_test, views_is_alone()),
        "the files named hold no test",
    );
    let asks_nothing =
        "use graph::stand_in::StandInReader; #[test] fn ask() { StandInReader::new(); }";
    says(
        &shown_by(asks_nothing, views_is_alone()),
        "`views::ask` is offered and no test of `views` alone asks it",
    );
    let through = Alone {
        through_a_join: &["in_memory"],
        ..views_is_alone()
    };
    let by_the_way = "use graph::stand_in::StandInReader; #[test] fn t() { views::ask(&views::Own::in_memory()); }";
    says(
        &shown_by(by_the_way, through),
        "calls `in_memory`, which opens",
    );
    let asked =
        "use graph::stand_in::StandInReader; #[test] fn t() { views::ask(&StandInReader::new()); }";
    let listed = Alone {
        not_asked: &["views::ask"],
        ..views_is_alone()
    };
    says(&shown_by(asked, listed), "take it off `not_asked`");
}

/// What is wrong when the made-up `views` keeps what it asks of `graph` in a joining file: its text, that of another
/// source file, and that of the test.
fn joined_by(file: &str, other: &str, test: &str) -> Vec<String> {
    let lib = "pub trait Below { fn all(&self); } pub fn ask(of: &dyn Below) { of.all() } mod as_it_runs; mod other;
         pub use as_it_runs::{AsItRuns, Design};";
    let files = [
        ("src/lib.rs", lib),
        ("src/as_it_runs.rs", file),
        ("src/other.rs", other),
        ("tests/alone.rs", test),
    ];
    let held = made_up(&files, &["graph"], &["views::ask", "views::Asks::new"]);
    let entry = Alone {
        joining_file: Some("src/as_it_runs.rs"),
        ..views_is_alone()
    };
    judge(
        &views_alone(),
        &BTreeMap::from([("views".to_string(), held)]),
        &[entry],
        &[],
        0,
    )
}

const HANDS_ON: &str = "pub use graph::Design; use crate::Below; pub struct AsItRuns(Design);
     impl Below for AsItRuns { fn all(&self) { self.0.every(|| graph::View::of(&self.0)) } }
     impl crate::other::Asks { pub fn new() -> Self { Self::over(AsItRuns::open()) } }";
const NAMES_NOTHING_REAL: &str = "pub struct Asks<B = crate::AsItRuns> { of: B }";
const ON_A_STAND_IN: &str = "use graph::stand_in::StandInReader; #[test] fn t() { views::ask(&Mine(StandInReader::new())); }";

#[test]
fn a_joining_file_that_hands_every_ask_on_may_name_what_is_real() {
    let judged = joined_by(HANDS_ON, NAMES_NOTHING_REAL, ON_A_STAND_IN);
    assert_eq!(judged, Vec::<String>::new());
}

/// What the module asks of the ones below it is no function it offers, once a stand-in of its tests answers it: it stands on no
/// list. One that only the real modules answer is asked by no test alone, and is said so.
#[test]
fn what_a_stand_in_answers_is_asked_of_below_and_not_offered() {
    let judged = |test: &str, not_asked: &'static [&'static str]| {
        let lib = "pub trait Below { fn all(&self); } pub fn ask(of: &dyn Below) { of.all() } mod as_it_runs;
             pub use as_it_runs::{AsItRuns, Design};";
        let joining = "pub use graph::Design; use crate::Below; pub struct AsItRuns(Design);
             impl Below for AsItRuns { fn all(&self) { self.0.every() } }";
        let files = [
            ("src/lib.rs", lib),
            ("src/as_it_runs.rs", joining),
            ("tests/alone.rs", test),
        ];
        let held = made_up(&files, &["graph"], &["views::ask", "views::Below::all"]);
        let entry = Alone {
            joining_file: Some("src/as_it_runs.rs"),
            not_asked,
            ..views_is_alone()
        };
        let crates = BTreeMap::from([("views".to_string(), held)]);
        judge(&views_alone(), &crates, &[entry], &[], 0)
    };
    let answered = format!("{ON_A_STAND_IN} impl views::Below for Mine {{ fn all(&self) {{}} }}");
    assert_eq!(judged(&answered, &[]), Vec::<String>::new());
    says(
        &judged(&answered, &["views::Below::all"]),
        "which its stand-in answers: take it off `not_asked`",
    );
    says(
        &judged(ON_A_STAND_IN, &[]),
        "`views::Below::all` is offered and no test of `views` alone asks it",
    );
    let of_another = answered.replace("views::Below", "Clone");
    says(
        &judged(&of_another, &[]),
        "no test of `views` alone asks it",
    );
}

/// A joining file may keep one place that is made empty, which a function of it fills; a place made with anything in it is not
/// handed on, and no other file names either.
#[test]
fn a_joining_file_may_keep_a_place_that_is_made_empty() {
    let keeps =
        |made: &str| format!("{HANDS_ON} static KEPT: std::sync::OnceLock<Vec<u8>> = {made};");
    let empty = keeps("std::sync::OnceLock::new()");
    assert_eq!(
        joined_by(&empty, NAMES_NOTHING_REAL, ON_A_STAND_IN),
        Vec::<String>::new()
    );
    for made in [
        "std::sync::OnceLock::from(all())",
        "Kept::new(all())",
        "Kept { all: 1 }",
    ] {
        says(
            &joined_by(&keeps(made), NAMES_NOTHING_REAL, ON_A_STAND_IN),
            "holds an item that is none of these",
        );
    }
    let names_it = "pub struct Asks<B = crate::AsItRuns> { of: B } fn all() { crate::as_it_runs::KEPT.get(); }";
    assert!(!joined_by(&empty, names_it, ON_A_STAND_IN).is_empty());
}

/// A module on the way there hands some asks on already: what its joining file names is not counted as its need, and the
/// file and the tests on stand-ins are held to the same.
#[test]
fn a_module_not_tested_alone_yet_may_hand_some_asks_on() {
    let on_the_way = |file: &str, test: &str| {
        let files = [
            (
                "src/lib.rs",
                "mod as_it_runs; pub fn ask() { store::Store::open(); }",
            ),
            ("src/as_it_runs.rs", file),
            ("tests/alone.rs", test),
        ];
        let entry = NotYet {
            joining_file: Some("src/as_it_runs.rs"),
            tests: &["tests/alone.rs"],
            ..views_is_not_yet(&["store"])
        };
        let held = made_up(&files, &["graph", "store"], &["views::ask"]);
        judge(
            &views_alone(),
            &BTreeMap::from([("views".to_string(), held)]),
            &[],
            &[entry],
            1,
        )
    };
    let hands_on = "pub struct AsItRuns; pub fn open() { graph::Design::open() }";
    let test = "#[test] fn t() { views::ask(); }";
    assert_eq!(on_the_way(hands_on, test), Vec::<String>::new());
    let decides = "pub fn open() { if true { graph::Design::open() } }";
    says(&on_the_way(decides, test), "is more than one ask handed on");
    let joined = "#[test] fn t() { views::ask(); views::AsItRuns; }";
    says(
        &on_the_way(hands_on, joined),
        "is named as a test of `views` alone and uses `views::AsItRuns`",
    );
}

#[test]
fn a_joining_file_that_decides_anything_fails() {
    for body in [
        "if self.0.is_open() { self.0.every() }",
        "match self.0 { _ => {} }",
        "for one in self.0.all() {}",
        "while self.0.next() {}",
        "self.0.open()?",
        "self.0.is_open() && self.0.every()",
        "self.0.is_open() || self.0.every()",
        "let all = self.0.every(); all",
        "",
    ] {
        let file = format!(
            "use crate::Below; pub struct AsItRuns(graph::Design); impl Below for AsItRuns {{ fn all(&self) {{ {body} }} }}"
        );
        says(
            &joined_by(&file, NAMES_NOTHING_REAL, ON_A_STAND_IN),
            "`all` in crates/views/src/as_it_runs.rs is more than one ask handed on",
        );
    }
    says(
        &joined_by(
            &format!("{HANDS_ON} macro_rules! hidden {{ () => {{}} }}"),
            NAMES_NOTHING_REAL,
            ON_A_STAND_IN,
        ),
        "holds an item that is none of these",
    );
}

#[test]
fn what_a_joining_file_makes_is_named_by_no_other_file_and_no_test_alone() {
    for other in [
        "use crate::Design; fn f(of: &Design) {}",
        "fn f(of: &crate::AsItRuns) {}",
        "fn f(of: &super::as_it_runs::AsItRuns) {}",
        "struct Held { of: crate::Design }",
    ] {
        says(
            &joined_by(HANDS_ON, other, ON_A_STAND_IN),
            "only the crate's root names that",
        );
    }
    for used in [
        "views::AsItRuns",
        "views::Asks::new()",
        "views::Design::of()",
    ] {
        let test = ON_A_STAND_IN.replace("views::ask", &format!("{used}; views::ask"));
        says(
            &joined_by(HANDS_ON, NAMES_NOTHING_REAL, &test),
            "answers with the real modules below",
        );
    }
    // The other source files are read as they are for any module.
    says(
        &joined_by(HANDS_ON, "fn f(of: &graph::View) {}", ON_A_STAND_IN),
        "names `graph::View` in `f`",
    );
}

#[test]
fn what_runs_on_the_real_store_only_with_its_switch_on_is_not_read_as_a_test_alone() {
    let test = "use graph::stand_in::StandInReader;
         #[cfg(feature = \"rocksdb\")] use graph::Design;
         enum On { Memory, #[cfg(feature = \"rocksdb\")] Disk(Design), }
         #[test] fn t() { match x { On::Memory => views::ask(&StandInReader::new()),
             #[cfg(feature = \"rocksdb\")] On::Disk(d) => { Design::open(d); } } }";
    assert_eq!(shown_by(test, views_is_alone()), Vec::<String>::new());
}

#[test]
fn a_module_with_no_test_files_named_must_use_no_module() {
    let entry = Alone {
        tests: &[],
        ..views_is_alone()
    };
    let judged = judge(&views_alone(), &views_of(ON_A_READER), &[entry], &[], 0);
    says(
        &judged,
        "for a module that uses none, and its manifest names `graph`",
    );
}

#[test]
fn a_programs_own_public_functions_are_what_its_tests_are_held_to() {
    let own = "pub fn ask() {} fn quiet() {} pub struct S; impl S { pub fn on(&self) {} fn off(&self) {} \
               #[cfg(test)] pub fn for_a_test(&self) {} } #[cfg(test)] mod tests { pub fn t() {} }";
    let files = [
        ("src/one.rs", own),
        ("src/as_it_runs.rs", "pub fn new() {}"),
        ("src/alone/mod.rs", "pub fn made() {}"),
        ("tests/one.rs", "pub fn helps() {}"),
    ];
    let held = files.map(|(place, text)| (place.to_string(), text.to_string()));
    let found = own_functions("views", &BTreeMap::from(held));
    assert_eq!(joined(&found), "`views::one::ask`, `views::one::on`");
}

#[test]
fn a_program_starts_on_its_joining_file_and_its_tests_alone_may_not() {
    let main = "#[cfg(test)] mod alone; mod as_it_runs; use as_it_runs::AsItRuns; pub trait Below { fn all(&self); }
                fn main() { ask(&AsItRuns::open()); } pub fn ask(of: &dyn Below) { of.all() }";
    let judged = |test: &str| {
        let files = [
            ("src/main.rs", main),
            ("src/as_it_runs.rs", HANDS_ON),
            ("src/alone/mod.rs", test),
        ];
        let entry = Alone {
            joining_file: Some("src/as_it_runs.rs"),
            tests: &["src/alone/mod.rs"],
            ..views_is_alone()
        };
        let held = made_up(&files, &["graph"], &["views::ask"]);
        let crates = BTreeMap::from([("views".to_string(), held)]);
        judge(&views_alone(), &crates, &[entry], &[], 0)
    };
    let alone = "use graph::stand_in::StandInReader; #[test] fn t() { crate::ask(&Mine(StandInReader::new())); }";
    assert_eq!(judged(alone), Vec::<String>::new());
    let real = alone.replace("&Mine(StandInReader::new())", "&crate::AsItRuns::open()");
    says(&judged(&real), "answers with the real modules below");
}

#[test]
fn tests_in_the_source_that_need_the_real_store_are_neither_the_program_nor_tests_alone() {
    let on_the_disk = "use graph::Reader; pub fn ask(of: &dyn Reader) {}
        #[cfg(all(test, feature = \"rocksdb\"))] mod on_the_disk { fn f() { graph::Design::open(); } }
        #[cfg(test)] mod tests { use graph::stand_in::StandInReader;
            #[tokio::test(flavor = \"multi_thread\")] async fn t() { super::ask(&StandInReader::new()); }
            #[cfg(feature = \"rocksdb\")] #[test] fn on_disk() { graph::Design::open(); } }";
    let entry = Alone {
        tests: &["src/lib.rs"],
        ..views_is_alone()
    };
    let held = made_up(&[("src/lib.rs", on_the_disk)], &["graph"], &["views::ask"]);
    let crates = BTreeMap::from([("views".to_string(), held)]);
    assert_eq!(
        judge(&views_alone(), &crates, &[entry], &[], 0),
        Vec::<String>::new()
    );
}
