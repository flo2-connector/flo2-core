//! Two parts of interface 6's check set (its section 9), each shown as it is worded.
//!
//! "A check made to stop leaves the others' findings in the reply, and is named as not computed" (rule 3). A run
//! is handed its checks as a list, so a made-up check is put among the real gap checks, at every place in turn, on
//! a design reflow2's answers were captured on:
//!
//! - one that meets a failure of its own: every real check, before it and after it, finds what the run finds
//!   without it, and the made-up one is named with its reason, as begun;
//! - one during which the caller goes away (it raises the stop signal around its view and reads on): what the
//!   checks before it found stays, it is named as begun, and each check after it is named as not begun;
//! - `detect_gaps` asked on a view whose caller has gone carries every check it did not run in its reply, and says
//!   that checks did not run where a design with nothing open says that no gap is open.
//!
//! "A report asked on one view while a batch commits answers for the view, and the write did not wait" (rule 1).
//! A made-up check holds a run of every gap check open, a stream of the view's records half read, until a batch
//! has committed a new requirement. The batch is given no time to wait at all, so that it opened and committed
//! while the run was held open is the write not waiting. The run then finds what a second import of the same
//! design finds where no batch committed, and its stream ends as of its view; `detect_gaps`, `graph_report` and
//! `loop_status` asked on the older view afterwards answer as they do on the second import; and a view taken after
//! the commit holds the new requirement and its finding. Shown in memory, and in a folder on disk when `tools` is
//! built with its `rocksdb` feature, the run held open before its first check, in its middle and after its last.
//!
//! Not held here: a served call stopped by its client (`callpath` puts the call's stop signal around its view since
//! 2026-12-20; `crates/host/tests/the_stages.rs` and `crates/host/tests/over_stdio.rs` hold it); a check stopped by
//! the call's time between two checks (`reflow2_defects.rs` and
//! `reflow2_loop_status.rs` show a run with no time left); and a tool's reply with one check stopped among others,
//! because a tool is not handed its checks.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use checks::gaps::ALL;
use checks::{
    Check, ChecksError, FindingName, Found, NotComputed, Ran, Reading, SharedResult, Until,
    run_checks,
};
use exchange::{ExportDocument, ImportOptions};
use graph::{Reader as _, StopSignal, View, WriterFacts};
use schema::names;
use serde_json::{Map, Value, json};
use tools::answer::{Answer, Reply};
use tools::served::{Files, Given, Handler, Session};
use tools::served_tool;
use tools::{assemble::Assembled, key_spaces, put_together};

const CAPTURED: &str = include_str!("captured/gaps_and_questions.json");

/// The captured design the checks are run on: regions of two projects, with findings of several checks.
const DESIGN: &str = "regions";

/// How long a held run waits for the batch, and the test for the run, before giving up.
const WAIT: Duration = Duration::from_secs(60);

/// The requirement a batch commits while a run is held open.
const NEW: &str = "req:written-while-a-report-ran";

