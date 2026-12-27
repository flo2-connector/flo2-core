//! The stand-in batch `graph` ships (`graph::stand_in::StandInBatch`) and the real one are held to one behaviour here:
//! the same writes, one after another, are given to both through [`Writer`], and after each the answer or the refusal,
//! everything held and every time are the same; so are the receipt of each commit, the list of changes in its order, and
//! the view after it. `kinds` is tested on the stand-in, so what differs here would be wrong there. What the stand-in
//! says it does not do (`src/stand_in/batch.rs`) is not compared. An import's batch is held the same way, through
//! [`ImportWriter`]: `exchange` is tested on the stand-in's.
#![cfg(feature = "stand-in")]

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{Backend, all, cap, on_both_backends, req};
use graph::stand_in::{StandInDesign, StandInReader};
use graph::{
    Clock, Established, Expect, Fields, GraphError, ImportWriter, ImportedTimes, Link, Mark,
    Reader, Receipt, Record, Rule, RunsRules, Scope, Stream, TellsFollowers, Value, Writer,
    WriterFacts, Written, format_stamp_time, props,
};

const WAIT: Duration = Duration::from_millis(20);

struct Numbers(u64);

impl Numbers {
    fn below(&mut self, most: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % most
    }
}

fn stand_in() -> StandInDesign {
    let nothing = StandInReader::new().with_schema(schema::the_schema());
    StandInDesign::new("0123456789abcdef", nothing)
}

fn by(who: &str) -> WriterFacts {
    WriterFacts {
        writes_for: Some(who.to_string()),
        established: Established::CallerSaid,
        acting_agent: None,
    }
}

/// A rule at every point: some writes refused, one by what the batch holds, one by who writes and one for the link a
/// property is paired with; a write added after others, which is itself refused at times; one that reads what the design held before; and two that read.
fn rules() -> Vec<Rule> {
    let refused = |words: &str| Err(GraphError::refused(words));
    vec![
        Rule::before_record_put("no nines", Scope::of("Requirement"), move |_, put| {
            match (put.record.id.as_str(), put.facts.writes_for.as_deref()) {
                ("req:9", _) => refused("nine is refused"),
                ("req:8", Some("who:b")) => refused("eight is not b's"),
                _ => Ok(()),
            }
        }),
        Rule::before_link_put("not to one", Scope::EveryType, move |b, put| {
            let taken = b.record("Capability", "req:1")?.is_some();
            match put.to.id.as_str() {
                "req:1" if taken => refused("one is taken"),
                // A link kept in step with a property, which no caller put, is asked about too.
                "fact:3" if put.from.id == "req:2" => refused("three is not of two"),
                _ => Ok(()),
            }
        }),
        Rule::before_record_delete("keep two", Scope::of("Requirement"), move |b, record| {
            let was_there = b.before_writes().record("Requirement", "req:2")?.is_some();
            match record.id.as_str() {
                "req:2" if was_there => refused("two stays"),
                _ => Ok(()),
            }
        }),
        Rule::before_link_delete(
            "keep three",
            Scope::EveryType,
            move |_, link, facts| match (link.from.as_str(), facts.writes_for.as_deref()) {
                ("req:3", Some("who:a")) => refused("three stays"),
                _ => Ok(()),
            },
        ),
        Rule::after_write("follows", Scope::of("Capability"), |b, written, _| {
            let Written::RecordPut { record, before } = written else {
                return Ok(Fields::new());
            };
            let to = format!("req:{}", record.id.len());
            let (none, made) = (props! {}, before.is_none());
            b.put_link(
                "SATISFIES",
                "Capability",
                &record.id,
                "Requirement",
                &to,
                none,
            )?;
            Ok(vec![
                ("linked".to_string(), Value::from(to)),
                ("made".to_string(), Value::Bool(made)),
            ])
        }),
        Rule::when_read("how many", Scope::of("Requirement"), |r, record| {
            let n = r.links_in(&record.id, None)?.count();
            Ok(vec![("links in".to_string(), Value::from(n.to_string()))])
        }),
        Rule::when_read("breaks", Scope::of("Requirement"), |r, _| {
            r.records_of_type("NoSuchType").map(|_| Fields::new())
        }),
    ]
}

fn said<T: std::fmt::Debug>(answer: Result<T, GraphError>) -> String {
    format!("{answer:?}")
}

