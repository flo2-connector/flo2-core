//! The checks of interface 15 (`docs/interfaces/15-text-search.md`), section 8, that are `search`'s own, and the
//! ask "records that read like this text" (detailed design 5, choice T5). Each runs on the
//! stand-ins `graph` and `views` ship (`<check>::in_memory`), and on `graph`'s open design over RocksDB
//! (`<check>::on_rocksdb`) with `search`'s `rocksdb` feature.

mod common;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use common::{
    Backend, Fixture, LONG, OpenGate, batch, ids, on_both_backends, req, wait_until, write_req,
};
use graph::{ReadCounter, ReadKind};
use search::BatchRecord;
use views::Results as _;
use views::stand_in::StandInResults;

/// Interface 15, section 8: "A search reads a hit's linked records without a link scan of its own (read counter)".
/// Every link read a search makes is one `views`' neighbours makes for its hits, along the link types handed in;
/// a link of another type is not read along; and a hit carries at most 8.
fn a_hit_reads_its_linked_records_from_views_with_no_link_read_of_its_own(backend: Backend) {
    let fixture = Fixture::new(backend, "linked");
    let open = fixture.make();
    let mut b = batch(&open.design);
    b.put_record("Requirement", "req:pump", req("Pump", "The pump starts."));
    b.put_record(
        "Requirement",
        "req:pipe",
        req("Pipe", "The pipe holds water."),
    );
    for i in 0..10 {
        let id = format!("req:part-{i}");
        b.put_record("Requirement", &id, req("Part", "A part."));
        b.put_link("DEPENDS_ON", "req:pump", &id);
    }
    b.put_link("CONTRADICTS", "req:pipe", "req:pump");
    b.put_link("SATISFIES", "req:pipe", "req:pump");
    b.commit();
    open.search
        .search(&*open.design.view(), "pump", None, 10, None)
        .unwrap();

    let counter = ReadCounter::new();
    let view = open.design.counted(counter.clone());
    let found = open
        .search
        .search(&*view, "pump pipe", None, 10, None)
        .unwrap();
    assert_eq!(ids(&found), ["req:pump", "req:pipe"]);

    let theirs = ReadCounter::new();
    let counted = open.design.counted(theirs.clone());
    let (definitions, results) = (common::definitions(), StandInResults::new());
    for hit in &found.hits {
        let mut expected = results
            .neighbours(&*counted, &hit.id, Some(&definitions.linked_types))
            .unwrap();
        expected.truncate(8);
        assert_eq!(hit.linked, expected);
    }
    for kind in [
        ReadKind::LinksOut,
        ReadKind::LinksIn,
        ReadKind::Link,
        ReadKind::LinksOfType,
    ] {
        assert_eq!(
            counter.get(kind),
            theirs.get(kind),
            "{kind:?}: no link read of the search's own"
        );
    }
    let pump = &found.hits[0].linked;
    assert_eq!(pump.len(), 8, "at most 8");
    assert_eq!(pump[0].link_type(), "DEPENDS_ON");
    assert!(
        pump.iter().all(|n| n.direction == views::Direction::Out),
        "outgoing first"
    );
    let pipe: Vec<(&str, &str)> = found.hits[1]
        .linked
        .iter()
        .map(|n| (n.link_type(), n.other()))
        .collect();
    assert_eq!(
        pipe,
        [("CONTRADICTS", "req:pump")],
        "SATISFIES is not one of the link types handed in"
    );
}