fn imported_at(place: &store::Place) -> Assembled {
    let captured: Value = serde_json::from_str(CAPTURED).unwrap();
    let design = captured["designs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["design"] == DESIGN)
        .unwrap();
    let mut doc = design["export"].clone();
    doc["stamp"] = captured["stamp"].clone();
    let doc: ExportDocument = serde_json::from_value(doc).unwrap();
    let store = store::Store::open(place, &key_spaces(), store::OpenMode::MakeNew).unwrap();
    let open = put_together(
        place,
        store,
        Some(("7777777777777777".into(), "a check".into())),
    )
    .unwrap();
    exchange::import(
        open.design(),
        &doc,
        ImportOptions::default(),
        &tools::on_exchange::settling(),
        &mut tools::on_exchange::keeping_earlier::<tools::AsItRuns>(),
        WriterFacts::nobody("a check"),
        Duration::from_secs(10),
    )
    .unwrap();
    open
}

#[cfg(feature = "rocksdb")]
fn folder(name: &str) -> std::path::PathBuf {
    let f = std::env::temp_dir().join(format!("flo2-core-a-check-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&f);
    std::fs::create_dir_all(&f).unwrap();
    f
}

/// Every gap check in order, with `made_up` put in before the one at `at` (after the last when `at` is their
/// number).
fn with_one_put_in<'a>(made_up: &'a dyn Check, at: usize) -> Vec<&'a dyn Check> {
    let mut list: Vec<&'a dyn Check> = Vec::with_capacity(ALL.len() + 1);
    for (i, check) in ALL.iter().enumerate() {
        if i == at {
            list.push(made_up);
        }
        list.push(*check);
    }
    if at == ALL.len() {
        list.push(made_up);
    }
    list
}

/// One run of `list`, with no limit of time.
fn run(view: &View, open: &Assembled, list: &[&dyn Check]) -> Found {
    run_checks(
        view,
        &open.views().of(view),
        list,
        Until::none(),
        "detect_gaps",
    )
    .unwrap()
}

/// What a run says of a real check it did not begin.
fn not_begun(check: &dyn Check, why: &str) -> NotComputed {
    NotComputed {
        section: "gaps".into(),
        what: format!("the {} check", check.name()),
        fields: check
            .raises()
            .iter()
            .map(|n| n.as_str().to_string())
            .collect(),
        call: "detect_gaps".into(),
        why: why.into(),
        started: false,
        stopped_at: format!("gaps:{}", check.name()),
    }
}

/// A check that meets a failure of its own.
#[derive(Debug)]
struct Fails;

impl Check for Fails {
    fn name(&self) -> &'static str {
        "made_up_and_failing"
    }
    fn raises(&self) -> &'static [FindingName] {
        &[]
    }
    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }
    fn run(&self, _: &Reading<'_>) -> Result<Ran, ChecksError> {
        Err(ChecksError::Failed {
            check: "made_up_and_failing",
            why: "a reason of its own".into(),
        })
    }
}

/// A check during which the caller goes away: the stop signal around its view is raised, and it reads on.
#[derive(Debug)]
struct CallerGoesAway(StopSignal);

impl Check for CallerGoesAway {
    fn name(&self) -> &'static str {
        "made_up_as_the_caller_goes"
    }
    fn raises(&self) -> &'static [FindingName] {
        &[]
    }
    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }
    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        self.0.raise();
        for record in reading.view.records_of_type(names::record::REQUIREMENT)? {
            record?;
        }
        Err(ChecksError::Failed {
            check: "made_up_as_the_caller_goes",
            why: "its reads went on after the stop was raised".into(),
        })
    }
}

/// A check that holds its run open, a stream of its view half read, until a batch has committed.
#[derive(Debug)]
struct HeldOpen {
    begun: Mutex<Sender<()>>,
    committed: Mutex<Receiver<()>>,
    /// How many requirements its stream gave, from first to last.
    read: AtomicUsize,
}

impl Check for HeldOpen {
    fn name(&self) -> &'static str {
        "made_up_and_held_open"
    }
    fn raises(&self) -> &'static [FindingName] {
        &[]
    }
    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }
    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let mut requirements = reading.view.records_of_type(names::record::REQUIREMENT)?;
        let mut read = usize::from(requirements.next().transpose()?.is_some());
        let _ = self.begun.lock().unwrap().send(());
        if self.committed.lock().unwrap().recv_timeout(WAIT).is_err() {
            return Err(ChecksError::Failed {
                check: "made_up_and_held_open",
                why: "no batch committed while the run was held open".into(),
            });
        }
        for record in requirements {
            record?;
            read += 1;
        }
        self.read.store(read, Ordering::SeqCst);
        Ok(Ran::Findings(Vec::new()))
    }
}

/// A tool that reads, asked on `view` as the call path asks it; its reply without the time it spent.
fn asked(open: &Assembled, view: &View, tool: &str) -> Value {
    let identity = open.design().identity();
    let given = Given {
        args: Map::new(),
        design: &identity,
        views: open.views(),
        search: open.search(),
        budget_chars: None,
        files: Files::Served,
        today: "2026-12-15".into(),
        transport: tools::arguments::Transport::Session,
        session: Session::default(),
    };
    let answer = match served_tool(tool).unwrap().handler {
        Handler::Reads(handler) => handler(&given, view),
        Handler::ReadsPlaced(handler) => handler(&given, view, None),
        Handler::ReadsPictured(handler) => {
            handler(&given, view, &|_| Err("no picture is read here".into()))
        }
        _ => panic!("`{tool}` is not a served tool that reads"),
    };
    let mut reply = match answer {
        Answer::Reply(Reply::Data(map)) => Value::Object(map),
        other => panic!("`{tool}` answered {other:?}"),
    };
    if let Some(time) = reply.get_mut("time_budget").and_then(Value::as_object_mut) {
        time.remove("elapsed_ms");
    }
    reply
}

