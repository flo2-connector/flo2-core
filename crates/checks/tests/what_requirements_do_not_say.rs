//! What the accepted requirements leave unsaid (detailed design 7, "What the accepted requirements do not say"), on stand-ins: a
//! school garden, what is wanted of it, and where each of that came from.

use checks::Until;
use checks::reports::not_said_of_requirements::{
    Answered, NotSaid, Unsaid, answered, not_said_of_requirements,
};
use graph::stand_in::StandInReader;
use graph::{Properties, props};
use schema::names::{link, record};
use views::stand_in::StandInKept;

const DRY: &str = "req:dry";

fn wanted(name: &str) -> Properties {
    props! {"name" => name, "status" => "accepted"}
}

/// A garden shed that is to stay dry, and nothing more said of it.
fn garden() -> StandInReader {
    StandInReader::new().with_record(record::REQUIREMENT, DRY, wanted("The shed stays dry"))
}

fn read(d: &StandInReader) -> NotSaid {
    let kept =
        StandInKept::over(d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    not_said_of_requirements(d, &kept, Until::none()).unwrap()
}

/// What one requirement leaves unsaid.
fn of(d: &StandInReader, id: &str) -> Vec<&'static str> {
    let found = read(d).requirements.into_iter();
    let mut its = found.filter(|one| one.requirement == id);
    its.next()
        .map(|one| one.not_said.into_keys().map(Unsaid::name).collect())
        .unwrap_or_default()
}

/// A decision under which a person's answer to `answer_under` is kept.
fn with_answer(d: StandInReader, answer_under: &str) -> StandInReader {
    d.with_record(
        record::DECISION,
        &answer_under.replace("gap:", "decision:ack:"),
        props! {"name" => "Answered", "status" => "accepted", "rationale" => "She said so."},
    )
}

#[test]
fn an_accepted_requirement_says_who_asked_why_and_how_it_is_checked() {
    assert_eq!(of(&garden(), DRY), ["source", "reason", "check"]);
    let said = garden().with_record(
        record::REQUIREMENT,
        DRY,
        props! {"name" => "The shed stays dry", "status" => "accepted", "source" => "The gardener",
        "rationale" => "Seed that gets wet is lost."},
    );
    assert_eq!(of(&said, DRY), ["check"]);
    // Blank words say nothing.
    let blank = garden().with_record(
        record::REQUIREMENT,
        DRY,
        props! {"name" => "The shed stays dry", "status" => "accepted", "rationale" => "  "},
    );
    assert_eq!(of(&blank, DRY), ["source", "reason", "check"]);
}

/// Only what somebody accepted is asked about: not a thought, not what was met or dropped, and no statement of an argument.
#[test]
fn a_thought_and_a_statement_of_an_argument_are_not_read() {
    for status in ["proposed", "deferred", "dropped", "met"] {
        let d = StandInReader::new().with_record(
            record::REQUIREMENT,
            DRY,
            props! {"name" => "The shed stays dry", "status" => status},
        );
        assert_eq!(read(&d), NotSaid::default(), "{status}");
    }
    let lemma = StandInReader::new().with_record(
        record::REQUIREMENT,
        DRY,
        props! {"name" => "Water runs down", "status" => "accepted", "statement_kind" => "lemma"},
    );
    assert_eq!(read(&lemma), NotSaid::default());
    let withdrawn = garden()
        .with_record(
            record::DECISION,
            "dec:no-shed",
            props! {"name" => "No shed", "status" => "accepted"},
        )
        .with_link(link::OBSOLETES, "dec:no-shed", DRY, props! {});
    assert_eq!(read(&withdrawn), NotSaid::default());
}

/// Where a requirement came from: one somebody stated, a piece of another, or one a decision brought about. The last two name
/// what they came from, and one that names nothing is asked what it was.
#[test]
fn a_requirement_that_says_it_came_from_something_names_what() {
    let from = |lineage: &str| {
        StandInReader::new().with_record(
            record::REQUIREMENT,
            DRY,
            props! {"name" => "The shed stays dry", "status" => "accepted", "source" => "The gardener",
            "rationale" => "Seed that gets wet is lost.", "lineage" => lineage},
        )
    };
    assert_eq!(of(&from("original"), DRY), ["check"]);
    assert_eq!(of(&from("decomposed"), DRY), ["check", "origin"]);
    assert_eq!(of(&from("derived"), DRY), ["check", "origin"]);

    let whole = |d: StandInReader| {
        d.with_record(record::REQUIREMENT, "req:seed", wanted("The seed lasts"))
            .with_link(link::DECOMPOSES, DRY, "req:seed", props! {})
    };
    assert_eq!(of(&whole(from("decomposed")), DRY), ["check"]);
    let decided = |d: StandInReader, status: &str| {
        d.with_record(
            record::DECISION,
            "dec:shed",
            props! {"name" => "A shed and no cellar", "status" => status},
        )
        .with_link(link::GOVERNED_BY, DRY, "dec:shed", props! {})
    };
    assert_eq!(of(&decided(from("derived"), "accepted"), DRY), ["check"]);
    assert_eq!(
        of(&decided(from("derived"), "proposed"), DRY),
        ["check", "origin"],
        "one that nobody settled has brought nothing about"
    );
    // The one is not the other: a decision does not say which whole it was split from.
    assert_eq!(
        of(&decided(from("decomposed"), "accepted"), DRY),
        ["check", "origin"]
    );
    assert_eq!(of(&whole(from("derived")), DRY), ["check", "origin"]);

    let asked = read(&from("derived")).requirements.remove(0).not_said;
    let answer_under = &asked[&Unsaid::Origin];
    assert_eq!(
        answered(answer_under, &[DRY.to_string()]),
        Some(Answered::OfRequirement(DRY.into(), Unsaid::Origin))
    );
    assert_eq!(
        of(&with_answer(from("derived"), answer_under), DRY),
        ["check"]
    );
}

