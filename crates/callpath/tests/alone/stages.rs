//! A call on one design, stage by stage: what each stage asks, in what order, and where a call ends.

use callpath::session::{CallFacts, Connection, Counts, Established, Named};
use callpath::{Program, Stage, StepFour, Trace};
use serde_json::{Value, json};

use crate::stand_ins::{
    Finds, Log, NoFiles, Open, Stands, args, call, data, hosted, own_machine, refused, served,
    taken,
};

fn open(log: &Log) -> Open {
    Open::holding("mill", &["req:a", "req:b"], log)
}

fn nobody() -> CallFacts<Open> {
    CallFacts::nobody_named()
}

/// What the log says of the writes and what follows them.
const A_WRITE: [&str; 7] = [
    "who writes? None",
    "a batch",
    "write req:new",
    "worked out again?",
    "refuted?",
    "credit",
    "commit",
];

#[test]
fn a_read_runs_on_a_view_and_opens_no_batch() {
    let log = Log::default();
    let (program, design) = (Stands::new(&log).program(), open(&log));
    let (answer, trace) = call(
        &program,
        &design,
        ("look", json!({"budget_chars": 9000})),
        &own_machine(),
        &nobody(),
    );
    let reply = data(answer);
    assert_eq!(reply["here"], "mill");
    assert_eq!(reply["rows"][1]["id"], "req:b");
    assert_eq!(reply["handed"], json!(["the results", "the index"]));
    assert_eq!(reply["size"], 9000);
    assert_eq!(trace.stages, [1, 2, 3, 4, 5, 6, 9]);
    assert_eq!((trace.commits, trace.discards), (0, 0));
    assert!(trace.handler_reads > 0);
    assert_eq!(taken(&log), Vec::<String>::new());
}

#[test]
fn a_write_is_checked_credited_and_committed_once_and_its_reply_says_what_it_left() {
    let log = Log::default();
    let (program, design) = (Stands::new(&log).program(), open(&log));
    let long = "x".repeat(4000);
    let sent = json!({"id": "req:new", "text": long, "working_on": "epoch:next"});
    let (answer, trace) = call(
        &program,
        &design,
        ("write", sent.clone()),
        &own_machine(),
        &nobody(),
    );
    let reply = data(answer);
    assert_eq!(taken(&log), A_WRITE);
    assert!(design.says("req:new") == Some(long.clone()));
    assert_eq!(trace.stages, [1, 2, 3, 4, 5, 6, 7, 8, 12, 9]);
    assert_eq!(
        (trace.commits, trace.discards, trace.credits_asked),
        (1, 0, 1)
    );
    assert_eq!((trace.records_written, trace.left_unanswered_reads), (1, 7));
    // Stage 8 cut the long text; stage 12 put its four fields on the receipt.
    assert_eq!(reply["elided"]["text"], 4000);
    assert_eq!(reply["properties"].get("text"), None);
    assert_eq!(
        reply["increment"],
        json!({"after": "write", "found": true, "changed": 1, "said": "Id(\"epoch:next\")"})
    );
    assert_eq!(reply["left_unanswered"], "left");
    assert_eq!(reply["with_no_module"], "homeless");
    assert_eq!(reply["may_belong_lower"], "may go lower");

    // `echo` asks for the record whole.
    let mut whole = sent;
    whole["echo"] = json!("node");
    let (answer, _) = call(
        &program,
        &design,
        ("write", whole),
        &own_machine(),
        &nobody(),
    );
    assert!(data(answer)["properties"]["text"] == json!(long));
}

#[test]
fn what_a_write_says_it_read_is_asked_in_its_batch_before_the_handler_runs() {
    let log = Log::default();
    let (program, design) = (Stands::new(&log).program(), open(&log));
    let write = |mark: &str, check_only: bool| {
        let read = json!({"req:new": mark});
        let sent =
            json!({"id": "req:new", "text": "yes", "check_only": check_only, "as_read": read});
        call(
            &program,
            &design,
            ("write", sent),
            &own_machine(),
            &nobody(),
        )
    };

    for check_only in [true, false] {
        let (answer, trace) = write("something else", check_only);
        assert!(refused(answer).starts_with("not as read: "));
        assert_eq!((trace.commits, trace.discards), (0, 1));
        assert_eq!(trace.stages, [1, 2, 3, 4, 5, 8, 9]);
        assert_eq!(design.says("req:new"), None);
        // The batch is held first, and let go once it is not as read: no handler ran.
        assert_eq!(
            taken(&log),
            ["who writes? None", "a batch", "as read?", "discard"]
        );
    }

    let (answer, trace) = write("as it was", false);
    assert_eq!(data(answer)["records_written"], 1);
    assert_eq!(trace.commits, 1);
    assert_eq!(
        taken(&log)[..3],
        ["who writes? None", "a batch", "as read?"]
    );
    assert!(design.says("req:new").is_some());
}