/// `add_requirement` in a batch given no time to wait for another to close, committed.
fn commit_a_requirement_without_waiting(open: &Assembled) {
    let identity = open.design().identity();
    let args = json!({
        "id": NEW,
        "name": "Written while a report ran",
        "statement": "A batch commits while a run of the checks is held open.",
    });
    let given = Given {
        args: args.as_object().cloned().unwrap(),
        design: &identity,
        views: open.views(),
        search: open.search(),
        budget_chars: None,
        files: Files::Served,
        today: "2026-12-15".into(),
        transport: tools::arguments::Transport::Session,
        session: Session::default(),
    };
    let Handler::Writes(handler) = served_tool("add_requirement").unwrap().handler else {
        panic!("`add_requirement` is not a served tool that writes");
    };
    let mut batch = open
        .design()
        .batch(Duration::ZERO, WriterFacts::nobody("a check"))
        .expect("a batch opens at once while a report runs");
    let answer = handler(&given, &mut batch);
    assert!(matches!(answer, Answer::Reply(_)), "{answer:?}");
    assert!(batch.commit().unwrap().committed);
}

#[test]
fn a_check_that_fails_loses_only_itself() {
    let open = imported_at(&store::Place::Memory);
    let view = open.design().view();
    let every: Vec<&dyn Check> = ALL.to_vec();
    let whole = run(&view, &open, &every);
    assert!(whole.not_computed.is_empty(), "{:?}", whole.not_computed);
    assert!(!whole.findings.is_empty());
    for at in 0..=ALL.len() {
        let found = run(&view, &open, &with_one_put_in(&Fails, at));
        assert_eq!(found.findings, whole.findings, "put in at {at}");
        assert_eq!(
            found.not_computed,
            vec![NotComputed {
                section: "gaps".into(),
                what: "the made_up_and_failing check (a reason of its own)".into(),
                fields: Vec::new(),
                call: "detect_gaps".into(),
                why: "failed".into(),
                started: true,
                stopped_at: "gaps:made_up_and_failing".into(),
            }],
            "put in at {at}"
        );
    }
}

#[test]
fn a_check_stopped_as_its_caller_goes_leaves_what_the_checks_before_it_found() {
    let open = imported_at(&store::Place::Memory);
    let view = open.design().view();
    let every: Vec<&dyn Check> = ALL.to_vec();
    let whole = run(&view, &open, &every);
    let mut kept_some_and_lost_some = 0;
    for at in 0..=ALL.len() {
        let signal = StopSignal::new();
        let made_up = CallerGoesAway(signal.clone());
        let found = run(
            &view.with_stop(signal),
            &open,
            &with_one_put_in(&made_up, at),
        );
        let before = run(&view, &open, &every[..at]);
        assert!(before.not_computed.is_empty());
        assert_eq!(found.findings, before.findings, "stopped at {at}");
        if !found.findings.is_empty() && found.findings.len() < whole.findings.len() {
            kept_some_and_lost_some += 1;
        }
        let mut named = vec![NotComputed {
            section: "gaps".into(),
            what: "the made_up_as_the_caller_goes check".into(),
            fields: Vec::new(),
            call: "detect_gaps".into(),
            why: "caller_gone".into(),
            started: true,
            stopped_at: "gaps:made_up_as_the_caller_goes".into(),
        }];
        named.extend(every[at..].iter().map(|c| not_begun(*c, "caller_gone")));
        assert_eq!(found.not_computed, named, "stopped at {at}");
    }
    assert!(
        kept_some_and_lost_some > 0,
        "no place among the checks had findings before it and after it"
    );
}