/// One write of `kind`, on whichever writer: what it answers, in words.
fn write(w: &mut dyn Writer, kind: u64, x: &str, y: &str, n: u64) -> String {
    let link = |w: &mut dyn Writer, link_type, properties| {
        said(w.put_link(link_type, "Requirement", x, "Requirement", y, properties))
    };
    let odd = (n % 2) as usize;
    let fact = format!("fact:{}", n % 4);
    let either = Expect::Either;
    match kind {
        0 => said(w.put_record("Requirement", x, req(x), either)),
        1 => said(w.put_record("Requirement", x, req(y), Expect::New)),
        2 => said(w.delete_record("Requirement", x)),
        3 | 24..=26 => link(
            w,
            "DEPENDS_ON",
            props! {"rationale" => ["one", "other"][odd]},
        ),
        4 | 27.. => said(w.delete_link("DEPENDS_ON", x, y)),
        5 | 6 => said(w.put_record("TemporalFact", &fact, props! {"subject_id" => x}, either)),
        7 => {
            let priority = props! {"priority" => ["low", "nonsense"][odd]};
            said(w.change_record("Requirement", x, priority, &[]))
        }
        8 => {
            let gone = [["statement", "concern"][odd].to_string()];
            said(w.change_record("Requirement", x, props! {"extra" => y}, &gone))
        }
        9 | 10 => said(w.put_record("Capability", x, cap([x, y][odd]), either)),
        11 => said(w.delete_record("Capability", x)),
        12 => said(w.delete_link("HAS_TEMPORAL_FACT", x, &fact)),
        13 => {
            let (from, to) = (("Requirement", x), ("TemporalFact", fact.as_str()));
            said(w.put_link("HAS_TEMPORAL_FACT", from.0, from.1, to.0, to.1, props! {}))
        }
        14 => link(w, "NO_SUCH_TYPE", props! {}),
        15 => said(w.put_record("Requirement", x, props! {"name" => y}, either)),
        16 => {
            let given = props! {"target_id" => x, "dimension" => "cost", "score" => 1};
            said(w.put_record(
                "DimensionAssessment",
                &format!("dim:{}", n % 3),
                given,
                either,
            ))
        }
        17 => {
            let given = props! {"name" => y, "asked_of" => x};
            said(w.put_record("Question", "q:1", given, either))
        }
        18 | 19 => said(w.mark_answered(["Requirement", "Capability"][odd], x)),
        20 => said(w.change_record("Requirement", x, props! {"name" => y}, &[])),
        21 => said(w.put_record("Requirement", "bad\0id", req("x"), either)),
        22 => said(w.put_record("Requirement", x, props! {"server_created_at" => y}, either)),
        _ => link(w, "DECOMPOSES", props! {"coverage" => 1}),
    }
}

/// Everything a reader answers, in words: each record with its times, its content hash and its reading in full, and the
/// links at it both ways in the order given.
fn held(r: &dyn Reader) -> Vec<String> {
    let mut out = Vec::new();
    for t in [
        "Requirement",
        "Capability",
        "TemporalFact",
        "DimensionAssessment",
        "Question",
    ] {
        out.push(format!("{t}: {}", r.count_records(Some(t)).unwrap()));
        for record in all(r.records_of_type(t)) {
            let id = &record.id;
            out.push(format!("{record:?} {:?}", r.stamps(t, id).unwrap()));
            out.push(format!("{:?}", r.content_hash(t, id).unwrap()));
            out.push(format!("{:?}", r.reading(t, id).unwrap()));
            out.push(format!("out {:?}", all(r.links_out(id, None))));
            out.push(format!("in {:?}", all(r.links_in(id, None))));
            out.push(format!("{:?}", r.record_by_id(id).unwrap()));
        }
    }
    out
}

fn receipt(r: &Receipt) -> String {
    format!("{r:?}")
}

