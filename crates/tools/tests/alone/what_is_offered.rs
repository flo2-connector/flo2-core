//! What `tools` offers the modules above it beside the tools themselves: the parts of a walk through a hub, the links of one
//! record, the findings of a design as they are listed, and the small readings `callpath`, `exchange` and `host` ask for.

use std::time::Instant;

use checks::reports::propagate::BlastRadius;
use exchange::SettleWhen;
use graph::{Reader, StopSignal};
use serde_json::{Value, json};
use tools::answer::budget::{chars_of, hold_a_merged_search};
use tools::below::{Below, Checks};
use tools::hints::Memory;
use tools::links::{EdgeDirection, EdgeQuery, node_edges};
use tools::on_checks::propagate::{set_out, size_held};
use tools::on_checks::{findings, names_raised};
use tools::on_exchange::settling;
use tools::on_links::invalid_pair_detail;
use tools::served::Opened;
use tools::skill_offers::skill_offers;

use crate::asks_of_checks::small;
use crate::stand_ins::{StandsIn, answers, asked, fails, holding, no_longer_fails};

/// Every served skill is offered once, with its commands under another name, and none that is a tool alone.
#[test]
fn the_skills_are_offered_with_their_commands() {
    let offers = skill_offers();
    assert_eq!(offers.len(), skills::NAMES.len());
    let commands = |name: &str| {
        let offer = offers.iter().find(|o| o.name == name).unwrap();
        assert!(!offer.description.is_empty() && !offer.summary.is_empty());
        offer.commands.clone()
    };
    assert_eq!(commands("jot"), ["note", "log-issue"]);
    assert_eq!(commands("where-am-i"), ["where"]);
    assert!(commands("genesis").is_empty());
    assert!(offers.iter().all(|o| !o.commands.contains(&"debt")));
}

/// The walk a call through a hub sets out on is this design's own, from what the call names; a call that is carried nowhere
/// sets out on none; and a reading that fails is said in its words.
#[test]
fn a_walk_through_a_hub_sets_out_from_what_the_call_names() {
    let open = holding(small());
    let view = open.seen(StopSignal::default(), None);
    let from = |args: Value| {
        let args = args.as_object().unwrap().clone();
        set_out(&open, &view, |name| args.get(name)).map(|carried| carried.map(|c| c.from))
    };
    let walked = from(json!({"seed_ids": ["req:a"], "max_depth": 2}))
        .unwrap()
        .unwrap();
    assert_eq!(walked.radius, BlastRadius::default());
    let asks = asked();
    assert!(
        asks.contains(&"propagate_from 0123456789abcdef [\"req:a\"] 2".to_string()),
        "{asks:?}"
    );
    answers("change_seeds", vec!["cap:b".to_string()]);
    let _ = from(json!({"seed_ids": ["chg:a"], "max_depth": 2}))
        .unwrap()
        .unwrap();
    let asks = asked();
    assert!(
        asks.contains(&"propagate_from 0123456789abcdef [\"cap:b\"] 2".to_string()),
        "from what the change changed: {asks:?}"
    );
    for nowhere in [
        json!({}),
        json!({"arriving_from": "far"}),
        json!({"seed_ids": ["req:a"], "offset": 3}),
    ] {
        assert!(from(nowhere.clone()).unwrap().is_none(), "{nowhere}");
        assert!(asked().is_empty(), "{nowhere}: nothing is read");
    }
    for ask in ["change_seeds", "propagate_from", "increments_reached"] {
        fails(ask, "the disk is gone");
        let words = from(json!({"seed_ids": ["chg:a"]})).unwrap_err();
        assert!(words.contains("the disk is gone"), "{ask}: {words}");
        no_longer_fails(ask);
    }
}

/// The size a reply is held to leaves out the increments reached, here and in each other design's radius, and what the change
/// is to keep within, and nothing else.
#[test]
fn the_increments_reached_are_outside_a_replys_size() {
    let bare =
        json!({"seeds": ["req:a"], "across_designs": [{"design": "far", "radius": {"seeds": []}}]});
    let mut with = bare.clone();
    with["increments_reached"] = json!({"count": 1});
    with["works_within"] = json!({"how": "Keep the work inside."});
    with["across_designs"][0]["radius"]["increments_reached"] = json!({"count": 2});
    assert_eq!(size_held(&with), chars_of(&bare));
    assert_eq!(size_held(&bare), chars_of(&bare));
}

/// One record's links are counted whole and listed as they are filtered, each with the argument behind it.
#[test]
fn a_records_links_are_counted_whole_and_listed_as_filtered() {
    let open = holding(small());
    let view = open.seen(StopSignal::default(), None);
    let record = view.record("Requirement", "req:a").unwrap().unwrap();
    let reasoning = StandsIn::reasoning_of(&view, None).unwrap();
    answers("reasoning_of_a_link", json!({"reads": "sound"}));
    let query = |types: &[&str]| EdgeQuery {
        direction: EdgeDirection::Both,
        edge_types: types.iter().map(ToString::to_string).collect(),
        exclude_edge_types: vec![],
        limit: None,
        offset: 0,
    };
    let of = |types: &[&str]| {
        node_edges::<StandsIn>(&view, &reasoning, &record, &query(types), 30_000, 0).unwrap()
    };
    let all = of(&[]);
    assert_eq!((all.total, all.matched, all.items.len()), (1, 1, 1));
    assert_eq!(all.items[0].from_id, "cap:b");
    assert_eq!(all.items[0].argument, Some(json!({"reads": "sound"})));
    let none = of(&["VERIFIES"]);
    assert_eq!((none.total, none.matched, none.filtered_out), (1, 0, 1));
    assert!(none.empty_because.is_some());
}

