//! `add_requirement`'s near-match check (detailed design 6, section 3, step 2; choice K2), called as `callpath` calls
//! the tool: the arguments checked first, then the handler in a batch committed only on a reply.
//!
//! Restated from reflow2 0.105.0's tests of the check, for the one checking constructor served so far:
//! `crates/reflow2-mcp/tests/search_first_fires_at_the_tool.rs` (every test but the capability one, which is
//! restated the other way round below); `a_near_match_across_types_or_within_reasoning_is_a_note.rs` (the
//! requirement's part of each test but the last, which replays a design exported from flo2.io, a real design, and is
//! not restated); and `the_near_match_report_is_not_cut_at_three.rs`, with requirements in place of decisions. A
//! record of a type whose constructor is not served yet is written through a batch. Then the tests of what the
//! documents add: the batch's own records are counted (choice T5), and a check that could not run says so and
//! claims nothing (detailed design 6, section 5). Hand-made fixtures only.

use std::time::Duration;

use graph::{Expect, Properties, Reader as _, Value as GraphValue, WriterFacts};
use serde_json::{Value, json};
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::{Assembled, key_spaces, put_together};
use tools::list::captured_entry;
use tools::served::{Files, Given};

/// The pair used throughout `search_first_fires_at_the_tool.rs`: one idea, in different words.
const IDEA_A: &str = "A lost reading heals itself because the outdoor unit sends cumulative \
                      totals rather than deltas, so a dropped packet costs nothing.";
const IDEA_B: &str = "The outdoor unit sends cumulative totals rather than deltas so that a lost \
                      reading heals itself and a dropped packet costs nothing.";

/// One idea in one vocabulary, long enough for the check to judge, used verbatim on both sides.
const SAID: &str = "The read-back keeps the words of every claim it returns and pages through \
                    the rest of the proof in order instead of blanking the prose.";

struct Fixture {
    open: Assembled,
}

/// A served tool that writes, by its name: its handler as the served list holds it, which is the one way in.
fn writes(name: &str) -> fn(&Given<'_>, &mut graph::Batch) -> Answer {
    match tools::served::find(name).map(|tool| tool.handler) {
        Some(tools::served::Handler::Writes(handler)) => handler,
        _ => panic!("`{name}` is not a served tool that writes"),
    }
}

fn empty() -> Fixture {
    let store = store::Store::open(
        &store::Place::Memory,
        &key_spaces(),
        store::OpenMode::MakeNew,
    )
    .unwrap();
    Fixture {
        open: put_together(
            &store::Place::Memory,
            store,
            Some(("8888888888888888".into(), "near".into())),
        )
        .unwrap(),
    }
}

fn text(pairs: &[(&str, &str)]) -> Properties {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), GraphValue::String(v.to_string())))
        .collect()
}

impl Fixture {
    fn put(&self, record_type: &str, id: &str, properties: Properties) {
        let mut batch = self.batch();
        batch
            .put_record(record_type, id, properties, Expect::New)
            .unwrap();
        batch.commit().unwrap();
    }

    fn batch(&self) -> graph::Batch {
        self.open
            .design()
            .batch(Duration::from_secs(10), WriterFacts::nobody("a test"))
            .unwrap()
    }

    /// `add_requirement` in `batch`, as `callpath` runs it once the batch is open.
    fn add_in(&self, batch: &mut graph::Batch, args: Value) -> Result<Value, String> {
        let mut args = args.as_object().cloned().unwrap();
        let entry = captured_entry("add_requirement").unwrap();
        let violations = check(&entry.input_schema, &args);
        if !violations.is_empty() {
            return Err(refusal("add_requirement", &violations, Transport::Session));
        }
        args.remove("echo");
        let identity = self.open.design().identity();
        let given = Given {
            args,
            design: &identity,
            views: self.open.views(),
            search: self.open.search(),
            budget_chars: None,
            files: Files::Served,
            today: "2026-12-07".into(),
            transport: tools::arguments::Transport::Session,
            session: Default::default(),
        };
        match writes("add_requirement")(&given, batch) {
            Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
            Answer::Refusal(w)
            | Answer::BadArguments(w)
            | Answer::BadArgumentsWithData(w, _)
            | Answer::NotAllowed(w)
            | Answer::Failure(w) => Err(w),
            other => panic!("{other:?}"),
        }
    }

