//! The reports of this module that say something of increments, asked with a stand-in who reads those (`ReadsPlans`): each
//! shows what it was handed and works out the rest itself. And what is not said of how much is delivered, asked of a few
//! records by their ids. The readings of increments are `planning`'s, and tested there.

#[path = "shared/one_thread.rs"]
mod one_thread;

use checks::plans::{IncrementsNow, ReadsPlans};
use checks::reports::graph_report::{graph_report, markdown};
use checks::reports::loop_status::{
    OpenIncrement, OpenIncrements, READS, SinceMoved, digest, loop_status_for,
};
use checks::reports::open_now::{AtWork, Item, Listed, Moved, OpenNow, day_of, open_now};
use checks::reports::said_of_delivery::{of_these, still_planned_answer, together_answer};
use checks::{ChecksError, NotComputed, Until, name_as_shown};
use graph::stand_in::StandInReader;
use graph::{Properties, Reader, props};
use one_thread::*;
use schema::names::{link, record};
use views::Kept;

/// Who reads the increments: whatever is planned, one is open, with one of its two steps delivered, and it is at work.
struct OnePlan;

fn the_beds() -> Item {
    Item::called("epoch:beds", "The beds are dug")
}

impl ReadsPlans for OnePlan {
    fn open_increments(&self, _: &dyn Reader, _: &dyn Kept) -> Result<OpenIncrements, ChecksError> {
        Ok(OpenIncrements {
            open: 1,
            no_signal: 1,
            changes_recorded: 4,
            increments: vec![OpenIncrement {
                epoch_id: "epoch:beds".to_string(),
                name: "The beds are dug".to_string(),
                name_cut: false,
                scheduled: 2,
                delivered: 1,
                withdrawn: 0,
                dropped: 0,
                not_said: 0,
                in_part: 0,
                on_a_check_that_shows_less: 0,
                signals: Vec::new(),
                overtaken_by: None,
                changes_since_it_moved: SinceMoved::Changes(3),
                or_more: false,
                why_never: None,
                precedes: 0,
                preceded_by: 0,
            }],
            reads: READS,
            ..OpenIncrements::default()
        })
    }

    fn increments_now(
        &self,
        _: &dyn Reader,
        _: &dyn Kept,
        held: Option<&str>,
        _: Until,
    ) -> Result<IncrementsNow, ChecksError> {
        Ok(IncrementsNow {
            at_work: held.map(|id| AtWork {
                increment: Item::called(id, "What the session holds"),
                done: 1,
                left: 1,
                next: vec![Item::called("cap:turf", "Lift the turf")],
            }),
            moved_last: None,
            to_close: Listed::default(),
            moved: vec![Moved {
                item: the_beds(),
                on: "2026-04-02".to_string(),
            }],
        })
    }
}

/// A garden with a pump that broke on a day.
fn garden() -> StandInReader {
    StandInReader::new()
        .with_record(record::PROJECT, "proj:p", props! {"name" => "The garden"})
        .with_record(record::COMPONENT, "cmp:pump", props! {"name" => "The pump"})
        .with_record(
            record::TEMPORAL_FACT,
            "fact:leaks",
            props! {"name" => "The pump leaks", "fact_type" => "defect", "subject_id" => "cmp:pump",
            "valid_from" => "2026-03-01"},
        )
}

#[test]
fn what_is_open_now_puts_what_it_is_handed_beside_what_is_broken() {
    let d = garden();
    let open = open_now(&d, &kept(&d), Some("epoch:beds"), Until::none(), &OnePlan).unwrap();
    let work = open.at_work.as_ref().unwrap();
    assert_eq!(
        (work.increment.id.as_str(), work.done, work.left),
        ("epoch:beds", 1, 1)
    );
    assert_eq!(open.broken.count, 1);
    // The increment and the broken thing, the longest unmoved first.
    let (count, first) = open.moved.before("2026-05-01");
    let ids: Vec<&str> = first.iter().map(|m| m.item.id.as_str()).collect();
    assert_eq!((count, ids), (2, vec!["fact:leaks", "epoch:beds"]));
    assert!(!open.is_nothing());

    // With nobody who reads increments the broken thing stands alone, and with nothing broken there is nothing.
    let alone = open_now(&d, &kept(&d), None, Until::none(), &NoPlans).unwrap();
    assert!(alone.at_work.is_none() && !alone.is_nothing());
    assert_eq!(alone.moved.before("2026-05-01").0, 1);
    let nothing = StandInReader::new();
    let open = open_now(&nothing, &kept(&nothing), None, Until::none(), &NoPlans).unwrap();
    assert_eq!(open, OpenNow::default());
    assert!(open.is_nothing());
}

#[test]
fn both_whole_design_reports_show_the_increments_they_are_handed() {
    let d = garden();
    let whole = graph_report(&d, &kept(&d), &OnePlan).unwrap();
    let document = markdown(&whole);
    assert!(document.contains("**1** open (planned and never closed)"));
    assert!(
        document.contains("- `epoch:beds` The beds are dug: 1 of 2 scheduled delivered"),
        "{document}"
    );
    let without = markdown(&graph_report(&d, &kept(&d), &NoPlans).unwrap());
    assert!(!without.contains("## Open increments"));

    let status = |plans: &dyn ReadsPlans| {
        let said = loop_status_for(&d, &kept(&d), None, Until::none(), plans).unwrap();
        serde_json::to_value(&said).unwrap()["open_increments"]["open"].clone()
    };
    assert_eq!((status(&OnePlan), status(&NoPlans)), (1.into(), 0.into()));
}