fn the_same_writes_answer_the_same_and_leave_the_same_on_both(backend: Backend) {
    let (mut refused, mut writes, mut commits, mut gone_back, mut times_apart) = (0, 0, 0, 0, 0);
    let mut runs = [0; 7];
    // Fewer seeds on the disk, where each commit waits for it.
    let seeds = if backend == Backend::Memory { 20 } else { 3 };
    for seed in 1..=seeds {
        let (real, stand_in) = (backend.design(), stand_in());
        // One clock for both, which goes back as well as on: the older two times follow it and the newer two do not.
        let time = Arc::new(Mutex::new(1_000_000i64));
        let clock: Clock = {
            let time = Arc::clone(&time);
            Arc::new(move || format_stamp_time(*time.lock().unwrap(), 5))
        };
        real.set_clock(Arc::clone(&clock));
        stand_in.set_clock(clock);
        for (a, b) in rules().into_iter().zip(rules()) {
            RunsRules::register_rule(&*real, a).unwrap();
            stand_in.register_rule(b).unwrap();
        }
        let mut numbers = Numbers(seed);
        for round in 0..15 {
            let who = by(["who:a", "who:b"][numbers.below(2) as usize]);
            let mut a = real.batch(WAIT, who.clone()).unwrap();
            let mut b = stand_in.batch(WAIT, who).unwrap();
            assert_eq!(a.commit_number(), Reader::commit_number(&b));
            let before = held(a.before_writes());
            let mut marks: Vec<(Mark, Mark)> = Vec::new();
            for step in 0..20 {
                *time.lock().unwrap() += numbers.below(9) as i64 - 3;
                let (kind, n) = (numbers.below(30), numbers.below(100));
                // The last few kinds draw and delete links among three records, so that a link is often there.
                let (first, most) = if kind < 24 { (0, 10) } else { (3, 3) };
                let (x, y) = (first + numbers.below(most), first + numbers.below(most));
                let (x, y) = (format!("req:{x}"), format!("req:{y}"));
                let of_real = write(&mut a, kind, &x, &y, n);
                let of_stand_in = write(&mut b, kind, &x, &y, n);
                let at =
                    format!("seed {seed}, round {round}, step {step}, write {kind} of {x}, {y}");
                assert_eq!(of_stand_in, of_real, "{at}");
                writes += 1;
                refused += u64::from(of_real.starts_with("Err"));
                assert_eq!(held(&b), held(&a), "{at}: {of_real}");
                assert_eq!(Writer::records_named(&b), a.records_named(), "{at}");
                if n < 8 {
                    marks.push((a.mark(), Writer::mark(&b)));
                } else if n > 91
                    && let Some((of_real, of_stand_in)) = marks.pop()
                {
                    a.go_back(&of_real);
                    b.go_back(&of_stand_in);
                    gone_back += 1;
                    assert_eq!(held(&b), held(&a), "{at}, gone back");
                    assert_eq!(Writer::records_named(&b), a.records_named(), "{at}");
                }
            }
            assert_eq!(
                held(a.before_writes()),
                before,
                "the view before is as it was"
            );
            assert_eq!(held(b.before_writes()), before);
            assert_eq!(held(b.view_before_writes()), before);
            // What each says it has changed so far is the same, and what its commit lists.
            let so_far = b.changes_so_far();
            assert_eq!(
                so_far,
                a.changes_so_far().unwrap(),
                "seed {seed}, round {round}"
            );
            if numbers.below(5) == 0 {
                a.discard();
                b.discard();
            } else {
                let (a, b) = (a.commit().unwrap(), b.commit().unwrap());
                assert_eq!(receipt(&b), receipt(&a), "seed {seed}, round {round}");
                assert_eq!(so_far, b.changes.entries);
                commits += u64::from(a.committed);
            }
            assert_eq!(held(&*stand_in.view()), held(&real.view()));
        }
        for record in all(real.view().records_of_type("Requirement")) {
            let stamps = real
                .view()
                .stamps("Requirement", &record.id)
                .unwrap()
                .unwrap();
            times_apart += u64::from(stamps.words != stamps.changed);
        }
        let of_real = real.rules().unwrap();
        for (n, (name, ..)) in runs.iter_mut().zip(of_real.listed()) {
            *n += of_real.runs(name);
        }
    }
    println!(
        "  {writes} writes, {refused} refused, {commits} commits, {gone_back} times back to a mark; {times_apart} \
         records whose words time is not the time of their last change; runs of each rule {runs:?}"
    );
    assert!(runs.iter().all(|n| *n > 0));
    assert!(refused * 4 > writes, "{refused} of {writes} refused");
    assert!(refused * 4 < writes * 3, "{refused} of {writes} refused");
    assert!(commits > seeds * 8 && gone_back > seeds * 5 && times_apart > 0);
}
on_both_backends!(the_same_writes_answer_the_same_and_leave_the_same_on_both);

