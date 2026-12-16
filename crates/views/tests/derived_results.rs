//! The checks of interface 14 (`docs/interfaces/14-derived-results.md`), section 8, and `views`' own tests in
//! detailed design 4, section 8, for the results build 3 adds: the counts, the design network and the centrality
//! measure. That each result moved forward equals the same result built fresh is interface 5's point, checked in
//! `list_of_changes.rs`. Each check runs on both store backends (`<check>::in_memory`, and `<check>::on_rocksdb`
//! with `views`' `rocksdb` feature), except the reading of the crate's own sources.

mod common;

use std::sync::{Arc, Barrier};

use common::{
    Backend, as_network, batch, decision, definitions, fresh_centrality, fresh_count,
    fresh_network, on_both_backends, props, read_at_the_store, req,
};
use graph::{Design, Expect, GraphError, Properties, Reader as _, StopSignal, View};
use views::{Count, Definitions, Derived, Views, ViewsError, Withdrawn};

/// The type of the one record holding `id`: a link is put with each end's type (owner's word of 2026-12-08).
fn type_of<R: graph::Reader + ?Sized>(reader: &R, id: &str) -> String {
    match reader.record_by_id(id).unwrap() {
        graph::ById::One(record) => record.record_type,
        other => panic!("{id} is not held by one record: {other:?}"),
    }
}

fn cap(name: &str) -> Properties {
    props(&[("name", name), ("description", "Does it.")])
}

fn component(name: &str) -> Properties {
    props(&[("name", name), ("purpose", "Holds it.")])
}

/// Every result build 3 adds, asked on `view`, and each checked against the same result built fresh from it.
fn each_answers_as_of_its_own_commit(views: &Views, view: &View) {
    for which in [
        Count::Records("Requirement"),
        Count::Records("Capability"),
        Count::Links("SATISFIES"),
        Count::Links("DEPENDS_ON"),
    ] {
        assert_eq!(
            views.count(view, which).unwrap(),
            fresh_count(view, which),
            "{which:?} at commit {}",
            view.commit_number()
        );
    }
    let network = views.network(view).unwrap();
    let fresh = fresh_network(view);
    assert_eq!(as_network(&network), fresh);
    let expected = fresh_centrality(&fresh.0, &fresh.1);
    let measure = views.centrality(view).unwrap();
    for (id, score) in measure.iter() {
        assert!((score - expected[id]).abs() < 1e-12, "{id}: {score}");
    }
}