/// What stands beside the requirement says it too.
#[test]
fn a_reason_and_a_source_are_found_where_they_were_kept() {
    let decision = |id: &str, status: &str| {
        garden()
            .with_record(
                record::DECISION,
                id,
                props! {"name" => "A shed and no cellar", "status" => status},
            )
            .with_link(link::GOVERNED_BY, DRY, id, props! {})
    };
    assert_eq!(
        of(&decision("dec:shed", "accepted"), DRY),
        ["source", "check"]
    );
    assert_eq!(
        of(&decision("dec:shed", "proposed"), DRY),
        ["source", "reason", "check"],
        "one that nobody settled is no reason yet"
    );
    assert_eq!(
        of(&decision("decision:ack:1", "accepted"), DRY),
        ["source", "reason", "check"],
        "what a person said of a finding is no reason for the requirement"
    );
    let grown = garden()
        .with_record(record::DECISION, "dec:idea", props! {"name" => "A shed?"})
        .with_link(link::EVOLVES_INTO, "dec:idea", DRY, props! {});
    assert_eq!(of(&grown, DRY), ["source", "check"]);

    let by = |roles: Properties| {
        garden()
            .with_record(record::CONTRIBUTOR, "who:ada", props! {"name" => "Ada"})
            .with_link(link::AUTHORED_BY, DRY, "who:ada", roles)
    };
    assert_eq!(of(&by(props! {}), DRY), ["reason", "check"]);
    let approved = by(props! {"roles" => graph::Value::List(vec!["approver".into()])});
    assert_eq!(
        of(&approved, DRY),
        ["source", "reason", "check"],
        "who agreed to it is not who asked for it"
    );
    let letter = garden()
        .with_record(
            record::ARTIFACT,
            "art:letter",
            props! {"name" => "A letter"},
        )
        .with_link(link::DOCUMENTS, "art:letter", DRY, props! {});
    assert_eq!(of(&letter, DRY), ["reason", "check"]);
}

/// A piece has its source and its reason in the whole; the whole is checked when each of its pieces is.
#[test]
fn a_piece_is_explained_by_the_whole_and_the_whole_checked_by_its_pieces() {
    let split = ["req:roof", "req:floor"]
        .into_iter()
        .fold(garden(), |d, id| {
            d.with_record(record::REQUIREMENT, id, wanted(id))
                .with_link(link::DECOMPOSES, id, DRY, props! {})
        });
    assert_eq!(of(&split, "req:roof"), ["check"]);
    let checked = |d: StandInReader, check: &str, what: &str| {
        d.with_record(
            record::VERIFICATION,
            check,
            props! {"name" => "A hose on it for an hour", "status" => "planned"},
        )
        .with_link(link::VERIFIES, check, what, props! {})
    };
    let one = checked(split, "ver:roof", "req:roof");
    assert_eq!(of(&one, DRY), ["source", "reason", "check"]);
    let both = checked(one, "ver:floor", "req:floor");
    assert_eq!(of(&both, DRY), ["source", "reason"]);
}

/// A check of what satisfies the requirement, or of the part that is given to, is a way to know; one replaced by another is not.
#[test]
fn a_check_counts_wherever_it_is_made() {
    let kept_dry = || {
        garden()
            .with_record(
                record::CAPABILITY,
                "cap:roof",
                props! {"name" => "Shed rain"},
            )
            .with_record(record::COMPONENT, "cmp:roof", props! {"name" => "The roof"})
            .with_link(link::SATISFIES, "cap:roof", DRY, props! {})
            .with_link(link::ALLOCATED_TO, "cap:roof", "cmp:roof", props! {})
    };
    assert_eq!(of(&kept_dry(), DRY), ["source", "reason", "check"]);
    let check = |of: &str, status: &str| {
        kept_dry()
            .with_record(
                record::VERIFICATION,
                "ver:hose",
                props! {"name" => "A hose on it", "status" => status},
            )
            .with_link(link::VERIFIES, "ver:hose", of, props! {})
    };
    for made_of in [DRY, "cap:roof", "cmp:roof"] {
        assert_eq!(of(&check(made_of, "planned"), DRY), ["source", "reason"]);
    }
    assert_eq!(
        of(&check(DRY, "superseded"), DRY),
        ["source", "reason", "check"]
    );
    // What another design does for it is checked there, and cannot be read here.
    let elsewhere = garden()
        .with_record(
            record::RESOURCE,
            "res:builder",
            props! {"name" => "The builder's roof"},
        )
        .with_link(link::SATISFIES, "res:builder", DRY, props! {});
    assert_eq!(of(&elsewhere, DRY), ["source", "reason"]);
}