/// [`rules`], some of which run on an import too, as a signature's does: one that refuses a link, one that refuses its
/// deletion and one that adds a write. The rest are not to run there.
fn rules_on_import() -> Vec<Rule> {
    let too = ["not to one", "keep three", "follows"];
    rules()
        .into_iter()
        .map(|rule| match too.contains(&rule.name()) {
            true => rule.on_import_too(),
            false => rule,
        })
        .collect()
}

/// One write of a file's record or link, or of the design's id: what it answers, in words.
fn import(w: &mut dyn ImportWriter, kind: u64, x: &str, y: &str, n: u64, at: i64) -> String {
    let fact = format!("fact:{}", n % 4);
    let text = |yes: bool, text: String| yes.then_some(text);
    let time = |secs| format_stamp_time(secs, 7);
    // Times from a clock behind this one and ahead of it, some missing, and some that read as none.
    let times = ImportedTimes {
        created: text(!n.is_multiple_of(3), time(at - 50)),
        changed: text(!n.is_multiple_of(4), time(at + 50)),
        words: text(n % 5 > 1, time(at + n as i64 % 40 - 20)).or(text(n % 5 == 1, y.to_string())),
        answered: text(n % 7 > 3, time(at + n as i64 % 60 - 30)).or(text(n % 7 == 3, y.into())),
    };
    let times = (!n.is_multiple_of(6)).then_some(times);
    let link = |w: &mut dyn ImportWriter, link_type, from: [&str; 2], to: [&str; 2], given| {
        said(w.put_imported_link(link_type, from[0], from[1], to[0], to[1], given))
    };
    let (of_x, of_y) = (["Requirement", x], ["Requirement", y]);
    match kind {
        0 | 1 => said(w.put_imported_record("Requirement", x, req(x), times)),
        2 => said(w.put_imported_record("Requirement", x, req(y), times)),
        3 => {
            let faults =
                props! {"name" => x, "priority" => "nonsense", "status" => 3, "extra" => y};
            said(w.put_imported_record("Requirement", x, faults, times))
        }
        4 => said(w.put_imported_record("NoSuchType", x, req(x), times)),
        5 => {
            let stamped = props! {"name" => x, "statement" => y, "server_created_at" => y};
            said(w.put_imported_record("Requirement", x, stamped, times))
        }
        6 => said(w.put_imported_record("Requirement", "bad\0id", req(x), times)),
        7 | 8 => {
            let of = props! {"subject_id" => x};
            said(w.put_imported_record("TemporalFact", &fact, of, times))
        }
        9 => {
            let given = props! {"target_id" => x, "dimension" => "cost", "score" => 1};
            said(w.put_imported_record("DimensionAssessment", "dim:1", given, times))
        }
        10 => said(w.put_imported_record("Capability", x, cap(x), times)),
        11 => link(w, "DEPENDS_ON", of_x, of_y, props! {"rationale" => fact}),
        12 => link(w, "DECOMPOSES", of_x, of_y, props! {"coverage" => 1}),
        13 => link(w, "DEPENDS_ON", of_x, of_x, props! {}),
        14 => link(w, "NO_SUCH_TYPE", of_x, of_y, props! {}),
        15 => link(w, "DEPENDS_ON", ["NoSuchType", x], of_y, props! {}),
        16 => link(w, "SATISFIES", of_x, of_y, props! {}),
        17 => link(w, "DEPENDS_ON", of_x, ["Requirement", "bad\0id"], props! {}),
        18 => link(
            w,
            "HAS_TEMPORAL_FACT",
            of_x,
            ["TemporalFact", &fact],
            props! {},
        ),
        19 => said(w.set_id(format!("{:016}", n % 3))),
        _ => write(w, kind - 20, x, y, n),
    }
}

