//! `plan_epoch` with an increment's steps, over the real modules below: each step scheduled, each need drawn, the longest
//! chain said, and every refusal's words (interface 10, section 11). What the needs give is `src/needs.rs`' to test.

use graph::stand_in::{StandInBatch, StandInDesign};
use graph::{Change, Link, Properties, Reader, Value, Writer};
use kinds::epoch::AddEpoch;
use kinds::typed_links::link_tools::{DependsOn, depends_on};
use kinds::typed_links::schedule::{ScheduleFor, schedule_for};
use planning::plan::{IncrementPlan, NeedDrawn, ScheduledStep, Step};
use schema::names;

#[path = "shared/written.rs"]
mod written;
use written::{batch, empty, plan, put, refusal, withdraw};

const WHAT_A_STEP_IS: &str = "a step is a record that is already there, so make it with its own tool first, or \
                              check the id";

/// A design holding the worked example's four records (interface 10, section 11), two more capabilities, a
/// component, an id two types hold, and three epochs: one open with `req:held` scheduled for it as `required`,
/// one arrived and one dropped.
fn farm() -> StandInDesign {
    let d = empty();
    put(&d, "Contributor", "who:owner", &[("name", "The Owner")]);
    for id in [
        "cap:store-opens",
        "cap:record-is-written",
        "cap:record-is-read",
        "cap:a",
        "cap:b",
        "dup:1",
    ] {
        put(&d, "Capability", id, &[("name", id), ("description", id)]);
    }
    for id in ["req:nothing-is-lost", "req:held", "dup:1"] {
        put(&d, "Requirement", id, &[("name", id), ("statement", id)]);
    }
    put(
        &d,
        "Component",
        "comp:frame",
        &[("name", "Frame"), ("purpose", "Holds")],
    );
    let mut b = batch(&d);
    for (id, sequence, status) in [
        ("epoch:open", 10, "planned"),
        ("epoch:done", 20, "arrived"),
        ("epoch:gone", 25, "planned"),
    ] {
        let mut args = epoch(id, Some(sequence));
        args.status = Some(status.into());
        kinds::epoch::add(&mut b, args, &[], false).unwrap();
    }
    b.change_record(
        names::record::DESIGN_EPOCH,
        "epoch:gone",
        Properties::from_iter([("status".to_string(), Value::String("dropped".into()))]),
        &[],
    )
    .unwrap();
    schedule_for(
        &mut b,
        ScheduleFor {
            item_type: None,
            item_id: "req:held".into(),
            target_type: None,
            target_id: "epoch:open".into(),
            modality: Some("required".into()),
            recorded_at: Some("2026-12-01".into()),
        },
    )
    .unwrap();
    b.commit().unwrap();
    d
}

fn epoch(id: &str, sequence: Option<i64>) -> AddEpoch {
    AddEpoch {
        id: id.into(),
        name: Some("A first write and read".into()),
        epoch_type: Some("milestone".into()),
        sequence,
        ..Default::default()
    }
}

fn step(id: &str, needs: &[&str]) -> Step {
    Step {
        item_id: id.into(),
        needs: needs.iter().map(|n| (*n).to_string()).collect(),
        ..Default::default()
    }
}

/// The worked example's steps (interface 10, section 11).
fn example() -> Vec<Step> {
    let mut read = step("cap:record-is-read", &["cap:record-is-written"]);
    read.modality = Some("required".into());
    vec![
        step("cap:store-opens", &[]),
        step("cap:record-is-written", &["cap:store-opens"]),
        read,
        step("req:nothing-is-lost", &["cap:store-opens"]),
    ]
}

fn was(id: &str, item_type: &str, modality: &str, already: bool) -> ScheduledStep {
    ScheduledStep {
        item_id: id.into(),
        item_type: item_type.into(),
        modality: modality.into(),
        already_scheduled: already,
    }
}

fn need(item: &str, needed: &str, already: bool) -> NeedDrawn {
    NeedDrawn {
        item_id: item.into(),
        needed_id: needed.into(),
        already_drawn: already,
    }
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| (*id).to_string()).collect()
}

/// The whole refusal the steps of `epoch_id` meet, from its problems.
fn not_scheduled(epoch_id: &str, problems: &[&str]) -> String {
    format!(
        "Validation error on DesignEpoch.steps: the steps given for '{epoch_id}' were not scheduled, and nothing \
         was written, the increment's own fields included: {}.",
        problems.join("; ")
    )
}