fn two_views_held_at_once_each_answer_the_counts_the_network_and_the_centrality_as_of_their_own_commit(
    backend: Backend,
) {
    let design = backend.design();
    let views = Views::register(&design, definitions()).unwrap();

    // Commit 1: a path of three requirements. Its view is held and never asked until the end.
    let mut b = batch(&design);
    for id in ["req:a", "req:b", "req:c"] {
        b.put_record("Requirement", id, req(id), Expect::New)
            .unwrap();
    }
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:a",
        "Requirement",
        "req:b",
        Properties::new(),
    )
    .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:b",
        "Requirement",
        "req:c",
        Properties::new(),
    )
    .unwrap();
    b.commit().unwrap();
    let never_asked = design.view();

    // Commit 2: a capability satisfying the end of the path. Its view is asked now, and again after commit 3.
    let mut b = batch(&design);
    b.put_record("Capability", "cap:x", cap("X"), Expect::New)
        .unwrap();
    b.put_link(
        "SATISFIES",
        "Capability",
        "cap:x",
        "Requirement",
        "req:c",
        Properties::new(),
    )
    .unwrap();
    b.commit().unwrap();
    let before = design.view();
    each_answers_as_of_its_own_commit(&views, &before);
    let held_then = views.centrality(&before).unwrap();
    assert_eq!(
        views.count(&before, Count::Records("Requirement")).unwrap(),
        3
    );
    assert_eq!(views.network(&before).unwrap().link_count(), 3);
    // On the path cap:x - req:c - req:b - req:a, req:c lies between cap:x and two others: 4 of 6 ordered pairs.
    assert_eq!(held_then.of("req:c"), Some(4.0 * (1.0 / 6.0)));

    // Commit 3: req:b deleted with its links, and req:d made. The network changes, and the counts move.
    let mut b = batch(&design);
    b.delete_record("Requirement", "req:b").unwrap();
    b.put_record("Requirement", "req:d", req("D"), Expect::New)
        .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:d",
        "Requirement",
        "req:a",
        Properties::new(),
    )
    .unwrap();
    b.commit().unwrap();
    let after = design.view();
    each_answers_as_of_its_own_commit(&views, &after);
    assert_eq!(
        views.count(&after, Count::Records("Requirement")).unwrap(),
        3
    );
    assert_eq!(views.count(&after, Count::Links("DEPENDS_ON")).unwrap(), 1);
    assert_eq!(
        views.network(&after).unwrap().ids(),
        ["cap:x", "req:a", "req:c", "req:d"]
    );
    assert_eq!(views.centrality(&after).unwrap().of("req:b"), None);

    // The view before commit 3, held across it, answers as of its own commit, from what it already held.
    let built = views.builds(Derived::Network);
    each_answers_as_of_its_own_commit(&views, &before);
    assert!(Arc::ptr_eq(&views.centrality(&before).unwrap(), &held_then));
    assert_eq!(views.count(&before, Count::Links("DEPENDS_ON")).unwrap(), 2);
    assert_eq!(views.builds(Derived::Network), built);

    // And the view of commit 1, asked only now, builds from its own commit, not the current one.
    each_answers_as_of_its_own_commit(&views, &never_asked);
    assert_eq!(
        views
            .count(&never_asked, Count::Records("Capability"))
            .unwrap(),
        0
    );
    assert_eq!(
        views.network(&never_asked).unwrap().ids(),
        ["req:a", "req:b", "req:c"]
    );
    assert_eq!(
        views.centrality(&never_asked).unwrap().of("req:b"),
        Some(1.0)
    );
}

/// A new design with `views` registered on it, filled.
fn filled_with_views(backend: Backend, definitions: Definitions) -> (common::TestDesign, Views) {
    let design = backend.design();
    let views = Views::register(&design, definitions).unwrap();
    fill(&design);
    (design, views)
}

/// A new design, filled, with no in-step consumer.
fn filled(backend: Backend) -> common::TestDesign {
    let design = backend.design();
    fill(&design);
    design
}

/// A hundred requirements in a chain, each satisfied by a capability of its own.
fn fill(design: &Design) {
    let mut b = batch(design);
    for i in 0..100 {
        let (r, c) = (format!("req:{i:03}"), format!("cap:{i:03}"));
        b.put_record("Requirement", &r, req("R"), Expect::New)
            .unwrap();
        b.put_record("Capability", &c, cap("C"), Expect::New)
            .unwrap();
        b.put_link(
            "SATISFIES",
            "Capability",
            &c,
            "Requirement",
            &r,
            Properties::new(),
        )
        .unwrap();
        if i > 0 {
            b.put_link(
                "DEPENDS_ON",
                "Requirement",
                &r,
                "Requirement",
                &format!("req:{:03}", i - 1),
                Properties::new(),
            )
            .unwrap();
        }
    }
    b.commit().unwrap();
}

/// The same writes on any design: a requirement made, linked and changed, another's link deleted.
fn the_same_writes(design: &Design) {
    let mut b = batch(design);
    b.put_record("Requirement", "req:new", req("New"), Expect::New)
        .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:new",
        "Requirement",
        "req:050",
        Properties::new(),
    )
    .unwrap();
    b.change_record(
        "Requirement",
        "req:010",
        props(&[("statement", "Changed.")]),
        &[],
    )
    .unwrap();
    b.delete_link("SATISFIES", "cap:020", "req:020").unwrap();
    assert!(b.commit().unwrap().consumer_failures.is_empty());
}

fn all_asks(views: &Views, view: &View) {
    views.count(view, Count::Records("Requirement")).unwrap();
    views.count(view, Count::Links("DEPENDS_ON")).unwrap();
    views.network(view).unwrap();
    views.centrality(view).unwrap();
}

