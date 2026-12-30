//! The reading of delivery as another module is handed it: each ask of [`ReadsDelivery`] is the answer of the one reading
//! every report here asks, on stand-ins.

#[path = "shared/one_thread.rs"]
mod one_thread;

use checks::delivered::{NotWanted, Reads, ReadsDelivery, SPLIT_DEPTH, delivery};
use graph::Reader;
use graph::props;
use graph::stand_in::StandInReader;
use one_thread::*;
use schema::names::{link, record};

/// The two ways it is asked say the same: with the results the design keeps, and from the records' own links.
fn both<T: PartialEq + std::fmt::Debug>(
    d: &StandInReader,
    ask: impl Fn(&dyn ReadsDelivery) -> T,
) -> T {
    let kept = kept(d);
    let answer = ask(&*delivery(d, Some(&kept)));
    assert_eq!(answer, ask(&*delivery(d, None)));
    answer
}

#[test]
fn a_requirement_stands_as_its_links_say() {
    let whole = || delivered(design(), "roof", REQ);
    let by = vec!["cap:roof".to_string()];
    assert_eq!(
        both(&whole(), |r| r.standing(REQ).unwrap()),
        Reads::Delivered(by.clone())
    );
    assert!(!both(&whole(), |r| r.rests_on_less(REQ, &by).unwrap()));
    assert!(both(&whole(), |r| r.is_built("cap:roof").unwrap()));
    assert!(both(&whole(), |r| r
        .is_checked_somewhere("cap:roof")
        .unwrap()));
    assert_eq!(both(&design(), |r| r.standing(REQ).unwrap()), Reads::Not);

    for (coverage, reads) in [(None, Reads::NotSaid), (Some("partial"), Reads::InPart)] {
        let more = coverage.map_or(props! {}, |c| props! {"coverage" => c});
        let d = whole().with_link(link::SATISFIES, "cap:roof", REQ, more);
        assert_eq!(both(&d, |r| r.standing(REQ).unwrap()), reads);
    }

    let d = split(&[("a", true), ("b", false)]);
    assert_eq!(
        both(&d, |r| r.pieces_that_stand(REQ).unwrap()),
        ["req:a", "req:b"]
    );
    let counts = |r: &dyn ReadsDelivery| {
        let into = r.how_many_stand_in(REQ, link::DECOMPOSES).unwrap();
        (
            into,
            r.how_many_stand_out("req:a", link::DECOMPOSES).unwrap(),
        )
    };
    assert_eq!(both(&d, counts), (2, 1));
    assert_eq!(both(&without(d, &["req:b"]), counts), (1, 1));
}

#[test]
fn what_nobody_wants_says_why() {
    let gone = without(design(), &[REQ]);
    assert!(both(&gone, |r| r.is_withdrawn(REQ).unwrap()));
    let dropped = marked(design(), &[REQ], "dropped");
    for (d, why) in [
        (&gone, NotWanted::Withdrawn),
        (&dropped, NotWanted::Dropped),
    ] {
        assert_eq!(both(d, |r| r.not_wanted(REQ).unwrap()), Some(why));
        let item = |r: &dyn ReadsDelivery| r.item_not_wanted(record::REQUIREMENT, REQ).unwrap();
        assert_eq!(both(d, item), Some(why));
        assert_eq!(both(d, |r| r.standing(REQ).unwrap()), Reads::NotWanted);
    }
    assert_eq!(both(&design(), |r| r.not_wanted(REQ).unwrap()), None);
}

#[test]
fn a_planned_function_in_a_finished_part_is_asked_about() {
    // The function shows nothing of its own, and the part it is in is built and checked.
    let d = named(
        design(),
        record::CAPABILITY,
        "cap:f",
        props! {"status" => "planned"},
    );
    let d = d.with_link(link::SATISFIES, "cap:f", REQ, props! {"coverage" => "full"});
    let d = with(parts(d, &["cmp:a"]), link::ALLOCATED_TO, "cap:f", "cmp:a");
    let d = named(d, record::ARTIFACT, "art:a", props! {});
    let d = named(
        d,
        record::VERIFICATION,
        "ver:a",
        props! {"status" => "passing"},
    );
    let d = with(d, link::REALIZES, "art:a", "cmp:a");
    let d = with(d, link::VERIFIES, "ver:a", "cmp:a");
    assert!(both(&d, |r| r.is_asked_whether_built("cap:f").unwrap()));
    assert_eq!(
        both(&d, |r| r.to_ask_whether_built(REQ).unwrap()),
        ["cap:f"]
    );
    assert!(both(&d, |r| r
        .waits_on_whether_built(REQ, SPLIT_DEPTH)
        .unwrap()));
    assert!(!both(&design(), |r| r
        .waits_on_whether_built(REQ, SPLIT_DEPTH)
        .unwrap()));
}

#[test]
fn a_record_is_parked_concluded_or_landed() {
    let d = decision(design(), "dec:later", "accepted");
    let d = d.with_link(
        link::GOVERNED_BY,
        REQ,
        "dec:later",
        props! {"ruling" => "parks"},
    );
    assert!(both(&d, |r| r.is_parked(REQ).unwrap()));
    assert!(!both(&design(), |r| r.is_parked(REQ).unwrap()));

    let d = named(design(), record::INFERENCE, "inf:s", props! {});
    let d = with(d, link::CONCLUDES, "inf:s", REQ);
    assert!(both(&d, |r| r.is_concluded(REQ).unwrap()));
    assert!(!both(&design(), |r| r.is_concluded(REQ).unwrap()));

    let landed = |d: &StandInReader| {
        let heir = d.record(record::REQUIREMENT, REQ).unwrap().unwrap();
        both(d, |r| r.has_landed(&heir).unwrap())
    };
    assert!(!landed(&design()));
    assert!(landed(&marked(design(), &[REQ], "accepted")));
}