/// The records [`farm`] makes that a step can name.
const ITEMS: [&str; 9] = [
    "cap:store-opens",
    "cap:record-is-written",
    "cap:record-is-read",
    "cap:a",
    "cap:b",
    "dup:1",
    "req:nothing-is-lost",
    "req:held",
    "comp:frame",
];

/// Everything a planning could have written for `epoch_id`, as the batch holds it: the epoch, the links
/// scheduled for it, and every need out of a record a step can name.
fn held(b: &StandInBatch, epoch_id: &str) -> (Option<graph::Record>, Vec<Link>, Vec<Link>) {
    let scheduled = b
        .links_in(epoch_id, Some(names::link::SCHEDULED_FOR))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let needs = ITEMS
        .iter()
        .flat_map(|item| {
            b.links_out(item, Some(names::link::DEPENDS_ON))
                .unwrap()
                .collect::<Result<Vec<Link>, _>>()
                .unwrap()
        })
        .collect();
    (
        b.record(names::record::DESIGN_EPOCH, epoch_id).unwrap(),
        scheduled,
        needs,
    )
}

/// The words of the refusal, after which the batch holds what it held before.
fn refused_whole(d: &StandInDesign, args: AddEpoch, nulled: &[String], steps: Vec<Step>) -> String {
    let mut b = batch(d);
    let id = args.id.clone();
    let before = held(&b, &id);
    let words = refusal(plan(&mut b, args, nulled, steps));
    assert_eq!(held(&b, &id), before, "written after: {words}");
    words
}

fn draw_need(d: &StandInDesign, item: &str, needed: &str) {
    let mut b = batch(d);
    depends_on(
        &mut b,
        DependsOn {
            from_id: item.into(),
            to_id: needed.into(),
            from_type: None,
            to_type: None,
            argued_by: None,
        },
    )
    .unwrap();
    b.commit().unwrap();
}

#[test]
fn each_step_is_scheduled_its_needs_drawn_and_the_longest_chain_is_the_critical_path() {
    let d = farm();
    let mut b = batch(&d);
    let planned = plan(&mut b, epoch("epoch:first-write", Some(30)), &[], example()).unwrap();
    assert_eq!(planned.written.record.id, "epoch:first-write");
    assert_eq!(
        planned.written.record.properties["status"],
        Value::String("planned".into())
    );
    assert_eq!(
        planned.plan,
        IncrementPlan {
            scheduled: vec![
                was("cap:store-opens", "Capability", "expected", false),
                was("cap:record-is-written", "Capability", "expected", false),
                was("cap:record-is-read", "Capability", "required", false),
                was("req:nothing-is-lost", "Requirement", "expected", false),
            ],
            needs: vec![
                need("cap:record-is-written", "cap:store-opens", false),
                need("cap:record-is-read", "cap:record-is-written", false),
                need("req:nothing-is-lost", "cap:store-opens", false),
            ],
            items: 4,
            critical_path: ids(&[
                "cap:store-opens",
                "cap:record-is-written",
                "cap:record-is-read"
            ]),
            no_steps: None,
            no_critical_path: None,
        }
    );
    let (_, scheduled, needs) = held(&b, "epoch:first-write");
    assert_eq!(scheduled.len(), 4);
    for link in &scheduled {
        let modality = if link.from == "cap:record-is-read" {
            "required"
        } else {
            "expected"
        };
        assert_eq!(
            link.properties,
            Properties::from_iter([("modality".to_string(), Value::String(modality.into()))]),
            "{}: the claim, and no `recorded_at`",
            link.from
        );
    }
    let drawn: Vec<(&str, &str)> = needs
        .iter()
        .map(|l| (l.from.as_str(), l.to.as_str()))
        .collect();
    assert_eq!(
        drawn,
        [
            ("cap:record-is-written", "cap:store-opens"),
            ("cap:record-is-read", "cap:record-is-written"),
            ("req:nothing-is-lost", "cap:store-opens"),
        ]
    );
}