#[test]
fn a_write_that_goes_on_too_soon_is_asked_after_the_handler_and_let_go() {
    let log = Log::default();
    let (program, design) = (Stands::new(&log).program(), open(&log));
    let write = |check_only: bool, to: &str| {
        let sent =
            json!({"id": "req:new", "text": "yes", "check_only": check_only, "working_on": to});
        call(
            &program,
            &design,
            ("write", sent),
            &own_machine(),
            &nobody(),
        )
    };
    // What a write will leave is asked in its batch, and what a check would leave nowhere, on the design as it is.
    for (check_only, asked) in [(false, "in its batch"), (true, "as it is")] {
        let (answer, trace) = write(check_only, "epoch:too-soon");
        assert_eq!(refused(answer), format!("too soon, {asked}"));
        assert_eq!((trace.commits, trace.discards), (0, 1));
        assert_eq!(design.says("req:new"), None);
    }
    let (answer, trace) = write(false, "epoch:in-time");
    assert_eq!(data(answer)["records_written"], 1);
    assert_eq!((trace.commits, trace.discards), (1, 0));
}

#[test]
fn what_is_only_checked_or_refused_or_cancelled_or_not_credited_is_let_go() {
    let log = Log::default();
    let design = open(&log);
    let written = |program: &Program<Stands>, text: &str, check_only: bool| {
        let sent = json!({"id": "req:new", "text": text, "check_only": check_only});
        call(program, &design, ("write", sent), &own_machine(), &nobody())
    };
    let program = Stands::new(&log).program();

    let (answer, trace) = written(&program, "yes", true);
    assert_eq!(data(answer)["increment"]["changed"], "nothing");
    assert_eq!((trace.commits, trace.discards), (0, 1));

    let (answer, trace) = written(&program, "no", false);
    assert_eq!(refused(answer), "req:new may not say no");
    assert_eq!((trace.commits, trace.discards), (0, 1));

    let (answer, trace) = written(&program, "cancelled meanwhile", false);
    assert!(refused(answer).contains("`write` was stopped before it wrote"));
    assert_eq!((trace.commits, trace.discards), (0, 1));

    let program = Stands {
        no_credit: true,
        ..Stands::new(&log)
    }
    .program();
    let (answer, trace) = written(&program, "yes", false);
    assert!(refused(answer).contains("no credit was written"));
    assert_eq!((trace.commits, trace.discards), (0, 1));

    assert_eq!(design.says("req:new"), None);
    let log = taken(&log);
    assert!(!log.contains(&"commit".to_string()), "{log:?}");
}

#[test]
fn a_write_that_may_not_be_made_opens_no_batch() {
    let log = Log::default();
    let mut design = open(&log);
    let sent = || ("write", json!({"id": "req:new", "text": "yes"}));

    let nobody_known = Stands {
        refuses_the_writer: Some("no such contributor"),
        ..Stands::new(&log)
    };
    let (answer, _) = call(
        &nobody_known.program(),
        &design,
        sent(),
        &own_machine(),
        &nobody(),
    );
    assert_eq!(refused(answer), "no such contributor");
    assert_eq!(taken(&log), ["who writes? None"]);

    // A link into a design whose export does not hold its end, on a person's own machine alone.
    let program = Stands::new(&log).program();
    let linked = || ("write", json!({"id": "req:new", "links": []}));
    let files = Finds {
        files: Some(NoFiles),
        ..Finds::default()
    };
    let (answer, _) = call(&program, &design, linked(), &own_machine(), &files.facts());
    assert_eq!(refused(answer), "mill pins none that holds it");
    assert_eq!(taken(&log), ["who writes? None"]);
    let (answer, _) = call(
        &program,
        &design,
        linked(),
        &hosted(),
        &Finds::default().facts(),
    );
    data(answer);
    taken(&log);

    // Refused before a design is needed, so none is made for it.
    let mut read_only = own_machine();
    read_only.allows.read_only = true;
    let (name, sent_there) = sent();
    let stage = program.prepare(
        name,
        args(sent_there),
        &read_only,
        &nobody(),
        &Counts::default(),
    );
    let Stage::Answered(answer) = stage else {
        panic!("it was made ready: {stage:?}");
    };
    assert!(refused(answer).contains("is READ-ONLY and refuses every write"));

    design.busy = true;
    let (answer, _) = call(&program, &design, sent(), &own_machine(), &nobody());
    let words = refused(answer);
    assert!(
        words.starts_with("`write` was not run: ") && words.ends_with("Send the call again."),
        "{words}"
    );
}