/// The findings of a design are what the checks found with what was acknowledged set apart, each with the decision that did;
/// and every name a check may raise is listed once.
#[test]
fn the_findings_are_listed_with_what_was_acknowledged_apart() {
    let open = holding(small());
    let view = open.seen(StopSignal::default(), None);
    let found = |id: &str| {
        checks::Finding::new(
            checks::FindingName::UnsatisfiedRequirement,
            checks::Scope::Capability,
            0.7,
            "Nothing meets it",
            "",
            vec![id.to_string()],
            2,
            "",
        )
    };
    let both = checks::Found {
        findings: vec![found("req:a"), found("req:b")],
        not_computed: vec![],
        looked: Default::default(),
    };
    answers("run_checks", both);
    let all = findings::<StandsIn>(&view, open.kept()).unwrap();
    assert_eq!(all.open, [found("req:a"), found("req:b")]);
    assert!(all.acknowledged.is_empty());
    let decided = checks::Acknowledgement {
        decision_id: "decision:ack:1".into(),
        reason: "It is fine.".into(),
    };
    let apart = checks::SetApart {
        open: vec![found("req:b")],
        acknowledged: vec![(found("req:a"), decided)],
    };
    answers("set_acknowledged_apart", apart);
    let all = findings::<StandsIn>(&view, open.kept()).unwrap();
    assert_eq!(all.open, [found("req:b")]);
    assert_eq!(
        all.acknowledged,
        [(found("req:a"), "decision:ack:1".to_string())]
    );

    let names = names_raised();
    assert!(names.contains(&checks::FindingName::UnsatisfiedRequirement));
    assert!(names.is_sorted() && names.windows(2).all(|two| two[0] != two[1]));
}

/// The values that settle intent are handed to an import as `kinds` states them: each once, a requirement's `accepted` among
/// them.
#[test]
fn an_import_is_told_every_value_that_settles_intent() {
    let rules = settling();
    let of: Vec<(&str, &str)> = rules
        .iter()
        .map(|r| (r.record_type.as_str(), r.property.as_str()))
        .collect();
    let mut once = of.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), of.len(), "{of:?}");
    let status = rules
        .iter()
        .find(|r| r.record_type == "Requirement" && r.property == "status")
        .expect("a requirement's status settles intent");
    let settles = match &status.when {
        SettleWhen::NotIn(values) => !values.contains(&"accepted".to_string()),
        SettleWhen::In(values) => values.contains(&"accepted".to_string()),
        SettleWhen::Present => true,
    };
    assert!(settles, "{status:?}");
}

/// The tail of a refused link names what does join the two types, or says that nothing does.
#[test]
fn a_refused_link_is_answered_with_what_does_join_the_two() {
    let words = invalid_pair_detail("Capability", "Requirement");
    assert!(words.contains("SATISFIES"), "{words}");
    let unknown = invalid_pair_detail("Nothing", "Requirement");
    assert!(unknown.contains("Nothing"), "{unknown}");
    assert_ne!(words, unknown);
}

/// A search of every design is held to its size by whole hits from the end, and says how many there were.
#[test]
fn a_merged_search_gives_up_whole_hits() {
    let hit = |n: usize| json!({"id": format!("req:{n}"), "name": "A name of some length to be found by"});
    let whole =
        json!({"count": 40, "hits": (0..40).map(hit).collect::<Vec<_>>(), "designs_searched": []});
    assert_eq!(hold_a_merged_search(whole.clone(), 100_000), whole);
    let held = hold_a_merged_search(whole, 1_500);
    assert!(chars_of(&held) <= 1_500, "{held}");
    assert_eq!(held["count"], 40);
    let hits = held["hits"].as_array().unwrap();
    assert!(!hits.is_empty() && hits.len() < 40, "{held}");
    for (n, one) in hits.iter().enumerate() {
        assert_eq!(one, &hit(n), "each hit that is left is whole");
    }
}

/// Calls refused before a design was named for them count towards the end of a batch, and act on no hint.
#[test]
fn a_refused_call_counts_and_acts_on_nothing() {
    let now = Instant::now();
    let mut passed = Memory::default();
    let mut other = passed.clone();
    passed.pass(3);
    assert_ne!(passed, other, "they are counted");
    other.pass(1);
    other.pass(2);
    assert_eq!(passed, other);
    assert_eq!(passed.held_back(now), Memory::default().held_back(now));
}

/// An open design hands out the design itself and its text index, and what is read of either is read of that one.
#[test]
fn an_open_design_hands_out_what_it_is_made_of() {
    let open = holding(small());
    assert_eq!(StandsIn::identity(open.whole()), open.identity());
    let newest = Some(schema::the_schema().version());
    assert_eq!(open.made_under(), newest);
    let before = StandsIn::store_stats(open.whole()).values_copied_out;
    let view = open.seen(StopSignal::default(), None);
    assert!(view.record("Requirement", "req:a").unwrap().is_some());
    let after = StandsIn::store_stats(open.whole()).values_copied_out;
    assert!(after > before, "the same design: {before} then {after}");
    asked();
    StandsIn::wait_confirmed(open.index()).unwrap();
    assert_eq!(asked(), ["wait_confirmed"]);
}