#[test]
fn the_same_call_again_writes_no_link_and_says_each_was_there() {
    let d = farm();
    let mut b = batch(&d);
    let first = plan(&mut b, epoch("epoch:first-write", Some(30)), &[], example()).unwrap();
    b.commit().unwrap();
    let mut b = batch(&d);
    let before = held(&b, "epoch:first-write");
    let again = plan(&mut b, epoch("epoch:first-write", Some(30)), &[], example()).unwrap();
    assert!(again.plan.scheduled.iter().all(|s| s.already_scheduled));
    assert!(again.plan.needs.iter().all(|n| n.already_drawn));
    assert_eq!(again.plan.items, first.plan.items);
    assert_eq!(again.plan.critical_path, first.plan.critical_path);
    let modalities = |p: &IncrementPlan| -> Vec<String> {
        p.scheduled.iter().map(|s| s.modality.clone()).collect()
    };
    assert_eq!(modalities(&again.plan), modalities(&first.plan));
    assert_eq!(held(&b, "epoch:first-write"), before);
    // The commit's list of changes is empty: no link, and the epoch as it was.
    let changed: Vec<Change> = b.commit().unwrap().changes.entries;
    assert!(changed.is_empty(), "the second call changed {changed:?}");
}

#[test]
fn a_step_already_scheduled_and_a_need_already_drawn_are_left_as_they_were() {
    let d = farm();
    let mut b = batch(&d);
    b.put_link(
        names::link::DEPENDS_ON,
        "Capability",
        "cap:a",
        "Requirement",
        "req:held",
        Properties::from_iter([(
            "dependency_type".to_string(),
            Value::String("data_flow".into()),
        )]),
    )
    .unwrap();
    b.commit().unwrap();
    let mut b = batch(&d);
    let schedule_before = b
        .link(names::link::SCHEDULED_FOR, "req:held", "epoch:open")
        .unwrap()
        .unwrap();
    let planned = plan(
        &mut b,
        epoch("epoch:open", None),
        &[],
        vec![step("req:held", &[]), step("cap:a", &["req:held"])],
    )
    .unwrap();
    assert_eq!(
        planned.plan.scheduled,
        [
            was("req:held", "Requirement", "required", true),
            was("cap:a", "Capability", "expected", false),
        ]
    );
    assert_eq!(planned.plan.needs, [need("cap:a", "req:held", true)]);
    assert_eq!(planned.plan.items, 2);
    assert_eq!(planned.plan.critical_path, ids(&["req:held", "cap:a"]));
    assert_eq!(
        b.link(names::link::SCHEDULED_FOR, "req:held", "epoch:open")
            .unwrap()
            .unwrap(),
        schedule_before,
        "the claim keeps its modality and the day it was recorded"
    );
    assert_eq!(
        schedule_before.properties["recorded_at"],
        Value::String("2026-12-01".into())
    );
    assert_eq!(
        b.link(names::link::DEPENDS_ON, "cap:a", "req:held")
            .unwrap()
            .unwrap()
            .properties["dependency_type"],
        Value::String("data_flow".into())
    );
    // The modality it has, said again, is no change.
    let mut same = step("req:held", &[]);
    same.modality = Some("required".into());
    let again = plan(&mut b, epoch("epoch:open", None), &[], vec![same]).unwrap();
    assert_eq!(
        again.plan.scheduled,
        [was("req:held", "Requirement", "required", true)]
    );
}