#[test]
fn the_batch_is_handed_who_writes_and_how_that_is_known() {
    let log = Log::default();
    let (program, design) = (Stands::new(&log).program(), open(&log));
    let by = |established: Established| {
        let named = |id: &str| Named {
            id: Some(id.into()),
            established: established.clone(),
        };
        let facts = CallFacts {
            writes_for: named("who:miller"),
            acting_agent: named("who:helper"),
            design_owners: vec!["who:owner".into()],
            ..nobody()
        };
        let sent = json!({"id": "req:new", "text": "yes"});
        let (answer, _) = call(&program, &design, ("write", sent), &hosted(), &facts);
        let reply = data(answer);
        assert_eq!(reply["for"], "who:miller");
        reply["by"].as_str().unwrap().to_string()
    };
    let gateway = by(Established::Gateway("the gateway".into()));
    assert!(gateway.contains("the gateway") && gateway.contains("who:owner"));
    assert_eq!(by(Established::CallerSaid), "CallerSaid");
    assert_eq!(by(Established::Nobody("why")), "Nobody(\"why\")");
    assert_eq!(
        by(Established::NotEstablished("why".into())),
        "NotEstablished(\"why\")"
    );
    assert!(taken(&log).contains(&"who writes? Some(\"who:miller\")".to_string()));
}

#[test]
fn an_import_is_handed_the_design_and_ends_as_it_says() {
    let log = Log::default();
    let (program, design) = (Stands::new(&log).program(), open(&log));
    let import = |document: &str, facts: &CallFacts<Open>| {
        let sent = json!({ "document": document });
        call(
            &program,
            &design,
            ("import_graph", sent),
            &own_machine(),
            facts,
        )
    };
    let (answer, trace) = import("one", &nobody());
    assert_eq!(data(answer)["increment"]["changed"], "not read");
    assert_eq!(design.says("req:taken-in"), Some("new".into()));
    // Its commit is its own: no batch of the call path's, and no credit.
    assert_eq!((trace.commits, trace.credits_asked), (0, 0));
    assert_eq!(taken(&log), ["who writes? None"]);

    assert!(refused(import("busy", &nobody()).0).ends_with("Send the call again."));
    assert!(refused(import("broken", &nobody()).0).contains("the disk"));
    let cancelled = nobody();
    cancelled.stop.raise();
    let words = refused(import("one", &cancelled).0);
    assert!(words.contains("Nothing was written."), "{words}");
}

#[test]
fn a_cancelled_read_stops_at_its_next_pull() {
    let log = Log::default();
    let (program, design) = (Stands::new(&log).program(), open(&log));
    let facts = nobody();
    let stop = facts.stop.clone();
    let client = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(20));
        stop.raise();
    });
    let (answer, _) = call(
        &program,
        &design,
        ("read_on", json!({})),
        &own_machine(),
        &facts,
    );
    client.join().unwrap();
    assert_eq!(refused(answer), "stopped");
}