fn a_design_opened_and_never_asked_scans_nothing_and_one_asked_twice_scans_at_most_once(
    backend: Backend,
) {
    // Two designs alike, closed and opened again as the next run of the program opens them. `views` is registered
    // on one; the other has no in-step consumer at all.
    let with = filled(backend).reopen();
    let bare = filled(backend).reopen();
    let opened = read_at_the_store(&with);
    let views = Views::register(&with, definitions()).unwrap();
    assert_eq!(
        read_at_the_store(&with),
        opened,
        "registering reads nothing"
    );

    // Never asked, `views` adds no read to a commit: the same writes read the same at the store on each design.
    let (with_before, bare_before) = (read_at_the_store(&with), read_at_the_store(&bare));
    the_same_writes(&with);
    the_same_writes(&bare);
    assert_eq!(
        read_at_the_store(&with) - with_before,
        read_at_the_store(&bare) - bare_before,
        "a design never asked for a derived result reads at a commit what one without `views` reads"
    );
    for result in [
        Derived::Counts,
        Derived::Withdrawn,
        Derived::Network,
        Derived::Centrality,
    ] {
        assert_eq!(views.builds(result), 0, "{result} was never built");
    }

    // Asked twice on one view: the first ask reads, the second reads nothing at the store.
    let view = with.view();
    let first = read_at_the_store(&with);
    all_asks(&views, &view);
    let second = read_at_the_store(&with);
    assert!(
        second > first,
        "the first ask built each result from the view"
    );
    all_asks(&views, &view);
    assert_eq!(
        read_at_the_store(&with),
        second,
        "the second ask read nothing"
    );
    assert_eq!(
        views.builds(Derived::Counts),
        2,
        "one count of each type asked"
    );
    assert_eq!(views.builds(Derived::Network), 1);
    assert_eq!(views.builds(Derived::Centrality), 1);

    // After a commit that leaves the network as it was, every result was moved forward: asking reads nothing.
    let mut b = batch(&with);
    b.change_record(
        "Requirement",
        "req:020",
        props(&[("statement", "Again.")]),
        &[],
    )
    .unwrap();
    b.put_record("Decision", "dec:a", decision("proposed"), Expect::New)
        .unwrap();
    b.delete_record("Decision", "dec:a").unwrap();
    b.put_link(
        "OBSOLETES",
        "Requirement",
        "req:030",
        "Requirement",
        "req:031",
        Properties::new(),
    )
    .unwrap();
    b.commit().unwrap();
    let next = with.view();
    let committed = read_at_the_store(&with);
    all_asks(&views, &next);
    assert_eq!(read_at_the_store(&with), committed);
    assert_eq!(views.builds(Derived::Counts), 2);
    assert_eq!(views.builds(Derived::Network), 1);
    assert_eq!(views.builds(Derived::Centrality), 1);
    each_answers_as_of_its_own_commit(&views, &next);
}