#[test]
fn every_problem_with_the_steps_is_named_in_one_refusal_and_nothing_is_written() {
    let d = farm();
    let mut wrong_type = step("cap:b", &[]);
    wrong_type.item_type = Some("Requirement".into());
    let mut no_modality = step("cap:record-is-read", &["req:nothing-is-lost"]);
    no_modality.modality = Some("achieved".into());
    let mut other_modality = step("req:held", &[]);
    other_modality.modality = Some("expected".into());
    let steps = vec![
        step("", &["cap:a"]),
        // `cap:b` is a step whose type is left unknown below, so the pair is passed over and is no problem.
        step("cap:a", &["", "cap:a", "cap:zzz", "cap:b", "cap:b"]),
        step("cap:a", &["cap:zzz"]),
        step("comp:frame", &[]),
        step("cap:nope", &[]),
        wrong_type,
        step("dup:1", &[]),
        no_modality,
        other_modality,
        step("req:nothing-is-lost", &["cap:record-is-read"]),
        step("cap:a", &[]),
    ];
    let mut revised = epoch("epoch:open", None);
    revised.name = Some("Renamed by a call that is refused".into());
    assert_eq!(
        refused_whole(&d, revised, &[], steps),
        not_scheduled(
            "epoch:open",
            &[
                "step 1 names no record: its `item_id` is empty",
                "'cap:a' needs a record whose id is empty",
                "'cap:a' cannot need itself",
                "'cap:a' needs 'cap:zzz', which is neither a step of this call nor scheduled for 'epoch:open'; a \
                 need joins two steps of one increment, so give 'cap:zzz' as a step too, or leave the need out",
                "'cap:a' is given as a step twice; give it once, with all it needs",
                "'comp:frame' is a Component, which cannot be scheduled for an increment; a step is a \
                 Requirement, Capability, Question, Verification or Decision",
                &format!("'cap:nope' names no record of this design; {WHAT_A_STEP_IS}"),
                &format!("'cap:b' names no Requirement of this design; {WHAT_A_STEP_IS}"),
                "'dup:1' is held by more than one type (Capability, Requirement); say which with `item_type`",
                "'cap:record-is-read' has modality `achieved`; a step is `expected` (a plan, the default) or \
                 `required` (an obligation)",
                "'req:held' is already scheduled for 'epoch:open' as `required`, and this call says `expected`; \
                 planning does not change a claim already made. Leave `modality` out to keep it, or change it \
                 with a `draw_edges` item `schedule_for`, which asks that the plan be on the record first",
                "the needs run in a circle ('cap:record-is-read' needs 'req:nothing-is-lost', \
                 'req:nothing-is-lost' needs 'cap:record-is-read'); no step of a circle can be the first, so \
                 leave one of these needs out",
            ]
        )
    );
}

#[test]
fn one_wrong_step_among_several_leaves_a_new_epoch_unmade() {
    let d = farm();
    let mut steps = example();
    steps.push(step("cap:nope", &[]));
    assert_eq!(
        refused_whole(&d, epoch("epoch:first-write", Some(30)), &[], steps),
        not_scheduled(
            "epoch:first-write",
            &[&format!(
                "'cap:nope' names no record of this design; {WHAT_A_STEP_IS}"
            )]
        )
    );
    assert_eq!(
        held(&batch(&d), "epoch:first-write"),
        (None, vec![], vec![])
    );
    // A type given names the one meant where two types hold the id, and a type no schedule leaves from is
    // refused as given.
    let mut of_two = step("dup:1", &[]);
    of_two.item_type = Some("Capability".into());
    let mut a_part = step("cap:a", &[]);
    a_part.item_type = Some("Component".into());
    assert_eq!(
        refused_whole(
            &d,
            epoch("epoch:first-write", Some(30)),
            &[],
            vec![of_two.clone(), a_part]
        ),
        not_scheduled(
            "epoch:first-write",
            &[
                "'cap:a' is a Component, which cannot be scheduled for an increment; a step is a Requirement, \
                 Capability, Question, Verification or Decision"
            ]
        )
    );
    let mut b = batch(&d);
    let planned = plan(
        &mut b,
        epoch("epoch:first-write", Some(30)),
        &[],
        vec![of_two],
    )
    .unwrap();
    assert_eq!(
        planned.plan.scheduled,
        [was("dup:1", "Capability", "expected", false)]
    );
}

#[test]
fn steps_are_refused_for_an_increment_that_is_not_open() {
    let d = farm();
    let mut renamed = epoch("epoch:done", None);
    renamed.name = Some("Renamed by a call that is refused".into());
    assert_eq!(
        refused_whole(&d, renamed, &[], vec![step("cap:a", &[])]),
        "Validation error on DesignEpoch.status: 'epoch:done' reads `arrived`, and steps are planned only for an \
         open increment (`planned`), so nothing was written. It has happened: an item still owed there is \
         scheduled with a `draw_edges` item `schedule_for`."
    );
    // The status is read before a step is: the step here names nothing.
    assert_eq!(
        refused_whole(
            &d,
            epoch("epoch:gone", None),
            &[],
            vec![step("cap:nope", &[])]
        ),
        "Validation error on DesignEpoch.status: 'epoch:gone' reads `dropped`, and steps are planned only for an \
         open increment (`planned`), so nothing was written. Reopen it first with add_epoch (`status: planned`)."
    );
    // One that reads open and was withdrawn takes no step either.
    withdraw(&d, "dec:not-now", "DesignEpoch", "epoch:open");
    let words = refused_whole(&d, epoch("epoch:open", None), &[], vec![step("cap:a", &[])]);
    assert!(
        words.starts_with(
            "Validation error on DesignEpoch.steps: 'epoch:open' was withdrawn by the accepted decision(s) \
             'dec:not-now', and steps are planned only for an increment that stands, so nothing was written."
        ),
        "{words}"
    );
    // With no steps the same two calls are the revisions they always were.
    let mut b = batch(&d);
    let done = plan(&mut b, epoch("epoch:done", None), &[], vec![]).unwrap();
    assert_eq!(
        done.plan.no_steps.as_deref(),
        Some("'epoch:done' holds no steps: nothing is scheduled for it.")
    );
}