/// An import's batch and an ordinary one, asked what `exchange` asks: every answer, everything held, every time, the
/// report, the design's id and the receipt are the same on both, whether or not the batch keeps what is faulted.
fn an_imports_writes_answer_the_same_and_leave_the_same_on_both(backend: Backend) {
    let (mut commits, mut gone_back, mut ids) = (0, 0, 0);
    // How often each part of the report was written to, and how often an ordinary batch refused an import's ask.
    let (mut reported, mut wrong_batch) = ([0; 4], 0);
    let mut runs = [0; 7];
    // Fewer on the disk, and as many as let every rule run: those that guard a deletion are asked the least.
    let seeds = if backend == Backend::Memory { 8 } else { 4 };
    for seed in 101..=100 + seeds {
        let (real, stand_in) = (backend.design(), stand_in());
        let time = Arc::new(Mutex::new(1_000_000i64));
        let clock: Clock = {
            let time = Arc::clone(&time);
            Arc::new(move || format_stamp_time(*time.lock().unwrap(), 5))
        };
        real.set_clock(Arc::clone(&clock));
        stand_in.set_clock(clock);
        for (a, b) in rules_on_import().into_iter().zip(rules_on_import()) {
            RunsRules::register_rule(&*real, a).unwrap();
            stand_in.register_rule(b).unwrap();
        }
        let mut numbers = Numbers(seed);
        for round in 0..15 {
            let who = by(["who:a", "who:b"][numbers.below(2) as usize]);
            let ordinary = numbers.below(5) < 2;
            let keep_faulted = numbers.below(2) == 0;
            let (mut a, mut b) = if ordinary {
                (
                    real.batch(WAIT, who.clone()).unwrap(),
                    stand_in.batch(WAIT, who).unwrap(),
                )
            } else {
                (
                    real.import_batch(WAIT, who.clone(), keep_faulted).unwrap(),
                    stand_in.import_batch(WAIT, who, keep_faulted).unwrap(),
                )
            };
            let mut marks: Vec<(Mark, Mark)> = Vec::new();
            for step in 0..25 {
                *time.lock().unwrap() += numbers.below(9) as i64 - 3;
                let at = *time.lock().unwrap();
                let (kind, n) = (numbers.below(54), numbers.below(1000));
                let (x, y) = (numbers.below(10), numbers.below(10));
                let (x, y) = (format!("req:{x}"), format!("req:{y}"));
                let of_real = import(&mut a, kind, &x, &y, n, at);
                let of_stand_in = import(&mut b, kind, &x, &y, n, at);
                let at =
                    format!("seed {seed}, round {round}, step {step}, write {kind} of {x}, {y}");
                assert_eq!(of_stand_in, of_real, "{at}");
                wrong_batch += u64::from(of_real.contains("WrongBatch"));
                assert_eq!(held(&b), held(&a), "{at}: {of_real}");
                assert_eq!(Writer::records_named(&b), a.records_named(), "{at}");
                let report = ImportWriter::import_report(&b);
                assert_eq!(report, a.import_report(), "{at}");
                if n % 100 < 8 {
                    marks.push((a.mark(), Writer::mark(&b)));
                } else if n % 100 > 91
                    && let Some((of_real, of_stand_in)) = marks.pop()
                {
                    a.go_back(&of_real);
                    b.go_back(&of_stand_in);
                    gone_back += 1;
                    assert_eq!(held(&b), held(&a), "{at}, gone back");
                    let report = ImportWriter::import_report(&b);
                    assert_eq!(report, a.import_report(), "{at}, gone back");
                }
            }
            let report = a.import_report();
            let parts = [
                report.faults.len(),
                report.names_no_record.len(),
                report.links_to_themselves.len(),
                report.links_skipped.len(),
            ];
            reported = std::array::from_fn(|n| reported[n] + parts[n]);
            if numbers.below(5) == 0 {
                a.discard();
                b.discard();
            } else {
                let (a, b) = (a.commit().unwrap(), b.commit().unwrap());
                assert_eq!(receipt(&b), receipt(&a), "seed {seed}, round {round}");
                commits += u64::from(a.committed);
            }
            assert_eq!(held(&*stand_in.view()), held(&real.view()));
            let id = real.identity().id;
            assert_eq!(stand_in.design_id(), id, "seed {seed}, round {round}");
            ids += u64::from(id.starts_with("000"));
        }
        assert_eq!(stand_in.reopened().design_id(), real.identity().id);
        let of_real = real.rules().unwrap();
        for (n, (name, ..)) in runs.iter_mut().zip(of_real.listed()) {
            *n += of_real.runs(name);
        }
    }
    println!(
        "  {commits} commits, {gone_back} times back to a mark, {ids} rounds under an id the batch set, {wrong_batch} \
         asks refused by an ordinary batch; the report's parts {reported:?}; runs of each rule {runs:?}"
    );
    assert!(reported.iter().all(|n| *n as u64 > seeds), "{reported:?}");
    assert!(commits > seeds * 6 && gone_back > seeds * 3 && ids > 0 && wrong_batch > seeds);
    assert!(runs.iter().all(|n| *n > 0), "{runs:?}");
}
on_both_backends!(an_imports_writes_answer_the_same_and_leave_the_same_on_both);