fn two_callers_asking_at_once_on_one_view_make_one_build(backend: Backend) {
    let (design, views) = filled_with_views(backend, definitions());
    let view = design.view();
    let callers = 8;
    let start = Barrier::new(callers);
    let answers: Vec<_> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..callers)
            .map(|_| {
                s.spawn(|| {
                    let view = view.clone();
                    start.wait();
                    let measure = views.centrality(&view).unwrap();
                    let count = views.count(&view, Count::Links("DEPENDS_ON")).unwrap();
                    (measure, count)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(views.builds(Derived::Centrality), 1);
    assert_eq!(views.builds(Derived::Network), 1);
    assert_eq!(views.builds(Derived::Counts), 1);
    for (measure, count) in &answers {
        assert!(
            Arc::ptr_eq(measure, &answers[0].0),
            "every caller has the one build"
        );
        assert_eq!(*count, 99);
    }
}

fn a_result_made_to_fail_fails_the_ask_by_name_fails_no_write_and_is_right_on_the_next_ask(
    backend: Backend,
) {
    let (design, views) = filled_with_views(backend, definitions());
    let view = design.view();

    // Stopped: each build ends at its first read, fails the ask by name, and fills nothing.
    let stop = StopSignal::new();
    stop.raise();
    let stopped = view.with_stop(stop);
    let failed = |result: Derived| ViewsError::NotBuilt {
        result,
        failure: GraphError::Stopped,
    };
    assert_eq!(
        views.network(&stopped).unwrap_err(),
        failed(Derived::Network)
    );
    assert_eq!(
        views.centrality(&stopped).unwrap_err(),
        failed(Derived::Centrality)
    );
    assert_eq!(
        views
            .count(&stopped, Count::Links("DEPENDS_ON"))
            .unwrap_err(),
        failed(Derived::Counts)
    );
    assert_eq!(
        views.centrality(&stopped).unwrap_err().to_string(),
        "the centrality measure could not be built from the view: stopped"
    );
    for result in [Derived::Counts, Derived::Network, Derived::Centrality] {
        assert_eq!(views.builds(result), 0, "{result} filled nothing");
    }

    // A count of a type the schema does not know fails by name, and holds nothing.
    let unknown = views
        .count(&view, Count::Records("NoSuchType"))
        .unwrap_err();
    assert_eq!(
        unknown.to_string(),
        "the counts could not be built from the view: Unknown node type: NoSuchType"
    );

    // The failures fail no write: the commit after them stands, with no consumer failing.
    let mut b = batch(&design);
    b.put_record("Requirement", "req:new", req("New"), Expect::New)
        .unwrap();
    b.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:new",
        "Requirement",
        "req:000",
        Properties::new(),
    )
    .unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.committed && receipt.consumer_failures.is_empty());

    // The next ask builds, on the view that failed and on the one after the commit, and each is right.
    each_answers_as_of_its_own_commit(&views, &view);
    each_answers_as_of_its_own_commit(&views, &design.view());
    assert_eq!(views.network(&view).unwrap().len(), 200);
    assert_eq!(views.network(&design.view()).unwrap().len(), 201);
}

fn a_centrality_build_that_reads_nothing_still_ends_when_its_view_is_stopped(backend: Backend) {
    // Choice V5, settled by the owner on 2026-12-07: the network is already held, so the centrality build reads
    // nothing at the store and could only see the stop signal by asking the view between sources.
    let (design, views) = filled_with_views(backend, definitions());
    let view = design.view();
    assert_eq!(views.network(&view).unwrap().len(), 200);
    assert!(!view.is_stopped(), "no signal is put around the view");

    let stop = StopSignal::new();
    let stopped = view.with_stop(stop.clone());
    assert!(!stopped.is_stopped(), "a signal not yet raised");
    stop.raise();
    assert!(stopped.is_stopped());
    assert!(
        !view.is_stopped(),
        "the view without the signal is not stopped"
    );

    assert_eq!(
        views.centrality(&stopped).unwrap_err(),
        ViewsError::NotBuilt {
            result: Derived::Centrality,
            failure: GraphError::Stopped,
        }
    );
    assert_eq!(
        views.builds(Derived::Centrality),
        0,
        "a stopped build fills nothing"
    );
    assert_eq!(
        views.builds(Derived::Network),
        1,
        "the network was read once, before"
    );

    // The next ask, not stopped, builds the measure from the network already held.
    assert_eq!(views.centrality(&view).unwrap().scores().len(), 200);
    assert_eq!(views.builds(Derived::Centrality), 1);
    assert_eq!(views.builds(Derived::Network), 1);
}

fn when_moving_a_result_forward_fails_the_write_stands_and_every_result_is_built_again_right(
    backend: Backend,
) {
    // The withdrawn set's definition names a link type the schema does not know, so moving it forward fails on the
    // first decision written. Every other result was held; the state is dropped whole, and each is built again.
    let broken = Definitions {
        withdrawn: Withdrawn {
            link_type: "NO_SUCH_LINK".into(),
            ..definitions().withdrawn
        },
        ..definitions()
    };
    let (design, views) = filled_with_views(backend, broken);
    let view = design.view();
    assert!(!views.is_withdrawn(&view, "req:000").unwrap());
    all_asks(&views, &view);

    let mut b = batch(&design);
    b.put_record("Decision", "dec:1", decision("proposed"), Expect::New)
        .unwrap();
    b.put_link(
        "GOVERNED_BY",
        "Requirement",
        "req:000",
        "Decision",
        "dec:1",
        Properties::new(),
    )
    .unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.committed);
    assert_eq!(receipt.consumer_failures.len(), 1);
    assert_eq!(
        receipt.consumer_failures[0].failure,
        "the withdrawn set could not be moved forward: Unknown edge type: NO_SUCH_LINK"
    );

    let now = design.view();
    assert!(now.record("Decision", "dec:1").unwrap().is_some());
    each_answers_as_of_its_own_commit(&views, &now);
    assert_eq!(
        views.builds(Derived::Network),
        2,
        "built again on the next ask"
    );
    assert_eq!(views.builds(Derived::Centrality), 2);
    assert_eq!(views.network(&now).unwrap().len(), 201);
}