#[test]
fn the_digest_counts_every_check_and_lists_those_to_look_at() {
    let check = |d: StandInReader, id: &str, status: &str| {
        d.with_record(
            record::VERIFICATION,
            id,
            props! {"name" => id, "status" => status},
        )
    };
    let d = check(garden(), "ver:holds-water", "passing");
    let d = check(d, "ver:no-smell", "failing");
    let whole = graph_report(&d, &kept(&d), &NoPlans).unwrap();
    let said = digest(&whole.verifications, &[]).unwrap();
    assert_eq!(
        (said["total"].clone(), said["omitted"].clone()),
        (2.into(), 1.into())
    );
    assert_eq!(said["by_status"]["failing"], 1);
    assert!(said.to_string().contains("ver:no-smell"));
    assert!(!said.to_string().contains("ver:holds-water"));
}

/// Two functions that each cover a part are asked about together, by the need's id alone, and the answer is told by its id
/// among the records it names.
#[test]
fn whether_parts_are_the_whole_is_asked_of_the_need_named() {
    let built = |d: StandInReader, name: &str| {
        delivered(d, name, REQ).with_link(
            link::SATISFIES,
            &format!("cap:{name}"),
            REQ,
            props! {"coverage" => "partial"},
        )
    };
    let d = built(built(design(), "dig"), "plant");
    let asked = |ids: &[&str]| of_these(&d, &kept(&d), ids.iter().copied()).unwrap();
    let mut said = asked(&[REQ]);
    let row = if said.in_part.is_empty() {
        said.not_said.remove(0)
    } else {
        said.in_part.remove(0)
    };
    assert_eq!(row.requirement, REQ);
    assert!(asked(&[]).is_empty());

    let ids = |ids: &[&str]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    let answer = |gap: &str, of: &[&str]| together_answer(&d, gap, &ids(of)).unwrap();
    assert_eq!(
        answer(&row.together_id, &[REQ]),
        Some((REQ.to_string(), ids(&["cap:dig", "cap:plant"])))
    );
    assert_eq!(answer(&row.together_id, &["cap:dig"]), None);
    assert_eq!(answer("gap:0000000000000000", &[REQ]), None);
}

/// A function marked planned in a part that is built is asked about once, by the need or by itself, and "it is still
/// planned" is told by its id.
#[test]
fn whether_a_planned_function_is_built_is_asked_of_the_records_named() {
    let d = design()
        .with_record(
            record::CAPABILITY,
            "cap:water",
            props! {"name" => "Water the beds", "status" => "planned"},
        )
        .with_link(
            link::SATISFIES,
            "cap:water",
            REQ,
            props! {"coverage" => "full"},
        )
        .with_record(record::COMPONENT, "cmp:pump", props! {"name" => "The pump"})
        .with_record(
            record::VERIFICATION,
            "ver:pump",
            props! {"name" => "The pump runs", "status" => "passing"},
        )
        .with_record(
            record::ARTIFACT,
            "art:pump",
            props! {"name" => "The pump's drawing"},
        );
    let d = with(d, link::ALLOCATED_TO, "cap:water", "cmp:pump");
    let d = with(d, link::REALIZES, "art:pump", "cmp:pump");
    let d = with(d, link::VERIFIES, "ver:pump", "cmp:pump");
    for ids in [vec![REQ], vec!["cap:water"], vec![REQ, "cap:water"]] {
        let found = of_these(&d, &kept(&d), ids.iter().copied()).unwrap();
        assert_eq!(found.whether_built.len(), 1, "{ids:?}");
    }
    let row = of_these(&d, &kept(&d), [REQ])
        .unwrap()
        .whether_built
        .remove(0);
    let told =
        |of: &str| still_planned_answer(&d, &row.still_planned_id, &[of.to_string()]).unwrap();
    assert_eq!(told("cap:water").as_deref(), Some("cap:water"));
    assert_eq!(told(REQ), None);
}