/// The id a batch sets is the design's with its commit, and one that is let go of leaves it as it was.
#[test]
fn an_import_that_only_sets_the_id_commits_and_one_let_go_of_leaves_it() {
    let design = stand_in();
    let was = design.design_id();
    let mut b = design.import_batch(WAIT, by("who:a"), false).unwrap();
    b.set_id("fedcba9876543210".to_string()).unwrap();
    b.discard();
    assert_eq!(design.design_id(), was);
    let mut b = design.import_batch(WAIT, by("who:a"), false).unwrap();
    b.set_id("fedcba9876543210".to_string()).unwrap();
    let receipt = b.commit().unwrap();
    assert!(receipt.committed && receipt.changes.entries.is_empty());
    assert_eq!(design.design_id(), "fedcba9876543210");
}

/// The two of them with the same small design in, to be asked the same question.
fn both(ask: impl Fn(&dyn Reader) -> Vec<String>) {
    let fill = |w: &mut dyn Writer| {
        for id in ["req:a", "req:b"] {
            w.put_record("Requirement", id, req(id), Expect::New)
                .unwrap();
        }
        w.put_record("Capability", "cap:a", cap("cap:a"), Expect::New)
            .unwrap();
        for (t, from_type, from, to_type, to) in [
            ("DEPENDS_ON", "Requirement", "req:a", "Requirement", "req:b"),
            ("DECOMPOSES", "Requirement", "req:a", "Requirement", "req:b"),
            ("SATISFIES", "Capability", "cap:a", "Requirement", "req:a"),
            ("SATISFIES", "Capability", "cap:a", "Requirement", "req:b"),
        ] {
            w.put_link(t, from_type, from, to_type, to, props! {})
                .unwrap();
        }
    };
    let (real, stand_in) = (common::design(), stand_in());
    let mut a = common::batch(&real);
    let mut b = stand_in.batch(WAIT, by("who:a")).unwrap();
    fill(&mut a);
    fill(&mut b);
    assert_eq!(ask(&b), ask(&a), "asked of a batch");
    a.commit().unwrap();
    b.commit().unwrap();
    assert_eq!(ask(&*stand_in.view()), ask(&real.view()), "asked of a view");
}

fn records(of: Result<Stream<'_, Record>, GraphError>) -> String {
    said(of.map(|s| s.map(|r| r.unwrap().id).collect::<Vec<_>>()))
}

fn links(of: Result<Stream<'_, Link>, GraphError>) -> String {
    let line = |l: Link| format!("{} {} {}", l.link_type, l.from, l.to);
    said(of.map(|s| s.map(|l| line(l.unwrap())).collect::<Vec<_>>()))
}

#[test]
fn given_a_schema_the_stand_in_refuses_the_asks_a_view_refuses_and_orders_links_as_it_does() {
    both(|r| {
        let (none, bad) = ("NoSuchType", "an id\0with a zero");
        let mut out = vec![
            said(r.record(none, "req:a")),
            said(r.record("Requirement", bad)),
            said(r.record_by_id(bad)),
            said(r.record_by_id("req:a")),
            records(r.records_of_type(none)),
            records(r.records_of_type("SATISFIES")),
            records(r.records_of_type("Requirement")),
            said(r.count_records(Some(none))),
            said(r.count_records(None)),
            links(r.links_out(bad, None)),
            links(r.links_out("req:a", Some(none))),
            links(r.links_out("req:a", None)),
            links(r.links_in("req:b", None)),
            links(r.links_in("req:b", Some("SATISFIES"))),
            links(r.links_in(bad, None)),
            said(r.ends_in("req:b", none, 5)),
            said(r.ends_in(bad, "SATISFIES", 5)),
            said(r.ends_in("req:b", "SATISFIES", 5)),
            said(r.link(none, "req:a", "req:b")),
            said(r.link("SATISFIES", bad, "req:b")),
            said(r.link("SATISFIES", "cap:a", bad)),
            links(r.links_of_type(none)),
            links(r.links_of_type("SATISFIES")),
            said(r.stamps(none, "req:a").map(|_| ())),
            said(r.stamps("Requirement", bad).map(|_| ())),
            said(r.content_hash(none, "req:a")),
            said(r.content_hash("Requirement", bad)),
            said(r.fulltext_properties(none)),
            said(r.fulltext_properties("Requirement")),
            r.fulltext_mark().to_string(),
            said(r.reading(none, "req:a").map(|_| ())),
            said(r.reading("Requirement", bad).map(|_| ())),
        ];
        for (property, value) in [
            ("status", Value::from("proposed")),
            ("status", Value::Null),
            ("statement", Value::from("proposed")),
            ("no_such", Value::from("proposed")),
        ] {
            out.push(records(r.records_by_property(
                "Requirement",
                property,
                &value,
            )));
        }
        out.push(records(r.records_by_property(
            none,
            "status",
            &Value::from("x"),
        )));
        out
    });
}