/// Interface 15, section 8: "A write does not wait for the index: writes are committed while the index is stopped
/// with its writer open, and the next search waits for it and finds what was written." The index is stopped at a
/// gate, so no clock decides the check: a busy machine only makes it take longer.
fn a_write_does_not_wait_for_a_stopped_index_and_the_next_search_finds_it(backend: Backend) {
    let fixture = Fixture::new(backend, "stopped");
    let open = fixture.make();
    write_req(&open.design, "req:warm", "Warm", "Warm up.");
    open.search
        .search(&*open.design.view(), "warm", None, 10, None)
        .unwrap();
    open.search.wait_confirmed().unwrap();

    std::thread::scope(|scope| {
        let (design, search) = (&open.design, &open.search);
        search.gate(true);
        let _opened_again = OpenGate(search);
        // The first write rings the worker, which opens its writer and stops at the gate, under its lock.
        write_req(design, "req:stopped-0", "Stopped", "Written stopped0.");
        wait_until("the worker stopped at the gate", || {
            search.at_the_gate() == 1
        });

        let (done, written) = mpsc::channel();
        scope.spawn(move || {
            for i in 1..5 {
                write_req(
                    design,
                    &format!("req:stopped-{i}"),
                    "Stopped",
                    &format!("Written stopped{i}."),
                );
            }
            let _ = done.send(());
        });
        assert!(
            written.recv_timeout(LONG).is_ok(),
            "a write waited for the index, which is stopped at its gate"
        );
        assert_eq!(
            search.at_the_gate(),
            1,
            "the index was stopped all the while the four were written"
        );

        let (answered, answer) = mpsc::channel();
        scope.spawn(move || {
            let found = search
                .search(&*design.view(), "stopped4", None, 10, None)
                .unwrap();
            let _ = answered.send(ids(&found));
        });
        // An answer now would be one made without the lists the stopped worker holds. Waiting here can only let
        // a wrong answer arrive; it cannot fail a right one.
        assert!(
            matches!(
                answer.recv_timeout(Duration::from_millis(300)),
                Err(RecvTimeoutError::Timeout)
            ),
            "the search answered while the index was stopped: it did not wait for the lists being taken in"
        );
        search.gate(false);
        let found = answer
            .recv_timeout(LONG)
            .expect("the search answered once the index went on");
        assert_eq!(found, ["req:stopped-4"]);
    });
}

/// Interface 15, section 3: hits in order of score, each with its record as the view holds it; a hit the view
/// does not hold is `stale`; a type given narrows the hits; how many documents were searched.
fn a_search_answers_hits_by_score_each_with_its_record_and_says_how_many_it_searched(
    backend: Backend,
) {
    let fixture = Fixture::new(backend, "hits");
    let open = fixture.make();
    write_req(
        &open.design,
        "req:one",
        "Solar panel",
        "The solar panel faces south.",
    );
    write_req(&open.design, "req:two", "Panel", "The panel is mounted.");
    let mut b = batch(&open.design);
    b.put_record(
        "Decision",
        "dec:one",
        common::props(&[
            ("name", "Solar"),
            ("decision", "Solar is used."),
            ("status", "proposed"),
        ]),
    );
    b.commit();
    let before = open.design.view();

    let found = open
        .search
        .search(&*before, "solar panel", None, 10, None)
        .unwrap();
    assert_eq!(
        ids(&found)[0],
        "req:one",
        "the one record holding both words comes first"
    );
    assert_eq!(ids(&found).into_iter().collect::<BTreeSet<_>>().len(), 3);
    assert!(found.hits.windows(2).all(|w| w[0].score >= w[1].score));
    assert_eq!(found.hits[0].record_type, "Requirement");
    assert_eq!(
        found.hits[0].record,
        before.record("Requirement", "req:one").unwrap().unwrap()
    );
    assert_eq!((found.limit, found.searched), (10, 3));
    let narrowed = open
        .search
        .search(&*before, "solar panel", Some("Decision"), 10, None)
        .unwrap();
    assert_eq!(ids(&narrowed), ["dec:one"]);
    let limited = open
        .search
        .search(&*before, "solar panel", None, 1, None)
        .unwrap();
    assert_eq!(
        (ids(&limited), limited.limit),
        (vec!["req:one".to_string()], 1)
    );
    assert!(
        open.search
            .search(&*before, "?!", None, 10, None)
            .unwrap()
            .hits
            .is_empty()
    );

    let mut b = batch(&open.design);
    b.delete_record("Requirement", "req:two");
    b.commit();
    open.search
        .search(&*open.design.view(), "panel", None, 10, None)
        .unwrap();
    let on_the_older_view = open
        .search
        .search(&*before, "mounted", None, 10, None)
        .unwrap();
    assert!(on_the_older_view.hits.is_empty());
    let after = open.design.view();
    write_req(&open.design, "req:three", "Mounted", "Mounted later.");
    open.search.wait_confirmed().unwrap();
    let ahead = open
        .search
        .search(&*after, "mounted", None, 10, None)
        .unwrap();
    assert_eq!(
        (ahead.hits.len(), ahead.stale.clone()),
        (0, vec!["req:three".to_string()]),
        "the index is ahead of the view"
    );
}