/// A requirement handed to a part and to no function is asked which function of it does the work, with the functions the
/// part has; and it is not delivered by being handed there.
#[test]
fn a_requirement_handed_to_a_part_is_asked_which_function_meets_it() {
    let handed = |to_the_part: Properties| {
        let d = StandInReader::new()
            .with_record(
                record::REQUIREMENT,
                "req:dry",
                props! {"name" => "It keeps the rain out", "status" => "accepted"},
            )
            .with_record(record::COMPONENT, "cmp:roof", props! {"name" => "The roof"})
            .with_record(
                record::CAPABILITY,
                "cap:shed",
                props! {"name" => "Shed water"},
            )
            .with_record(
                record::CAPABILITY,
                "cap:vent",
                props! {"name" => "Let air out"},
            );
        let d = with(d, link::ALLOCATED_TO, "cap:shed", "cmp:roof");
        let d = with(d, link::ALLOCATED_TO, "cap:vent", "cmp:roof");
        d.with_link(link::SATISFIES, "cmp:roof", "req:dry", to_the_part)
    };
    let asked = |d: &StandInReader| {
        let found = of_these(d, &kept(d), ["req:dry"]).unwrap();
        assert!(found.withdrawn.is_empty() && found.not_said.is_empty());
        found.which_function
    };
    for coverage in [
        props! {},
        props! {"coverage" => "planned"},
        props! {"coverage" => "partial"},
    ] {
        let d = handed(coverage);
        let rows = asked(&d);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].requirement, "req:dry");
        assert_eq!(rows[0].name.as_deref(), Some("It keeps the rain out"));
        assert_eq!(rows[0].parts.len(), 1);
        assert_eq!(rows[0].parts[0].id, "cmp:roof");
        assert_eq!(rows[0].parts[0].functions, ["cap:shed", "cap:vent"]);

        // Part of the design: the requirement, the part or a function of it is in it.
        let whole = of_these(&d, &kept(&d), ["req:dry"]).unwrap();
        for (id, n) in [
            ("req:dry", 1),
            ("cmp:roof", 1),
            ("cap:vent", 1),
            ("cmp:x", 0),
        ] {
            let region = std::collections::BTreeSet::from([id.to_string()]);
            assert_eq!(whole.within(&region).which_function.len(), n, "{id}");
        }
    }

    // A function is named, be it only promised; or the part itself is said to be all of it, as with a weight.
    let named = handed(props! {}).with_link(
        link::SATISFIES,
        "cap:shed",
        "req:dry",
        props! {"coverage" => "planned"},
    );
    assert!(asked(&named).is_empty());
    assert!(asked(&handed(props! {"coverage" => "full"})).is_empty());

    // One that is put off or met, and one that was split, waits for no function of its own.
    for status in ["deferred", "met"] {
        let d = handed(props! {}).with_record(
            record::REQUIREMENT,
            "req:dry",
            props! {"name" => "It keeps the rain out", "status" => status},
        );
        assert!(asked(&d).is_empty(), "{status}");
    }
    let split = handed(props! {}).with_record(
        record::REQUIREMENT,
        "req:piece",
        props! {"name" => "The ridge keeps it out", "status" => "accepted"},
    );
    assert!(asked(&with(split, link::DECOMPOSES, "req:piece", "req:dry")).is_empty());

    // With the part withdrawn nothing stands behind it, and that is the other question.
    let gone = handed(props! {}).with_record(
        record::DECISION,
        "dec:flat",
        props! {"name" => "No roof", "status" => "accepted"},
    );
    assert!(asked(&with(gone, link::OBSOLETES, "dec:flat", "cmp:roof")).is_empty());
}

#[test]
fn what_was_not_computed_says_so_in_one_line() {
    let not = NotComputed {
        section: "gaps".to_string(),
        what: "the watering check".to_string(),
        fields: vec!["unwatered_bed".to_string()],
        call: "detect_gaps".to_string(),
        why: "the time was used".to_string(),
        started: false,
        stopped_at: "gaps:watering".to_string(),
    };
    let line = not.line();
    assert!(
        line.contains("the watering check") && line.contains("detect_gaps"),
        "{line}"
    );
    assert!(!line.contains('\n'));
}

/// A check names the results it shares with others, each once; most need none.
#[test]
fn a_check_names_the_shared_results_it_needs() {
    let needing: Vec<_> = checks::gaps::ALL
        .iter()
        .filter(|check| !check.needs().is_empty())
        .collect();
    assert!(!needing.is_empty() && needing.len() < checks::gaps::ALL.len());
    for check in needing {
        let needs = check.needs();
        for (at, one) in needs.iter().enumerate() {
            assert!(
                !needs[..at].contains(one),
                "{} names one twice",
                check.name()
            );
        }
    }
}

/// What a list says of one record: its name, or a question's words, cut when long; its day, when it says one; and whether
/// the time a call was given is used.
#[test]
fn a_record_in_a_list_is_called_by_its_name_and_dated_by_its_day() {
    let long =
        "Lift the turf along the south wall and stack it green side down beside the water butt";
    let d = garden()
        .with_record(
            record::QUESTION,
            "question:sun",
            props! {"question" => "Is there sun"},
        )
        .with_record(record::CAPABILITY, "cap:turf", props! {"name" => long});
    let called = |t: &str, id: &str| name_as_shown(&d.record(t, id).unwrap().unwrap());
    assert_eq!(
        called(record::QUESTION, "question:sun"),
        (Some("Is there sun".to_string()), false)
    );
    let (short, cut) = called(record::CAPABILITY, "cap:turf");
    assert!(cut && short.unwrap().len() < long.len());

    assert_eq!(
        day_of("2026-04-02T10:00:00Z").as_deref(),
        Some("2026-04-02")
    );
    assert_eq!(day_of("in spring"), None);

    assert!(!Until::none().is_past());
    assert!(Until(Some(std::time::Instant::now())).is_past());
}