/// A hand-made design whose design network is worked out by hand from reflow2 0.105.0's `structure.rs`: which
/// records and links count, and which do not.
fn the_hand_made_design(design: &Design, reversed: bool) {
    let records: [(&str, &str, Properties); 11] = [
        ("Capability", "cap:a", cap("A")),
        ("Capability", "cap:b", cap("B")),
        ("Component", "cmp:c", component("C")),
        ("Requirement", "req:d", req("D")),
        ("Requirement", "req:e", req("E")),
        ("Decision", "dec:f", decision("accepted")),
        ("Requirement", "req:g", req("G")),
        ("Contributor", "ctb:someone", props(&[("name", "Someone")])),
        ("Project", "prj:p", props(&[("name", "P")])),
        ("DesignEpoch", "epoch:x", props(&[("name", "X")])),
        ("Decision", "decision:ack:gap-1", decision("accepted")),
    ];
    let links: [(&str, &str, &str); 17] = [
        // The square cap:a - req:d - cap:b - cmp:c, and the tail req:d - req:e - dec:f.
        ("SATISFIES", "cap:a", "req:d"),
        ("SATISFIES", "cap:b", "req:d"),
        ("ALLOCATED_TO", "cap:a", "cmp:c"),
        ("ALLOCATED_TO", "cap:b", "cmp:c"),
        ("DEPENDS_ON", "req:d", "req:e"),
        // A link and its reverse are one link; two links between the same records are one.
        ("DEPENDS_ON", "req:e", "req:d"),
        ("GOVERNED_BY", "req:e", "dec:f"),
        ("DEPENDS_ON", "req:e", "dec:f"),
        // A link from a record to itself is dropped.
        ("SATISFIES", "cap:a", "cap:a"),
        // CONTAINS does not couple, and a project is left out.
        ("CONTAINS", "prj:p", "cap:a"),
        ("CONTAINS", "prj:p", "req:g"),
        // A coupling link from a record of a type left out does not count.
        ("DEPENDS_ON", "epoch:x", "req:g"),
        // Nor one to a review record, which would join req:g to cmp:c.
        ("GOVERNED_BY", "req:g", "decision:ack:gap-1"),
        ("GOVERNED_BY", "cmp:c", "decision:ack:gap-1"),
        // Authorship and a line of reasoning do not couple: the contributor is a record of the network, alone.
        ("AUTHORED_BY", "cmp:c", "ctb:someone"),
        ("CAUSES", "dec:f", "req:g"),
        ("OBSOLETES", "dec:f", "req:g"),
    ];
    let mut order: Vec<usize> = (0..records.len()).collect();
    if reversed {
        order.reverse();
    }
    for i in order {
        // One batch per record, in the order given, so the store sees them made in that order.
        let (t, id, p) = &records[i];
        let mut b = batch(design);
        b.put_record(t, id, p.clone(), Expect::New).unwrap();
        b.commit().unwrap();
    }
    let mut b = batch(design);
    let mut ordered: Vec<_> = links.iter().collect();
    if reversed {
        ordered.reverse();
    }
    for (t, from, to) in ordered {
        let (ft, tt) = (type_of(&b, from), type_of(&b, to));
        b.put_link(t, &ft, from, &tt, to, Properties::new())
            .unwrap();
    }
    b.commit().unwrap();
}