#[test]
fn a_call_that_makes_no_sense_is_refused_before_the_handler_and_counted() {
    let log = Log::default();
    let design = open(&log);
    let program = Stands::new(&log).program();
    let (answer, trace) = call(
        &program,
        &design,
        ("look", json!({"nonsense": 1})),
        &own_machine(),
        &nobody(),
    );
    assert!(refused(answer).contains("nonsense"));
    assert_eq!(trace.stages, [1, 2]);
    let (answer, _) = call(
        &program,
        &design,
        ("write", json!({"echo": "loudly"})),
        &own_machine(),
        &nobody(),
    );
    assert!(refused(answer).contains("loudly"));

    let (answer, trace) = call(
        &program,
        &design,
        ("no_such", json!({})),
        &own_machine(),
        &nobody(),
    );
    assert_eq!(trace.stages, [1]);
    assert_eq!(
        refused(answer),
        "tool not found: no `no_such` here. find_tools finds a tool from a sentence in your own words."
    );
    assert_eq!(program.not_served("no_such"), "no `no_such` here.");
    // Where `find_tools` is not served, the tools that are, and never one that is not there.
    let few = Stands {
        served: &served()[..2],
        ..Stands::new(&log)
    };
    assert_eq!(
        few.program().where_to_look(),
        " The tools served here: `look`, `write`."
    );
    assert_eq!(
        callpath::reply::refused_before_running("why".into()).is_error,
        Some(true)
    );

    // A read and a write are counted apart, a refused call and an unknown tool as reads or writes too.
    let counts = Counts::default();
    let one = |name: &str, sent: Value| {
        drop(program.run_call(
            &design,
            name,
            args(sent),
            &own_machine(),
            &nobody(),
            &counts,
        ));
    };
    one("look", json!({}));
    one("no_such", json!({}));
    one("write", json!({"id": "req:new", "text": "yes"}));
    assert_eq!(counts.read(None), (2, 1));
    let answer = program.run_call(&design, "look", None, &own_machine(), &nobody(), &counts);
    assert_eq!(data(answer)["calls_before"], json!([2, 1]));
    // Another seat on the connection is told its own.
    let other = nobody().with_seat(Some("another"));
    let answer = program.run_call(&design, "look", None, &own_machine(), &other, &counts);
    assert_eq!(data(answer)["calls_before"], json!([0, 0]));
}