#[test]
fn one_batch_at_a_time_and_a_rule_only_before_the_first() {
    let design = stand_in();
    let wrong = Rule::before_link_put("wrong", Scope::of("Requirement"), |_, _| Ok(()));
    assert!(matches!(
        design.register_rule(wrong),
        Err(GraphError::RuleScopeWrong { .. })
    ));
    let open = design.batch(WAIT, by("who:a")).unwrap();
    let busy = design.batch(WAIT, by("who:b")).unwrap_err();
    assert_eq!(busy, GraphError::Busy { waited: WAIT });
    let late = Rule::before_record_put("late", Scope::EveryType, |_, _| Ok(()));
    assert!(matches!(
        design.register_rule(late),
        Err(GraphError::RegisteredTooLate { .. })
    ));
    drop(open);
    let mut next = design.batch(WAIT, by("who:b")).unwrap();
    assert_eq!(Writer::writer_facts(&next), &by("who:b"));
    Writer::put_record(&mut next, "Requirement", "req:a", req("req:a"), Expect::New).unwrap();
    next.discard();
    assert_eq!(design.view().count_records(None).unwrap(), 0);

    // Without a schema there is nothing to check a write by.
    let bare = StandInDesign::new("0123456789abcdef", StandInReader::new());
    assert!(matches!(
        bare.batch(WAIT, by("who:a")),
        Err(GraphError::Storage(_))
    ));
}

/// The times go on from the newest the design held, also through a run of the program.
#[test]
fn a_time_given_after_the_design_was_opened_again_is_later_than_every_one_before() {
    let design = stand_in();
    let at = |secs| -> Clock { Arc::new(move || format_stamp_time(secs, 0)) };
    let put = |design: &StandInDesign, name: &str| {
        let mut b = design.batch(WAIT, by("who:a")).unwrap();
        b.put_record("Requirement", "req:a", req(name), Expect::Either)
            .unwrap();
        b.commit().unwrap();
        let stamps = design.view().stamps("Requirement", "req:a").unwrap();
        stamps.unwrap().words.unwrap()
    };
    design.set_clock(at(5_000));
    let first = put(&design, "one");
    let reopened = design.reopened();
    reopened.set_clock(at(10));
    let second = put(&reopened, "two");
    assert_eq!(first, format_stamp_time(5_000, 0));
    assert_eq!(second, format_stamp_time(5_000, 1));
}

/// A read made to fail fails a rule's ask, so the write, and leaves the batch as it was; a stop signal ends a stream.
#[test]
fn a_read_made_to_fail_fails_the_rule_that_asks_and_a_stopped_batch_ends_its_streams() {
    let design = stand_in();
    for rule in rules() {
        design.register_rule(rule).unwrap();
    }
    let mut b = design.batch(WAIT, by("who:a")).unwrap();
    let w: &mut dyn Writer = &mut b;
    w.put_record("Requirement", "req:5", req("req:5"), Expect::New)
        .unwrap();
    w.put_record("Requirement", "req:6", req("req:6"), Expect::New)
        .unwrap();
    design.fail(
        graph::ReadKind::Record,
        Some("Capability"),
        "the disk is gone",
    );
    let failed = w.put_link(
        "DEPENDS_ON",
        "Requirement",
        "req:5",
        "Requirement",
        "req:6",
        props! {},
    );
    assert!(
        matches!(failed, Err(GraphError::RuleFailed { .. })),
        "{failed:?}"
    );
    design.mend();
    assert_eq!(w.link("DEPENDS_ON", "req:5", "req:6").unwrap(), None);
    let stop = graph::StopSignal::new();
    b.set_stop(stop.clone());
    stop.raise();
    assert!(b.is_stopped());
    let mut stream = b.records_of_type("Requirement").unwrap();
    assert_eq!(stream.next(), Some(Err(GraphError::Stopped)));
}