/// A design that states no need is asked once whether it has one; one that states a need is asked which requirements lead to none.
#[test]
fn needs_are_asked_for_one_by_one_only_where_the_design_states_one() {
    let found = read(&garden());
    let answer_under = found.states_no_need.expect("no need is stated");
    assert_eq!(answered(&answer_under, &[]), Some(Answered::StatesNoNeed));
    let none = with_answer(garden(), &answer_under);
    assert_eq!(read(&none).states_no_need, None);
    assert_eq!(read(&StandInReader::new()), NotSaid::default());

    let with_need = garden()
        .with_record(
            record::REQUIREMENT,
            "req:children-grow-food",
            props! {"name" => "Children grow what they eat", "status" => "accepted", "kind" => "business"},
        )
        .with_record(record::REQUIREMENT, "req:seed", wanted("Seed keeps until spring"))
        .with_link(link::DECOMPOSES, "req:seed", "req:children-grow-food", props! {});
    let found = read(&with_need);
    assert_eq!((found.read, &found.states_no_need), (3, &None));
    assert_eq!(of(&with_need, DRY), ["source", "reason", "check", "need"]);
    assert_eq!(of(&with_need, "req:seed"), ["check"]);
    assert_eq!(
        of(&with_need, "req:children-grow-food"),
        ["source", "check"],
        "a need is what the others are for"
    );
    let below = with_need.with_link(link::DECOMPOSES, DRY, "req:seed", props! {});
    assert_eq!(of(&below, DRY), ["check"], "at any depth");
    let derived = StandInReader::new()
        .with_record(
            record::REQUIREMENT,
            "req:children-grow-food",
            props! {"name" => "Children grow what they eat", "kind" => "business"},
        )
        .with_record(
            record::REQUIREMENT,
            DRY,
            props! {"name" => "The shed stays dry", "status" => "accepted", "lineage" => "derived"},
        );
    assert_eq!(
        of(&derived, DRY),
        ["source", "reason", "check", "origin"],
        "a decision brought it about: it leads up to that and to no need, and is asked which decision it was"
    );
}

/// An answer is about one thing one requirement does not say.
#[test]
fn an_answer_ends_one_question_and_no_other() {
    let found = read(&garden());
    let its_check = &found.requirements[0].not_said[&Unsaid::Check];
    let named = ["who:ada".to_string(), DRY.to_string()];
    assert_eq!(
        answered(its_check, &named),
        Some(Answered::OfRequirement(DRY.into(), Unsaid::Check))
    );
    assert_eq!(answered(its_check, &["req:other".to_string()]), None);
    let d = with_answer(garden(), its_check);
    assert_eq!(of(&d, DRY), ["source", "reason"]);
}

/// The weightier come first, and among those the ones that leave most unsaid.
#[test]
fn the_weightiest_are_named_first() {
    let with = |d: StandInReader, id: &str, priority: &str, source: &str| {
        d.with_record(
            record::REQUIREMENT,
            id,
            props! {"name" => id, "status" => "accepted", "priority" => priority, "source" => source},
        )
    };
    let mut d = with(garden(), "req:a-low", "low", "");
    d = with(d, "req:b-high", "high", "Ada");
    d = with(d, "req:c-high", "high", "");
    d = with(d, "req:d-critical", "critical", "Ada");
    let order: Vec<_> = read(&d).requirements.into_iter().collect();
    let order: Vec<_> = order.iter().map(|one| one.requirement.as_str()).collect();
    assert_eq!(
        order,
        [
            "req:d-critical",
            "req:c-high",
            "req:b-high",
            DRY,
            "req:a-low"
        ]
    );
}

/// A part of the answer would read as the whole.
#[test]
fn a_reading_that_is_stopped_gives_nothing() {
    let d = garden();
    let kept =
        StandInKept::over(&d).with_withdrawn_by(kinds::common::definitions::withdrawn_definition());
    let past = Until(Some(std::time::Instant::now()));
    let stopped = not_said_of_requirements(&d, &kept, past);
    assert_eq!(stopped, Err(checks::ChecksError::Stopped));
}