#[test]
fn the_epochs_own_refusals_come_first_whatever_the_steps_hold() {
    let d = farm();
    let wrong = || vec![step("cap:nope", &[]), step("", &[])];
    assert!(
        refused_whole(&d, epoch("epoch:new", None), &[], wrong()).starts_with(
            "`sequence` is required to CREATE DesignEpoch 'epoch:new': the highest existing"
        )
    );
    let mut arrived = epoch("epoch:new", Some(40));
    arrived.status = Some("arrived".into());
    assert!(
        refused_whole(&d, arrived, &[], wrong())
            .starts_with("`plan_epoch` does not move an epoch's status")
    );
    // A null that unsets nothing is refused after the write when no step is given, as reflow2 refuses it, and
    // before a step is read when one is: the same words, and nothing written either way once the call path
    // discards the batch.
    let status_nulled = ["status".to_string()];
    let words = "`status` on DesignEpoch cannot be unset: a null never resets a status to its default. To change \
                 it, re-send this call with the status you mean; omit the field to keep it. Nothing was written.";
    assert_eq!(
        refused_whole(&d, epoch("epoch:open", None), &status_nulled, wrong()),
        words
    );
    assert_eq!(
        refusal(plan(
            &mut batch(&d),
            epoch("epoch:open", None),
            &status_nulled,
            vec![]
        )),
        words
    );
    // A null for a field that may be unset unsets it, with steps as without.
    put(
        &d,
        "DesignEpoch",
        "epoch:said",
        &[
            ("name", "Said"),
            ("epoch_type", "milestone"),
            ("description", "To be unset"),
            ("status", "planned"),
        ],
    );
    let mut b = batch(&d);
    let planned = plan(
        &mut b,
        epoch("epoch:said", Some(50)),
        &["description".to_string()],
        vec![step("cap:a", &[])],
    )
    .unwrap();
    assert_eq!(planned.written.unset, ["description"]);
    assert!(
        !planned
            .written
            .record
            .properties
            .contains_key("description")
    );
    assert_eq!(planned.plan.items, 1);
}

#[test]
fn a_circle_the_call_would_close_is_refused_and_one_there_before_is_said() {
    let d = farm();
    // Among the call's own needs, three steps round.
    assert_eq!(
        refused_whole(
            &d,
            epoch("epoch:open", None),
            &[],
            vec![
                step("cap:store-opens", &["cap:record-is-read"]),
                step("cap:record-is-written", &["cap:store-opens"]),
                step("cap:record-is-read", &["cap:record-is-written"]),
            ]
        ),
        not_scheduled(
            "epoch:open",
            &[
                "the needs run in a circle ('cap:record-is-read' needs 'cap:record-is-written', \
                 'cap:record-is-written' needs 'cap:store-opens', 'cap:store-opens' needs 'cap:record-is-read'); \
                 no step of a circle can be the first, so leave one of these needs out"
            ]
        )
    );
    // With a need drawn before the call, between a scheduled item and a record the call makes a step.
    draw_need(&d, "req:held", "cap:a");
    assert_eq!(
        refused_whole(
            &d,
            epoch("epoch:open", None),
            &[],
            vec![step("cap:a", &["req:held"])]
        ),
        not_scheduled(
            "epoch:open",
            &[
                "the needs run in a circle ('cap:a' needs 'req:held', 'req:held' needs 'cap:a'); no step of a \
                 circle can be the first, so leave one of these needs out"
            ]
        )
    );
    // A circle drawn by other calls among the items scheduled: the call that plans is not refused for it, with
    // steps or without, and says it.
    let mut b = batch(&d);
    plan(
        &mut b,
        epoch("epoch:open", None),
        &[],
        vec![step("cap:a", &[]), step("cap:b", &["cap:a"])],
    )
    .unwrap();
    b.commit().unwrap();
    draw_need(&d, "cap:a", "req:held");
    let said = "The needs among the items scheduled for 'epoch:open' run in a circle ('cap:a' needs 'req:held', \
                'req:held' needs 'cap:a'), so there is no longest chain. Take one of those DEPENDS_ON links off \
                with delete_edge.";
    let mut b = batch(&d);
    let bare = plan(&mut b, epoch("epoch:open", None), &[], vec![]).unwrap();
    assert_eq!(bare.plan.items, 3);
    assert!(bare.plan.critical_path.is_empty());
    assert_eq!(bare.plan.no_critical_path.as_deref(), Some(said));
    let with_a_step = plan(
        &mut b,
        epoch("epoch:open", None),
        &[],
        vec![
            step("cap:store-opens", &["cap:b"]),
            step("cap:b", &["cap:a"]),
        ],
    )
    .unwrap();
    assert_eq!(
        with_a_step.plan.needs,
        [
            need("cap:store-opens", "cap:b", false),
            need("cap:b", "cap:a", true)
        ]
    );
    assert_eq!(with_a_step.plan.items, 4);
    assert_eq!(with_a_step.plan.no_critical_path.as_deref(), Some(said));
}