fn the_network_and_the_centrality_equal_reflow2s_on_a_hand_made_design(backend: Backend) {
    let design = backend.design();
    let views = Views::register(&design, definitions()).unwrap();
    the_hand_made_design(&design, false);
    let view = design.view();
    let network = views.network(&view).unwrap();
    let ids = [
        "cap:a",
        "cap:b",
        "cmp:c",
        "ctb:someone",
        "dec:f",
        "req:d",
        "req:e",
        "req:g",
    ];
    assert_eq!(network.ids(), ids);
    let types: Vec<_> = (0..network.len()).map(|i| network.record_type(i)).collect();
    assert_eq!(
        types,
        [
            "Capability",
            "Capability",
            "Component",
            "Contributor",
            "Decision",
            "Requirement",
            "Requirement",
            "Requirement"
        ]
    );
    // cap:a-cmp:c, cap:a-req:d, cap:b-cmp:c, cap:b-req:d, dec:f-req:e, req:d-req:e.
    assert_eq!(
        network.links().collect::<Vec<_>>(),
        [(0, 2), (0, 5), (1, 2), (1, 5), (4, 6), (5, 6)]
    );
    assert_eq!(network.neighbours(5), [0, 1, 6]);

    // Worked out by hand: of the unordered pairs of the six joined records, req:d lies between a-b (one of two
    // shortest paths), a-e, a-f, b-e, b-f, c-e and c-f, so 6.5 pairs; req:e between a-f, b-f, c-f and d-f, so 4;
    // cap:a and cap:b each between half of c-d, c-e and c-f, so 1.5; cmp:c half of a-b. reflow2 sums both orders
    // of each pair and normalizes over the 8 records by (8-1)(8-2) = 42, multiplying by 1/42 as it does.
    let measure = views.centrality(&view).unwrap();
    let scale = 1.0 / (7.0 * 6.0);
    let by_hand = [
        ("cap:a", 3.0),
        ("cap:b", 3.0),
        ("cmp:c", 1.0),
        ("ctb:someone", 0.0),
        ("dec:f", 0.0),
        ("req:d", 13.0),
        ("req:e", 8.0),
        ("req:g", 0.0),
    ];
    for (id, both_orders) in by_hand {
        assert_eq!(
            measure.of(id),
            Some(both_orders * scale),
            "{id}, to the last bit"
        );
        assert!((measure.of(id).unwrap() - both_orders / 42.0).abs() < 1e-15);
    }
    // The same numbers as a line-for-line run of reflow2's `betweenness_centrality(&graph, false, true)` gives,
    // and as NetworkX's normalized betweenness gives, on this network.
    assert_eq!(measure.of("req:d"), Some(0.30952380952380953));
    assert_eq!(measure.of("req:e"), Some(0.19047619047619047));
    assert_eq!(measure.of("cap:a"), Some(0.07142857142857142));
    assert_eq!(measure.of("cmp:c"), Some(0.023809523809523808));
    assert_eq!(
        measure.of("prj:p"),
        None,
        "a project is not a record of the network"
    );
    assert_eq!(
        measure.of("decision:ack:gap-1"),
        None,
        "nor is a review record"
    );
}

fn the_networks_records_and_the_centrality_come_out_the_same_whatever_order_they_were_written_in(
    backend: Backend,
) {
    let built: Vec<_> = [false, true]
        .into_iter()
        .map(|reversed| {
            let design = backend.design();
            let views = Views::register(&design, definitions()).unwrap();
            the_hand_made_design(&design, reversed);
            let view = design.view();
            (
                views.network(&view).unwrap(),
                views.centrality(&view).unwrap(),
            )
        })
        .collect();
    let (network, measure) = &built[0];
    assert!(network.ids().is_sorted());
    assert_eq!(network, &built[1].0);
    assert_eq!(measure.scores(), built[1].1.scores(), "to the last bit");
}