/// Choice T5: the batch's own records are scored as they would be once committed. reflow2 0.105.0 committed them
/// into the index before the near-match check searched; the same records committed in a second design give the
/// scores to match. A record the batch changes stands in for its committed document.
fn a_batchs_own_records_score_as_they_would_once_committed(backend: Backend) {
    let committed: [(&str, &str, &str); 4] = [
        (
            "req:a",
            "Water tank",
            "The water tank holds two days of water.",
        ),
        ("req:b", "Water pump", "The pump moves water from the tank."),
        ("req:c", "Filter", "The filter cleans the water."),
        ("req:d", "Roof", "The roof sheds rain."),
    ];
    let in_the_batch: [(&str, &str, &str); 3] = [
        (
            "req:e",
            "Rain tank",
            "The rain tank collects water from the roof.",
        ),
        (
            "req:f",
            "Overflow",
            "The overflow takes water away from the tank.",
        ),
        (
            "req:c",
            "Filter",
            "The filter cleans rain water and tank water.",
        ),
    ];
    let text = "a tank that holds rain water";

    // reflow2's way: the batch's records committed too.
    let fixture = Fixture::new(backend, "near-committed");
    let theirs = fixture.make();
    let mut b = batch(&theirs.design);
    for (id, name, statement) in committed {
        b.put_record("Requirement", id, req(name, statement));
    }
    b.commit();
    theirs
        .search
        .search(&*theirs.design.view(), "water", None, 10, None)
        .unwrap();
    let mut b = batch(&theirs.design);
    for (id, name, statement) in in_the_batch {
        b.put_record("Requirement", id, req(name, statement));
    }
    b.commit();
    let expected = theirs
        .search
        .read_alike(&*theirs.design.view(), text, 12, &[])
        .unwrap()
        .alike;

    // Here: the batch open, its records handed in.
    let fixture = Fixture::new(backend, "near-batch");
    let ours = fixture.make();
    let mut b = batch(&ours.design);
    for (id, name, statement) in committed {
        b.put_record("Requirement", id, req(name, statement));
    }
    b.commit();
    ours.search
        .search(&*ours.design.view(), "water", None, 10, None)
        .unwrap();
    let mut b = batch(&ours.design);
    let mut records = Vec::new();
    for (id, name, statement) in in_the_batch {
        b.put_record("Requirement", id, req(name, statement));
        records.push(BatchRecord {
            record_type: "Requirement".into(),
            id: id.into(),
            values: vec![name.into(), statement.into()],
        });
    }
    let got = ours
        .search
        .read_alike(b.reader(), text, 12, &records)
        .unwrap()
        .alike;
    drop(b);

    let named =
        |alike: &[search::Alike]| -> Vec<String> { alike.iter().map(|a| a.id.clone()).collect() };
    assert_eq!(named(&got), named(&expected));
    for (g, e) in got.iter().zip(&expected) {
        assert!(
            (g.score - e.score).abs() <= 1e-4 * e.score.abs().max(1.0),
            "{}: {} against {}",
            g.id,
            g.score,
            e.score
        );
    }
    let from_batch: BTreeSet<&str> = got
        .iter()
        .filter(|a| a.from_batch)
        .map(|a| a.id.as_str())
        .collect();
    assert_eq!(from_batch, BTreeSet::from(["req:c", "req:e", "req:f"]));
    assert_eq!(
        got.iter().filter(|a| a.id == "req:c").count(),
        1,
        "the batch's req:c stands in for the committed one"
    );
}

/// Interface 15, section 6: among equal scores, hits are in order of record id, then type, so a limit keeps the same
/// ones on every index of a design. The same five records are written into two designs, one commit each, in opposite
/// orders; both give the one order, whole and cut short.
fn hits_of_equal_score_come_in_the_same_order_however_the_index_was_built(backend: Backend) {
    // The words of all five are alike, and so is how many there are, so the scores are.
    let expected = [
        ("a", "Decision"),
        ("a", "Requirement"),
        ("b", "Requirement"),
        ("c", "Decision"),
        ("d", "Requirement"),
    ];
    for (name, backwards) in [("ties", false), ("ties-backwards", true)] {
        let fixture = Fixture::new(backend, name);
        let open = fixture.make();
        let mut written = [3, 0, 4, 2, 1];
        if backwards {
            written.reverse();
        }
        for at in written {
            let (id, record_type) = expected[at];
            let mut b = batch(&open.design);
            let words = match record_type {
                "Decision" => common::props(&[
                    ("name", "Sluice"),
                    ("decision", "The sluice opens."),
                    ("status", "proposed"),
                ]),
                _ => req("Sluice", "The sluice opens."),
            };
            b.put_record(record_type, id, words);
            b.commit();
            open.search.wait_confirmed().unwrap();
        }
        for limit in [10, 2] {
            let found = open
                .search
                .search(&*open.design.view(), "sluice", None, limit, None)
                .unwrap();
            let score = found.hits[0].score;
            assert!(
                found.hits.iter().all(|h| h.score == score),
                "{name}: the scores are equal: {:?}",
                found.hits.iter().map(|h| h.score).collect::<Vec<_>>()
            );
            let order: Vec<(&str, &str)> = found
                .hits
                .iter()
                .map(|h| (h.id.as_str(), h.record_type.as_str()))
                .collect();
            assert_eq!(order, expected[..limit.min(5)], "{name}, limit {limit}");
        }
    }
}