#[test]
fn with_no_steps_the_plan_says_what_the_increment_holds() {
    let d = farm();
    let mut b = batch(&d);
    let new = plan(&mut b, epoch("epoch:first-write", Some(30)), &[], vec![]).unwrap();
    assert_eq!(
        new.plan,
        IncrementPlan {
            no_steps: Some(
                "'epoch:first-write' holds no steps: nothing is scheduled for it. Give `steps` to plan_epoch, \
                 each a record of this design with what it needs first, and each is scheduled for it in the \
                 same call."
                    .into()
            ),
            ..IncrementPlan::default()
        }
    );
    // One item and no need: no chain, and why.
    let held = plan(&mut b, epoch("epoch:open", None), &[], vec![]).unwrap();
    assert_eq!(
        held.plan,
        IncrementPlan {
            items: 1,
            no_critical_path: Some(
                "No item scheduled for 'epoch:open' needs another item scheduled for it, so there is no chain \
                 of needs."
                    .into()
            ),
            ..IncrementPlan::default()
        }
    );
    // A need to a record that is not scheduled for the increment is not followed.
    drop(b);
    draw_need(&d, "req:held", "cap:a");
    let mut b = batch(&d);
    let still = plan(&mut b, epoch("epoch:open", None), &[], vec![]).unwrap();
    assert_eq!(still.plan, held.plan);
}

#[test]
fn a_step_is_read_with_a_null_for_whatever_it_leaves_out() {
    let steps: Vec<Step> = serde_json::from_value(serde_json::json!([
        {"item_id": "cap:a"},
        {"item_id": "cap:b", "item_type": null, "modality": null, "needs": null},
        {"item_id": "cap:c", "item_type": "Capability", "modality": "required", "needs": ["cap:a"]},
    ]))
    .unwrap();
    assert_eq!(steps[0], step("cap:a", &[]));
    assert_eq!(steps[1], step("cap:b", &[]));
    assert_eq!(
        steps[2],
        Step {
            item_id: "cap:c".into(),
            item_type: Some("Capability".into()),
            modality: Some("required".into()),
            needs: vec!["cap:a".into()],
        }
    );
    assert!(
        serde_json::from_value::<Step>(serde_json::json!({"item_id": "cap:a", "fate": "stays"}))
            .is_err()
    );
}

#[test]
fn of_two_chains_of_one_length_the_plan_gives_the_one_whose_ids_come_first() {
    // Through the call: two chains of two, and the tie goes to the ids that come first.
    let d = farm();
    let mut b = batch(&d);
    let planned = plan(
        &mut b,
        epoch("epoch:open", None),
        &[],
        vec![
            step("cap:store-opens", &[]),
            step("cap:record-is-written", &["cap:store-opens"]),
            step("cap:a", &[]),
            step("cap:b", &["cap:a"]),
        ],
    )
    .unwrap();
    assert_eq!(planned.plan.items, 5);
    assert_eq!(planned.plan.critical_path, ids(&["cap:a", "cap:b"]));
}