on_both_backends!(
    two_views_held_at_once_each_answer_the_counts_the_network_and_the_centrality_as_of_their_own_commit,
    a_design_opened_and_never_asked_scans_nothing_and_one_asked_twice_scans_at_most_once,
    two_callers_asking_at_once_on_one_view_make_one_build,
    a_result_made_to_fail_fails_the_ask_by_name_fails_no_write_and_is_right_on_the_next_ask,
    a_centrality_build_that_reads_nothing_still_ends_when_its_view_is_stopped,
    when_moving_a_result_forward_fails_the_write_stands_and_every_result_is_built_again_right,
    the_network_and_the_centrality_equal_reflow2s_on_a_hand_made_design,
    the_networks_records_and_the_centrality_come_out_the_same_whatever_order_they_were_written_in,
);

/// The module rule for `views` (the module list: `views` may use only `graph`; interface 14, section 8): no source
/// file of the crate names another module's path, and its manifest depends on no module but `graph`. Its tests
/// alone may name `schema`, and only as `schema::the_schema()`, to open a design (the module list's tests-only
/// line, added 2026-12-15): the manifest carries `schema` for the tests and nowhere else, so the compiler refuses
/// the name in the crate's own code.
#[test]
fn the_sources_of_views_name_no_module_but_graph() {
    const OTHERS: [&str; 11] = [
        "store", "schema", "search", "kinds", "checks", "exchange", "hub", "skills", "tools",
        "callpath", "host",
    ];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for folder in ["src", "tests", "tests/common"] {
        for entry in std::fs::read_dir(root.join(folder)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
    }
    assert!(
        files.len() >= 8,
        "the crate's sources were found: {files:?}"
    );
    let mut named = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        for (n, whole_line) in text.lines().enumerate() {
            // The one use of `schema` the tests are allowed; any other path into it is still named below.
            let line = &whole_line.replace("schema::the_schema()", "");
            for module in OTHERS {
                let bytes = line.as_bytes();
                for (at, _) in line.match_indices(module) {
                    let before = at.checked_sub(1).map(|i| bytes[i]);
                    let starts_a_word =
                        before.is_none_or(|b| !(b.is_ascii_alphanumeric() || b == b'_'));
                    let rest = &line[at + module.len()..];
                    let a_path = rest.starts_with("::");
                    let a_use = line.trim_start().starts_with("use ")
                        && (rest.starts_with(';')
                            || rest.starts_with(" as ")
                            || rest.starts_with(','))
                        || line.trim_start().starts_with("extern crate ");
                    if starts_a_word && (a_path || a_use) {
                        named.push(format!("{}:{}: {line}", file.display(), n + 1));
                    }
                }
            }
        }
    }
    assert!(
        named.is_empty(),
        "`views` names another module:\n{}",
        named.join("\n")
    );

    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let mut in_dependencies = false;
    let mut for_tests = false;
    let mut depends_on = Vec::new();
    let mut tests_depend_on = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_dependencies = line.ends_with("dependencies]");
            for_tests = line.ends_with("dev-dependencies]");
            continue;
        }
        if in_dependencies && !line.is_empty() && !line.starts_with('#') {
            let name = line.split(['=', '.']).next().unwrap().trim().to_string();
            if for_tests {
                tests_depend_on.push(name);
            } else {
                depends_on.push(name);
            }
        }
    }
    assert_eq!(depends_on, ["graph"]);
    // The modules `views` and its tests use are unchanged: `graph`, and `schema` for the tests alone. `graph`
    // stands under `[dev-dependencies]` a second time only to turn on its `stand-in` feature for the tests (the
    // stand-in reader the unit tests build and move a result against; added 2026-12-16), which names no module
    // `views` does not already use.
    assert_eq!(tests_depend_on, ["schema", "graph"]);
}