on_both_backends!(
    a_hit_reads_its_linked_records_from_views_with_no_link_read_of_its_own,
    a_write_does_not_wait_for_a_stopped_index_and_the_next_search_finds_it,
    a_search_answers_hits_by_score_each_with_its_record_and_says_how_many_it_searched,
    a_batchs_own_records_score_as_they_would_once_committed,
    hits_of_equal_score_come_in_the_same_order_however_the_index_was_built,
);

/// Interface 15, section 8, and detailed design 5, section 8: "The sources of `search` name `graph` and `views`
/// and no other module (read from the crate)". Its manifest depends on no other module, and no source file names
/// one as a path, or reads a link itself. Its tests alone may name `schema`, and only as `schema::the_schema()`, to
/// open a design (the module list's tests-only line, added 2026-12-15): the manifest carries `schema` for the tests
/// and nowhere else, so the compiler refuses the name in the crate's own code.
#[test]
fn the_sources_of_search_name_graph_and_views_and_no_other_module() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let others = [
        "store", "schema", "kinds", "checks", "exchange", "hub", "skills", "tools", "callpath",
        "host",
    ];
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let mut in_dependencies = false;
    let mut for_tests = false;
    let mut modules = BTreeSet::new();
    let mut modules_for_tests = BTreeSet::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_dependencies = line.ends_with("dependencies]");
            for_tests = line.ends_with("dev-dependencies]");
            continue;
        }
        let name = line.split(['=', '.']).next().unwrap_or("").trim();
        if in_dependencies && (others.contains(&name) || ["graph", "views"].contains(&name)) {
            if for_tests {
                modules_for_tests.insert(name.to_string());
            } else {
                modules.insert(name.to_string());
            }
        }
    }
    assert_eq!(
        modules,
        BTreeSet::from(["graph".to_string(), "views".to_string()])
    );
    // The modules `search` and its tests use are unchanged: `graph` and `views`, and `schema` for the tests alone.
    // `graph` and `views` stand under `[dev-dependencies]` a second time only to turn on each one's `stand-in`
    // feature for the tests (the stand-ins the unit tests read through; added 2026-12-16), which names no module
    // `search` does not already use.
    assert_eq!(
        modules_for_tests,
        BTreeSet::from([
            "graph".to_string(),
            "schema".to_string(),
            "views".to_string()
        ])
    );

    let mut breaches = Vec::new();
    let mut files = 0;
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        let source = std::fs::read_to_string(&path).unwrap();
        files += 1;
        for (n, line) in source.lines().enumerate() {
            // The one use of `schema` the tests are allowed; any other path into it is still a breach.
            let code = line
                .split("//")
                .next()
                .unwrap_or("")
                .replace("schema::the_schema()", "");
            let code = code.as_str();
            for other in others {
                let named = code.match_indices(&format!("{other}::")).any(|(at, _)| {
                    at == 0
                        || !code[..at]
                            .ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == ':')
                });
                if named || code.trim_start().starts_with(&format!("use {other}")) {
                    breaches.push(format!("{}:{}: names `{other}`", path.display(), n + 1));
                }
            }
            if code.contains(".links_out(") || code.contains(".links_in(") {
                breaches.push(format!("{}:{}: reads links itself", path.display(), n + 1));
            }
        }
    }
    assert!(files >= 6, "the crate's sources were read");
    assert!(breaches.is_empty(), "{}", breaches.join("\n"));
}