#[test]
fn detect_gaps_names_in_its_reply_each_check_it_did_not_run() {
    let open = imported_at(&store::Place::Memory);
    let signal = StopSignal::new();
    signal.raise();
    let reply = asked(
        &open,
        &open.design().view().with_stop(signal),
        "detect_gaps",
    );
    let named: Vec<NotComputed> = ALL.iter().map(|c| not_begun(*c, "caller_gone")).collect();
    assert_eq!(reply["not_computed"], json!(named));
    assert_eq!(reply["count"], json!(0));
    // Nothing is listed, and the reply does not say that no gap is open: it says that checks did not run.
    assert_eq!(
        reply["empty_because"],
        json!(format!(
            "no gap is listed, and {} check(s) did not run: `not_computed` names each, and the call that computes \
             it. This is not a design with no open gap",
            ALL.len()
        ))
    );
    // Asked again with the caller there, the same design has findings, and nothing is named as not computed.
    let reply = asked(&open, &open.design().view(), "detect_gaps");
    assert!(reply["count"].as_u64().unwrap() > 0);
    assert!(reply.get("not_computed").is_none());
}

/// One run held open at `at` among the checks while a batch commits, on a design kept at `place`; a second import
/// at `twin` is the same design with no batch committed.
fn a_batch_commits_while_a_run_is_held_open(place: &store::Place, twin: &store::Place, at: usize) {
    let open = imported_at(place);
    let twin = imported_at(twin);
    let every: Vec<&dyn Check> = ALL.to_vec();
    let older = open.design().view();
    let requirements = older
        .count_records(Some(names::record::REQUIREMENT))
        .unwrap();

    let (begun, has_begun) = channel();
    let (committed, has_committed) = channel();
    let held_open = HeldOpen {
        begun: Mutex::new(begun),
        committed: Mutex::new(has_committed),
        read: AtomicUsize::new(0),
    };
    let list = with_one_put_in(&held_open, at);
    let found = std::thread::scope(|scope| {
        let report = scope.spawn(|| run(&older, &open, &list));
        has_begun
            .recv_timeout(WAIT)
            .expect("the run reached the check that holds it open");
        commit_a_requirement_without_waiting(&open);
        committed.send(()).unwrap();
        report.join().unwrap()
    });

    // The run answered for its view: as the same design answers where no batch committed.
    assert!(found.not_computed.is_empty(), "{:?}", found.not_computed);
    let unwritten = run(&twin.design().view(), &twin, &every);
    assert!(!unwritten.findings.is_empty());
    assert_eq!(found.findings, unwritten.findings, "held open at {at}");
    assert_eq!(held_open.read.load(Ordering::SeqCst) as u64, requirements);

    // The reports asked on the older view after the commit answer for it too.
    for tool in ["detect_gaps", "graph_report", "loop_status"] {
        assert_eq!(
            asked(&open, &older, tool),
            asked(&twin, &twin.design().view(), tool),
            "{tool} on the older view, held open at {at}"
        );
    }

    // And the write was made: a view taken after it holds the requirement and its finding.
    let newer = open.design().view();
    assert!(newer.commit_number() > older.commit_number());
    assert_eq!(
        newer
            .count_records(Some(names::record::REQUIREMENT))
            .unwrap(),
        requirements + 1
    );
    let about_the_new = |found: &Found| {
        found
            .findings
            .iter()
            .filter(|f| f.affected_ids.iter().any(|id| id == NEW))
            .count()
    };
    assert_eq!(about_the_new(&found), 0);
    assert!(about_the_new(&run(&newer, &open, &every)) > 0);
    let (before, after) = (
        asked(&open, &older, "detect_gaps"),
        asked(&open, &newer, "detect_gaps"),
    );
    assert!(after["count"].as_u64().unwrap() > before["count"].as_u64().unwrap());
}

#[test]
fn a_report_asked_while_a_batch_commits_answers_for_its_view_and_the_write_does_not_wait() {
    for at in [0, ALL.len() / 2, ALL.len()] {
        a_batch_commits_while_a_run_is_held_open(&store::Place::Memory, &store::Place::Memory, at);
    }
}

#[cfg(feature = "rocksdb")]
#[test]
fn a_report_asked_while_a_batch_commits_on_disk_answers_for_its_view_and_the_write_does_not_wait() {
    for at in [0, ALL.len() / 2, ALL.len()] {
        let (one, two) = (
            folder(&format!("written-{at}")),
            folder(&format!("unwritten-{at}")),
        );
        a_batch_commits_while_a_run_is_held_open(
            &store::Place::Folder(one.clone()),
            &store::Place::Folder(two.clone()),
            at,
        );
        std::fs::remove_dir_all(&one).unwrap();
        std::fs::remove_dir_all(&two).unwrap();
    }
}