    /// `add_requirement` in a batch of its own, committed only on a reply.
    fn add(&self, args: Value) -> Result<Value, String> {
        let mut batch = self.batch();
        let answer = self.add_in(&mut batch, args);
        if answer.is_ok() {
            batch.commit().unwrap();
        } else {
            batch.discard();
        }
        answer
    }

    fn holds(&self, record_type: &str, id: &str) -> bool {
        self.open
            .design()
            .view()
            .record(record_type, id)
            .unwrap()
            .is_some()
    }
}

fn req(id: &str, name: &str, statement: &str) -> Value {
    json!({"id": id, "name": name, "statement": statement})
}

fn seeded_with_idea_a() -> Fixture {
    let f = empty();
    f.add(req(
        "req:offline-sync",
        "The reading store heals a lost reading",
        IDEA_A,
    ))
    .unwrap();
    f
}

fn near_matches(reply: &Value) -> Vec<(String, String)> {
    reply["search_first"]["near_matches"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|m| {
                    (
                        m["node_id"].as_str().unwrap().to_string(),
                        m["node_type"].as_str().unwrap().to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_near_duplicate_is_refused_and_both_routes_are_named() {
    let f = seeded_with_idea_a();
    let msg = f
        .add(req(
            "req:cumulative-totals",
            "Lost readings heal themselves",
            IDEA_B,
        ))
        .expect_err("a near duplicate must not be created silently");
    assert!(msg.contains("req:offline-sync"), "{msg}");
    assert!(
        msg.contains("SHARPEN") && msg.contains("distinct_from"),
        "{msg}"
    );
}

/// reflow2 0.105.0's refusal of `req:cumulative-totals` when `req:offline-sync` reads alike, word for word.
const REFUSED_AS_NEAR_OFFLINE_SYNC: &str = "The design already says something close to this, so `req:cumulative-totals` was NOT \
         created. Read these and decide — sharpening an existing node, starting a new one and replacing an old \
         one are different acts, and this is the moment to choose:\n\n  req:offline-sync (Requirement) — The \
         reading store heals a lost reading\n\nTHREE WAYS ON, all deliberate, and whichever you take is kept on \
         the record:\n  SHARPEN — call this same tool with the EXISTING id of a Requirement above. Constructors \
         merge, so what you pass overwrites and what you omit survives; nothing is lost and the new detail lands \
         on the node that already holds the idea.\n  START A NEW ONE — call again with `distinct_from: \
         [\"req:offline-sync\"]`. The new node keeps them as the ones you read and judged a different thing.\n  \
         REPLACE AN OLD ONE — if this one TAKES THE PLACE of a Requirement above (rebuilt, re-scoped or renamed \
         under a new node), call again with `replaces: [\"req:offline-sync\"]`. The old node's ending is \
         recorded, and this one OBSOLETES it — so the old node no longer reads as work nobody replaced.\n\nThis \
         is not a duplicate accusation. Saying the same thing twice in different words is sometimes real \
         signal, which is why more than one route exists and why nothing was merged for you.";

/// The refusal in reflow2's words, whole: the record listed with its type and name, and the three ways on.
#[test]
fn the_refusal_is_in_reflow2s_words_and_names_the_three_ways_on() {
    let f = seeded_with_idea_a();
    let msg = f
        .add(req(
            "req:cumulative-totals",
            "Lost readings heal themselves",
            IDEA_B,
        ))
        .unwrap_err();
    assert_eq!(msg, REFUSED_AS_NEAR_OFFLINE_SYNC);
}

#[test]
fn a_refused_create_leaves_no_node_behind() {
    let f = seeded_with_idea_a();
    let _ = f.add(req(
        "req:cumulative-totals",
        "Lost readings heal themselves",
        IDEA_B,
    ));
    assert!(!f.holds("Requirement", "req:cumulative-totals"));
}

#[test]
fn naming_what_was_rejected_lets_the_new_node_through_and_keeps_the_judgement() {
    let f = seeded_with_idea_a();
    let mut args = req(
        "req:cumulative-totals",
        "Lost readings heal themselves",
        IDEA_B,
    );
    args["distinct_from"] = json!(["req:offline-sync", "req:no-such-thing"]);
    let made = f.add(args).unwrap();
    assert_eq!(made["node_id"], "req:cumulative-totals");
    assert_eq!(
        made["properties"]["distinct_from"],
        json!(["req:offline-sync"])
    );
    assert_eq!(
        made["judged_distinct"],
        json!({
            "recorded": ["req:offline-sync"],
            "not_recorded": ["req:no-such-thing"],
            "note": "req:cumulative-totals records that its writer read req:offline-sync and judged it a \
                     different thing — kept on the node as `distinct_from`, so a later reader can tell a \
                     judgement from a node nobody compared"
        })
    );
    assert_eq!(
        near_matches(&made),
        [("req:offline-sync".to_string(), "Requirement".to_string())],
        "the match is still reported beside the write"
    );
    assert!(
        made["search_first"]["note"]
            .as_str()
            .unwrap()
            .contains("THIS IS NOT A DUPLICATE CLAIM")
    );
}

/// reflow2's `sharpening_the_existing_node_is_never_refused`. A call with an existing id is a revision, which the
/// near-match check never refuses: the record is revised, and the reply says what moved.
#[test]
fn sharpening_the_existing_node_is_never_refused_as_a_near_duplicate() {
    let f = seeded_with_idea_a();
    let mut neighbour = req(
        "req:cumulative-totals",
        "Lost readings heal themselves",
        IDEA_B,
    );
    neighbour["distinct_from"] = json!(["req:offline-sync"]);
    f.add(neighbour).unwrap();
    let revised = f
        .add(req(
            "req:offline-sync",
            "The reading store heals a lost reading",
            &format!("{IDEA_A} Sharpened: the window is 24 hours."),
        ))
        .unwrap();
    assert!(revised.get("search_first").is_none(), "{revised:#}");
    let fields: Vec<&str> = revised["revision"]["replaced"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["field"].as_str().unwrap())
        .collect();
    assert_eq!(fields, ["statement"], "{revised:#}");
}

#[test]
fn an_unrelated_node_is_created_without_friction() {
    let f = seeded_with_idea_a();
    let made = f
        .add(req(
            "req:paint-colour",
            "The enclosure is powder-coated",
            "The outdoor enclosure is powder-coated in a light colour to reduce solar gain on the housing.",
        ))
        .unwrap();
    assert_eq!(made["node_id"], "req:paint-colour");
    assert!(made.get("search_first").is_none(), "{made:#}");
    assert!(made.get("judged_distinct").is_none());
}

/// Only the name and statement are scored (detailed design 6, section 3, step 2, as changed on the owner's word of
/// 2026-12-07): reflow2 0.105.0 wrote `claimed_by` after its check. Scored, a long `claimed_by` in a design of short
/// records would lengthen the new record's text far past the average and cut its own score, and the seed, which
/// shares three words with it, would then reach half of it and refuse the write.
#[test]
fn who_claimed_it_is_not_scored_by_the_near_match_check() {
    let f = seeded_with_idea_a();
    for i in 0..60 {
        f.put(
            "Requirement",
            &format!("req:spare-{i:02}"),
            text(&[
                ("name", &format!("Spare part {i}")),
                ("statement", "Spare part kept for later trials."),
            ]),
        );
    }
    let mut args = req(
        "req:paint-colour",
        "The enclosure is powder-coated",
        "The outdoor enclosure is powder-coated in a light colour to reduce solar gain on the housing.",
    );
    args["claimed_by"] =
        Value::String("agent working from another branch of this design ".repeat(375));
    let made = f
        .add(args)
        .expect("what it says in claimed_by does not make it a near duplicate");
    assert_eq!(made["node_id"], "req:paint-colour");
    assert!(made.get("search_first").is_none(), "{made:#}");
}

#[test]
fn text_too_short_to_carry_a_judgement_is_not_judged() {
    let f = empty();
    f.add(req("req:from-a", "From A", "Session A wrote this."))
        .unwrap();
    let b = f
        .add(req("req:from-b", "From B", "Session B wrote this."))
        .unwrap();
    assert_eq!(b["node_id"], "req:from-b");
    assert!(b.get("search_first").is_none(), "{b:#}");
}

/// The prose field each type's text lives in, and what it needs beyond a name to be written at all.
fn seed(f: &Fixture, record_type: &str, id: &str) {
    let prose = match record_type {
        "Capability" | "Component" | "Project" => "description",
        "Decision" => "decision",
        "ChangeEvent" => "summary",
        "Inference" => "warrant",
        _ => "statement",
    };
    let name = format!("Seeded {record_type}");
    let mut p = text(&[("name", &name), (prose, SAID)]);
    let extra: &[(&str, &str)] = match record_type {
        "Decision" => &[("kind", "choice"), ("status", "proposed")],
        "ChangeEvent" => &[("change_type", "new_feature")],
        "TemporalFact" => &[
            ("fact_type", "finding"),
            ("valid_from", "2026-10-17"),
            ("subject_id", "proj:x"),
        ],
        "Inference" => &[("rule", "all")],
        "Component" => &[("purpose", SAID)],
        _ => &[],
    };
    p.extend(text(extra));
    f.put(record_type, id, p);
}

/// `every_cross_type_near_match_is_a_note_on_a_successful_write`, for the requirement: every other type it met in
/// the field, written, and the match reported by id and type.
#[test]
fn every_cross_type_near_match_is_a_note_on_a_successful_write() {
    let mut refused = Vec::new();
    let mut unreported = Vec::new();
    for seeded in [
        "DesignRule",
        "Capability",
        "Component",
        "Decision",
        "ChangeEvent",
        "TemporalFact",
        "Constraint",
        "Inference",
        "Project",
    ] {
        let f = empty();
        if seeded == "TemporalFact" {
            f.put("Project", "proj:x", text(&[("name", "X")]));
        }
        let seed_id = format!("seed:{}", seeded.to_lowercase());
        seed(&f, seeded, &seed_id);
        match f.add(req("new:requirement", "New Requirement", SAID)) {
            Err(e) => refused.push(format!("against {seeded}: {e}")),
            Ok(r) => {
                if !near_matches(&r).contains(&(seed_id.clone(), seeded.to_string())) {
                    unreported.push(format!("against {seeded}: {:?}", near_matches(&r)));
                }
            }
        }
    }
    assert!(refused.is_empty(), "{refused:#?}");
    assert!(unreported.is_empty(), "{unreported:#?}");
}

#[test]
fn a_same_type_near_match_between_two_statements_of_a_proof_is_a_note() {
    let f = empty();
    let mut first = req("req:step-one", "New Requirement", SAID);
    first["statement_kind"] = json!("proposition");
    f.add(first).unwrap();
    let mut second = req("req:step-two", "New Requirement", SAID);
    second["statement_kind"] = json!("lemma");
    let r = f
        .add(second)
        .expect("a near match between two statements of a proof is a note");
    assert!(near_matches(&r).contains(&("req:step-one".into(), "Requirement".into())));
}

#[test]
fn a_same_type_near_match_outside_a_line_of_reasoning_still_refuses() {
    for (first, second) in [
        (json!({}), json!({})),
        (json!({"statement_kind": "lemma"}), json!({})),
        (json!({}), json!({"statement_kind": "lemma"})),
    ] {
        let f = empty();
        let mut a = req("req:first", "New Requirement", SAID);
        a.as_object_mut()
            .unwrap()
            .extend(first.as_object().unwrap().clone());
        f.add(a).unwrap();
        let mut b = req("req:second", "New Requirement", SAID);
        b.as_object_mut()
            .unwrap()
            .extend(second.as_object().unwrap().clone());
        let msg = f.add(b).unwrap_err();
        for route in ["SHARPEN", "distinct_from", "replaces"] {
            assert!(
                msg.contains(route),
                "{route} ({first} then {second}): {msg}"
            );
        }
        assert!(msg.contains("req:first"), "{msg}");
    }
}

/// `the_near_match_report_is_not_cut_at_three.rs`, with requirements: a crowded band is reported past three and
/// never past the window.
#[test]
fn a_crowded_near_match_band_is_not_cut_at_three() {
    const TOPIC: &str = "The export document records who settled each decision and when, so a later \
                         reader can tell an intent somebody confirmed from one an agent proposed.";
    const CLAUSES: [&str; 8] = [
        "The approver edge carries the date the owner acted.",
        "A settling status without a named approver is refused outright.",
        "The confirmation ledger reads the signature back for a reviewer.",
        "Certainty is derived from status rather than stored beside it.",
        "An agent may propose anything and may settle nothing at all.",
        "The gate fails the build on a settled node carrying no name.",
        "Authorship survives approval instead of being displaced by it.",
        "A published decision keeps the approver across the crossing.",
    ];
    const FILLER: [&str; 6] = [
        "Rainfall totals arrive as cumulative counts so a lost reading heals itself on the next one.",
        "The outdoor unit sleeps between samples and wakes on a timer rather than on a request.",
        "Mirror figure error is measured at three milliradians across the whole illuminated length.",
        "The container image runs unprivileged and keeps no state of its own between restarts.",
        "Spreadsheet imports are rejected when a column header repeats anywhere in the first row.",
        "Backup runs nightly and the restore is exercised quarterly against a scratch machine.",
    ];
    let f = empty();
    for (i, t) in FILLER.iter().enumerate() {
        f.add(req(
            &format!("req:filler-{i}"),
            &format!("Unrelated matter {i}"),
            t,
        ))
        .unwrap();
    }
    let mut band: Vec<String> = Vec::new();
    for (i, clause) in CLAUSES.iter().enumerate() {
        let id = format!("req:band-member-{i}");
        let mut args = req(
            &id,
            &format!("Settlement record {i}"),
            &format!("{TOPIC} {clause}"),
        );
        args["distinct_from"] = json!(band);
        f.add(args).unwrap();
        band.push(id);
    }
    let mut args = req(
        "req:the-one-that-should-see-the-band",
        "Settlement record 8",
        TOPIC,
    );
    args["distinct_from"] = json!(band);
    let out = f.add(args).unwrap();
    let near = near_matches(&out);
    assert!(near.len() > 3, "{near:?}");
    assert!(near.len() <= 6, "{near:?}");
}

/// Choice T5: a record written earlier in the same batch is counted, and a near duplicate of it is refused before
/// anything of the second is written.
#[test]
fn a_near_duplicate_of_a_record_written_earlier_in_the_same_batch_is_refused() {
    let f = empty();
    f.put(
        "Requirement",
        "req:unrelated",
        text(&[
            ("name", "The enclosure is powder-coated"),
            (
                "statement",
                "The outdoor enclosure is powder-coated in a light colour.",
            ),
        ]),
    );
    let mut batch = f.batch();
    f.add_in(
        &mut batch,
        req(
            "req:offline-sync",
            "The reading store heals a lost reading",
            IDEA_A,
        ),
    )
    .unwrap();
    let msg = f
        .add_in(
            &mut batch,
            req(
                "req:cumulative-totals",
                "Lost readings heal themselves",
                IDEA_B,
            ),
        )
        .unwrap_err();
    // The same words as across two batches (interface 4, section 10).
    assert_eq!(msg, REFUSED_AS_NEAR_OFFLINE_SYNC);
    assert!(
        batch
            .record("Requirement", "req:offline-sync")
            .unwrap()
            .is_some()
    );
    assert!(
        batch
            .record("Requirement", "req:cumulative-totals")
            .unwrap()
            .is_none()
    );
    batch.discard();
}

/// Detailed design 6, section 5: when the design cannot be searched, the record is written, and `search_first`
/// says the check was unavailable and claims nothing.
#[test]
fn a_check_that_could_not_search_says_so_and_claims_nothing() {
    let f = seeded_with_idea_a();
    f.open.search().let_go();
    let made = f
        .add(req(
            "req:cumulative-totals",
            "Lost readings heal themselves",
            IDEA_B,
        ))
        .unwrap();
    assert_eq!(made["node_id"], "req:cumulative-totals");
    assert_eq!(
        made["search_first"],
        json!({
            "near_matches": [],
            "unavailable": "could not search the design: the design was taken apart",
            "note": "Nothing is claimed about whether this duplicates something. The design was not searched."
        })
    );
}

/// The third way past the check: `replaces` names the near match, so nothing is refused; the old record's
/// ending is recorded and the new one OBSOLETES it.
#[test]
fn replaces_takes_the_near_matchs_place_and_records_its_ending() {
    let f = seeded_with_idea_a();
    let mut args = req(
        "req:cumulative-totals",
        "Lost readings heal themselves",
        IDEA_B,
    );
    args["replaces"] = json!(["req:offline-sync"]);
    let made = f.add(args).unwrap();
    assert_eq!(
        made["edges_drawn"],
        json!(["req:cumulative-totals OBSOLETES req:offline-sync"]),
        "{made:#}"
    );
    assert_eq!(made["replaced"][0]["replaced"], "req:offline-sync");
    assert_eq!(
        made["replaced"][0]["change_event"],
        "chg:replaced:req:offline-sync:by:req:cumulative-totals"
    );
    assert!(f.holds("Requirement", "req:cumulative-totals"));
    assert!(
        f.holds("Requirement", "req:offline-sync"),
        "a replaced record stays"
    );
}