#[test]
fn any_stage_that_may_be_left_out_is_and_the_others_still_run() {
    let log = Log::default();
    let design = open(&log);
    let written = |left_out: &[StepFour]| {
        let program = Program::over(Stands::new(&log), "9.9.9", left_out).unwrap();
        let sent = json!({"id": "req:new", "text": format!("{}\u{202e}", "x".repeat(4000))});
        let (answer, trace) = call(
            &program,
            &design,
            ("write", sent),
            &own_machine(),
            &nobody(),
        );
        (answer.unwrap(), trace)
    };
    let of = |trace: &Trace| trace.stages.clone();
    let (whole, trace) = written(&[]);
    assert_eq!(of(&trace), [1, 2, 3, 4, 5, 6, 7, 8, 12, 9]);
    let reply = whole.structured_content.unwrap();
    assert!(reply["sanitized"].is_object());
    assert!(!design.says("req:new").unwrap().contains('\u{202e}'));
    let hints = whole.meta.unwrap();
    assert_eq!(hints.0["reflow2/cues"], json!(["loop_hint/detect_gaps"]));

    let (reply, trace) = written(&[StepFour::Clean]);
    assert_eq!(of(&trace), [1, 2, 4, 5, 6, 7, 8, 12, 9]);
    assert!(reply.structured_content.unwrap().get("sanitized").is_none());
    assert!(design.says("req:new").unwrap().contains('\u{202e}'));

    let (reply, trace) = written(&[StepFour::Receipt]);
    assert_eq!(of(&trace), [1, 2, 3, 4, 5, 6, 7, 12, 9]);
    let text = &reply.structured_content.unwrap()["properties"]["text"];
    assert_eq!(text.as_str().unwrap().len(), 4000);

    let (reply, trace) = written(&[StepFour::Hints]);
    assert_eq!(of(&trace), [1, 2, 3, 4, 5, 6, 7, 8, 12]);
    assert!(reply.meta.is_none());

    let (reply, trace) = written(&[StepFour::Increment]);
    assert_eq!(of(&trace), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    assert!(reply.structured_content.unwrap().get("increment").is_none());
}

#[test]
fn a_hint_offered_is_held_back_from_the_same_caller_on_the_same_design() {
    let log = Log::default();
    let program = Stands::new(&log).program();
    let (mill, dam) = (open(&log), Open::holding("dam", &[], &log));
    let held_back = |design: &Open, facts: &CallFacts<Open>| {
        let sent = json!({"id": "req:new", "text": "yes"});
        let (answer, _) = call(&program, design, ("write", sent), &own_machine(), facts);
        data(answer)["held_back"].as_bool().unwrap()
    };
    let (one, two) = (nobody(), nobody());
    assert!(!held_back(&mill, &one));
    assert!(held_back(&mill, &one));
    assert!(!held_back(&mill, &two), "another connection");
    assert!(!held_back(&dam, &one), "another design");
}

#[test]
fn a_connection_has_one_seat_of_its_own_unless_each_call_stands_alone() {
    let log = Log::default();
    let (program, design) = (Stands::new(&log).program(), open(&log));
    let mut connection = own_machine();
    let seat = |connection: &_, facts: &_| {
        let (answer, _) = call(&program, &design, ("look", json!({})), connection, facts);
        data(answer)["seat"].clone()
    };
    let (one, two) = (nobody(), nobody());
    let first = seat(&connection, &one);
    assert!(first.as_str().unwrap().starts_with("box:"));
    assert_eq!(seat(&connection, &one), first);
    assert_ne!(seat(&connection, &two), first);
    connection.protocol_version = Some("2026-07-28".into());
    assert_eq!(seat(&connection, &one), Value::Null);
}

#[test]
fn a_reply_that_is_a_document_is_given_as_its_text() {
    let log = Log::default();
    let (program, design) = (Stands::new(&log).program(), open(&log));
    let (answer, _) = call(
        &program,
        &design,
        ("document", json!({})),
        &own_machine(),
        &nobody(),
    );
    let reply = answer.unwrap();
    assert_eq!(reply.content[0].as_text().unwrap().text, "# A document");
    assert_eq!(reply.structured_content, None);
}

#[test]
fn a_new_connection_is_told_the_text_and_the_tools_that_are_served() {
    let program = Stands::new(&Log::default()).program();
    let opening = |connection: &Connection, in_memory: bool| {
        let answer = program.opening(connection, in_memory);
        assert_eq!(answer.server_info.version, "9.9.9");
        answer.instructions.unwrap()
    };
    assert_eq!(opening(&own_machine(), false), "The fixed text.");
    let warned = opening(&hosted(), true);
    let (memory, gateway) = (warned.find("EPHEMERAL"), warned.find("(`the gateway`)"));
    assert!(memory.is_some() && memory < gateway, "{warned}");
    assert!(warned.ends_with("The fixed text."));

    let names = |tools: Vec<rmcp::model::Tool>| -> Vec<String> {
        tools.iter().map(|t| t.name.to_string()).collect()
    };
    let all: Vec<String> = served().iter().map(|t| t.entry.name.clone()).collect();
    assert_eq!(names(program.list_tools().tools), all);
    let on_a_hub = program.list_tools_on_a_hub().tools;
    assert!(
        on_a_hub
            .iter()
            .all(|t| t.input_schema["properties"].get("member").is_some())
    );
    assert_eq!(names(on_a_hub), all);
    let listing = callpath::listing::Listing::new(served().iter().map(|t| t.entry)).unwrap();
    assert_eq!(names(listing.tools().to_vec()), all);
    assert_eq!(names(listing.result().tools), all);
    assert_eq!(names(listing.result_on_a_hub().tools), all);

    assert_eq!(program.writes("write"), Some(true));
    assert_eq!(program.writes("look"), Some(false));
    assert_eq!(program.writes("no_such"), None);
}

#[test]
fn a_call_made_ready_is_run_on_the_design_that_is_opened_for_it() {
    let log = Log::default();
    let (program, design) = (Stands::new(&log).program(), open(&log));
    let sent = args(json!({"id": "req:new", "text": "yes"}));
    let counts = Counts::default();
    let Stage::Ready(ready) = program.prepare("write", sent, &own_machine(), &nobody(), &counts)
    else {
        panic!("it was answered");
    };
    assert!(ready.writes());
    assert_eq!(taken(&log), Vec::<String>::new());
    data(program.run(&design, ready, &nobody()));
    assert_eq!(taken(&log), A_WRITE);
}
