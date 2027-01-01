//! A call on a hub's address: where it is aimed, that one design is held at a time, and what the replies say of whose
//! they are.

use std::time::Duration;

use hub::finder::NotFound;
use serde_json::{Value, json};

use crate::stand_ins::{Finds, Log, Open, Stands, call, data, hosted, own_machine, refused, taken};

fn members(log: &Log) -> [Open; 2] {
    [
        Open::holding("dam", &["req:x"], log),
        Open::holding("mill", &["req:a", "req:bb"], log),
    ]
}

fn hub(log: &Log) -> Open {
    Open::holding("H", &["req:hub"], log)
}

fn on_a_hub(log: &Log) -> Finds {
    Finds::hub(members(log), log)
}

#[test]
fn a_read_runs_on_the_hub_and_on_each_member_in_turn_with_one_held_at_a_time() {
    let log = Log::default();
    let program = Stands::new(&log).program();
    let mut finds = on_a_hub(&log);
    let named = finds.members.as_mut().unwrap();
    named.named.push("shut".into());
    named.not_readable.push("shut".into());
    finds
        .not_found
        .insert("dam", NotFound::NotNow("busy".into()));
    let (answer, _) = call(
        &program,
        &hub(&log),
        ("look", json!({})),
        &hosted(),
        &finds.facts(),
    );
    let reply = data(answer);
    let by = &reply["by_design"];
    assert_eq!(
        by["H"]["rows"][0]["id"], "req:hub",
        "the hub's own ids are bare"
    );
    assert_eq!(by["mill"]["rows"][0]["id"], "mill:req:a");
    assert_eq!(by["dam"]["error"], "busy");
    assert_eq!(reply["unreachable"], json!(["shut"]));
    assert_eq!(
        taken(&log),
        [
            "find dam",
            "find mill",
            "let go mill",
            "find mill",
            "let go mill"
        ]
    );
}

#[test]
fn a_write_stays_on_the_hub_unless_an_id_or_the_call_names_a_member() {
    let log = Log::default();
    let program = Stands::new(&log).program();
    let hub = hub(&log);
    let write = |sent: Value| {
        let finds = on_a_hub(&log);
        let mill = finds.designs["mill"].clone();
        let (answer, _) = call(&program, &hub, ("write", sent), &hosted(), &finds.facts());
        (answer, mill)
    };
    let (answer, mill) = write(json!({"id": "req:new", "text": "yes"}));
    assert_eq!(
        data(answer)["view_note"],
        Value::Null,
        "there is nothing to say of it"
    );
    assert_eq!(hub.says("req:new").as_deref(), Some("yes"));
    assert_eq!(mill.says("req:new"), None);
    taken(&log);

    let (answer, mill) = write(json!({"id": "mill:req:there", "text": "yes"}));
    let reply = data(answer);
    assert_eq!(reply["node_id"], "mill:req:there", "given back as it came");
    assert_eq!(mill.says("req:there").as_deref(), Some("yes"));
    assert_eq!(hub.says("req:there"), None);
    let log_of_it = taken(&log);
    let last = &log_of_it[log_of_it.len() - 3..];
    let asked = "what others than mill hold, from H";
    assert_eq!(last, ["followed mill", "let go mill", asked]);

    // The words of a member's refusal are marked too, whether its handler refused or a stage before it.
    let (answer, _) = write(json!({"id": "mill:req:there", "text": "no"}));
    assert_eq!(refused(answer), "mill:req:there may not say no");
    let (answer, _) = write(json!({"id": "mill:req:there", "echo": "req:there"}));
    assert!(refused(answer).contains("mill:req:there"));

    let (answer, _) = write(json!({"id": "req:new", "member": 7}));
    assert!(refused(answer).contains("must be the graph_id"));
    let (answer, _) = write(json!({"id": "mill:req:a", "text": "dam:req:x"}));
    assert!(refused(answer).starts_with("REFUSED"), "two designs");
}

#[test]
fn a_member_that_cannot_be_had_is_said_in_the_finders_words() {
    let log = Log::default();
    let program = Stands::new(&log).program();
    let aimed = |change: fn(&mut Finds)| {
        let mut finds = on_a_hub(&log);
        change(&mut finds);
        let sent = json!({"member": "mill"});
        refused(
            call(
                &program,
                &hub(&log),
                ("look", sent),
                &hosted(),
                &finds.facts(),
            )
            .0,
        )
    };
    let not_now = |f: &mut Finds| {
        let why = "design mill could not be read right now: every place is taken";
        f.not_found.insert("mill", NotFound::NotNow(why.into()));
    };
    assert_eq!(
        aimed(not_now),
        "design mill could not be reached right now: every place is taken"
    );
    let not_readable = |f: &mut Finds| {
        f.members.as_mut().unwrap().not_readable = vec!["mill".into()];
        f.not_found
            .insert("mill", NotFound::NotHere("not yours".into()));
    };
    assert_eq!(aimed(not_readable), "not yours");
}

#[test]
fn a_call_to_every_design_ends_with_its_clock_and_names_what_it_did_not_reach() {
    let log = Log::default();
    let hub = hub(&log);
    let not_reached = |reply: &Value| -> Vec<(String, bool)> {
        let of = reply["not_reached"].as_array().unwrap().iter();
        of.map(|n| {
            (
                n["design"].as_str().unwrap().to_string(),
                n["started"].as_bool().unwrap(),
            )
        })
        .collect()
    };
    // A clock that is over before the hub's own turn: the hub is read all the same.
    let program = Stands::new(&log)
        .program()
        .allowing_every_design(Duration::ZERO);
    let facts = on_a_hub(&log).facts();
    let reply = data(call(&program, &hub, ("look", json!({})), &hosted(), &facts).0);
    assert_eq!(reply["by_design"]["H"]["here"], "H");
    assert_eq!(
        not_reached(&reply),
        [("dam".to_string(), false), ("mill".to_string(), false)]
    );
    assert_eq!(taken(&log), Vec::<String>::new(), "none was asked for");
    assert!(!facts.stop.is_raised(), "the clock is not the client");

    // One that ends while the hub is read: its turn had begun.
    let program = Stands::new(&log)
        .program()
        .allowing_every_design(Duration::from_millis(30));
    let facts = on_a_hub(&log).facts();
    let reply = data(call(&program, &hub, ("read_on", json!({})), &hosted(), &facts).0);
    assert_eq!(not_reached(&reply)[0], ("H".to_string(), true));

    // A member not open in time.
    let program = Stands::new(&log).program();
    let mut finds = on_a_hub(&log);
    let late = NotFound::NotInTime("still opening".into());
    finds.not_found.insert("dam", late);
    let reply = data(
        call(
            &program,
            &hub,
            ("look", json!({})),
            &hosted(),
            &finds.facts(),
        )
        .0,
    );
    assert_eq!(not_reached(&reply), [("dam".to_string(), true)]);
}

#[test]
fn every_designs_replies_are_held_to_one_size_by_each_shortening_its_own() {
    let log = Log::default();
    let program = Stands::new(&log).program();
    let many: Vec<String> = (0..60).map(|n| format!("req:number-{n:02}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let finds = Finds::hub(
        [
            Open::holding("dam", &["req:x"], &log),
            Open::holding("mill", &many, &log),
        ],
        &log,
    );
    let sent = json!({"budget_chars": 3000});
    let reply = data(
        call(
            &program,
            &hub(&log),
            ("look", sent),
            &hosted(),
            &finds.facts(),
        )
        .0,
    );
    assert!(tools::answer::budget::chars_of(&reply) <= 3000, "{reply}");
    let rows = |id: &str| reply["by_design"][id]["rows"].as_array().unwrap().len();
    assert_eq!((rows("H"), rows("dam")), (1, 1), "the short ones are whole");
    assert!((1..60).contains(&rows("mill")), "asked again at its share");

    // One member is held to the size too, with what the hub adds to its reply counted.
    let finds = Finds::hub([Open::holding("mill", &many, &log)], &log);
    let sent = json!({"budget_chars": 1500, "member": "mill"});
    let reply = data(
        call(
            &program,
            &hub(&log),
            ("look", sent),
            &hosted(),
            &finds.facts(),
        )
        .0,
    );
    assert!(tools::answer::budget::chars_of(&reply) <= 1500, "{reply}");
    assert!(!reply["rows"].as_array().unwrap().is_empty());
}

#[test]
fn a_search_of_every_design_is_one_list() {
    let log = Log::default();
    let program = Stands::new(&log).program();
    let sent = json!({"query": "any", "limit": 2});
    let facts = on_a_hub(&log).facts();
    let reply = data(
        call(
            &program,
            &hub(&log),
            ("search_design", sent),
            &hosted(),
            &facts,
        )
        .0,
    );
    let hits: Vec<&str> = reply["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["node_id"].as_str().unwrap())
        .collect();
    assert_eq!(hits, ["req:hub", "mill:req:bb"], "by score, the ids marked");
    assert_eq!(reply["hits_withheld"], 2);
    assert_eq!(reply["designs_searched"], json!(["H", "dam", "mill"]));
}

/// The stand-in finder fails the test when a second design is asked for while one is held, so this holds that a member is
/// let go before its walk is carried on.
#[test]
fn a_walk_is_carried_on_from_the_hub_and_from_a_member_with_none_held_meanwhile() {
    let log = Log::default();
    let program = Stands {
        rest_on_others: vec!["mill"],
        ..Stands::new(&log)
    }
    .program();
    let walk = |member: Option<&str>, seeds: &str| {
        let mut sent = json!({ "seeds": seeds });
        if let Some(member) = member {
            sent["member"] = json!(member);
        }
        let facts = on_a_hub(&log).facts();
        call(
            &program,
            &hub(&log),
            ("propagate_from", sent),
            &hosted(),
            &facts,
        )
        .0
    };
    let reply = data(walk(Some("H"), "req:hub"));
    assert_eq!(
        (&reply["here"], &reply["crossings"]),
        (&json!("H"), &json!(["dam", "mill"]))
    );
    taken(&log);

    let reply = data(walk(Some("mill"), "req:a"));
    assert_eq!(reply["crossings"], json!(["dam", "mill"]));
    assert_eq!(reply["beside"], "read for mill");
    let asked = taken(&log);
    assert!(asked.contains(&"set out in mill beside \"read for mill\"".to_string()));

    let every = data(walk(None, "req:a"));
    assert_eq!(
        every["by_design"]["dam"]["crossings"],
        json!(["dam", "mill"])
    );

    assert_eq!(refused(walk(Some("mill"), "broken")), "the walk broke");
    let every = data(walk(None, "broken"));
    assert_eq!(every["by_design"]["dam"]["error"], "the walk broke");
}

#[test]
fn what_a_designs_reasoning_rests_on_elsewhere_is_beside_what_its_call_reads_and_writes() {
    let log = Log::default();
    let program = Stands {
        rest_on_others: vec!["H", "mill"],
        ..Stands::new(&log)
    }
    .program();
    let hub = hub(&log);
    let run = |name, sent| {
        data(
            call(
                &program,
                &hub,
                (name, sent),
                &hosted(),
                &on_a_hub(&log).facts(),
            )
            .0,
        )
    };
    let every = run("look", json!({}));
    let by = &every["by_design"];
    assert_eq!(by["H"]["beside"], "read for H");
    assert_eq!(by["mill"]["beside"], "read for mill");
    assert_eq!(by["dam"]["beside"], Value::Null);
    taken(&log);

    let named = json!({"id": "req:new", "text": "xref:dam:req:x"});
    assert_eq!(run("write", named)["beside"], "read for H");
    let asked = taken(&log);
    assert_eq!(asked[..2], ["the write names others", "read for H"]);

    // The search says nothing of any reasoning, so nothing is read for it.
    run("search_design", json!({"query": "any"}));
    assert!(!taken(&log).iter().any(|what| what.starts_with("read for")));
}

#[test]
fn where_no_hub_is_served_the_call_runs_on_the_one_design_and_says_so() {
    let log = Log::default();
    let program = Stands::new(&log).program();
    let hub = hub(&log);
    let mut facts = Finds {
        here: "H",
        ..Finds::default()
    }
    .facts();
    facts.hub_not_served = Some("it was started so");
    let run = |sent| call(&program, &hub, ("look", sent), &hosted(), &facts).0;
    let reply = data(run(json!({})));
    let note = reply["view_note"].as_str().unwrap();
    assert!(note.contains("it was started so") && note.contains("design H alone"));
    data(run(json!({"member": "H"})));
    assert!(refused(run(json!({"member": "mill"}))).contains("it was started so"));

    // And with no list of members at all, `member` is refused.
    let alone = Finds::default().facts();
    let sent = json!({"member": "mill"});
    for connection in [hosted(), own_machine()] {
        let (answer, _) = call(&program, &hub, ("look", sent.clone()), &connection, &alone);
        assert!(refused(answer).contains("aims a call at one design of a hub"));
    }
}

/// What the designs say of one another is read once for a call, before any design it is aimed at is held, and handed to each
/// design it runs on; no other tool has it read.
#[test]
fn what_the_designs_say_of_one_another_is_read_once_and_handed_to_every_design() {
    let log = Log::default();
    let program = Stands::new(&log).program();
    let run = |tool: &'static str, sent: Value, facts| {
        data(call(&program, &hub(&log), (tool, sent), &hosted(), &facts).0)
    };
    let read = |log: &Log| {
        let asked = taken(log);
        let held = asked.iter().position(|what| what.starts_with("find "));
        let places = asked.iter().position(|what| what.starts_with("places"));
        let count = asked
            .iter()
            .filter(|what| what.starts_with("places"))
            .count();
        assert!(
            places.is_none() || held.is_none() || places < held,
            "{asked:?}"
        );
        count
    };
    let every = run("loop_status", json!({}), on_a_hub(&log).facts());
    for design in ["H", "dam", "mill"] {
        assert_eq!(every["by_design"][design]["hub"], "H", "{every}");
        assert_eq!(every["by_design"][design]["here"], design, "{every}");
    }
    assert_eq!(read(&log), 1);
    let one = run(
        "loop_status",
        json!({"member": "mill"}),
        on_a_hub(&log).facts(),
    );
    assert_eq!((&one["here"], &one["hub"]), (&json!("mill"), &json!("H")));
    assert_eq!(read(&log), 1);
    run("look", json!({}), on_a_hub(&log).facts());
    assert_eq!(read(&log), 0);
    // What is open in each design is read once more, on the hub alone.
    let across = |sent: Value| {
        run("loop_status", sent, on_a_hub(&log).facts());
        let asked = taken(&log);
        asked.iter().filter(|what| *what == "open across").count()
    };
    assert_eq!(across(json!({"member": "H"})), 1);
    assert_eq!(across(json!({"member": "mill"})), 0);
    assert_eq!(across(json!({})), 1);
    // What ties a hub's designs together is asked of the hub's own design alone.
    let tied = |sent: Value| {
        run("loop_status", sent, on_a_hub(&log).facts());
        let asked = taken(&log);
        asked
            .into_iter()
            .filter(|what| what.starts_with("tied"))
            .collect::<Vec<_>>()
    };
    assert_eq!(tied(json!({"member": "H"})), ["tied, asked from H"]);
    assert_eq!(tied(json!({"member": "mill"})), [""; 0]);
    assert_eq!(tied(json!({})), ["tied, asked from H"]);
    // It stands once, beside the designs' replies, also where these are held to a size.
    for sent in [json!({}), json!({"budget_chars": 1})] {
        let every = run("loop_status", sent, on_a_hub(&log).facts());
        assert_eq!(every["open_now"], "of every design", "{every}");
        assert!(!every["by_design"].to_string().contains("of every design"));
    }
    // Where no other design is reached, the tool is handed nothing.
    let alone = Finds {
        here: "H",
        ..Finds::default()
    };
    assert_eq!(
        run("loop_status", json!({}), alone.facts())["hub"],
        Value::Null
    );
}

/// What a page is drawn from is read when its handler asks for it, of the design the call runs on, and by no other call.
#[test]
fn a_picture_is_read_when_the_handler_asks_and_not_before() {
    let log = Log::default();
    let program = Stands::new(&log).program();
    let pictures = |sent: Value| {
        let facts = on_a_hub(&log).facts();
        let answer = call(&program, &hub(&log), ("draw", sent), &hosted(), &facts).0;
        let asked = taken(&log).into_iter();
        let read = asked.filter(|what| what.starts_with("a picture"));
        (answer, read.collect::<Vec<_>>())
    };
    let (answer, read) = pictures(json!({"member": "mill", "id": "it"}));
    assert_eq!(data(answer)["drawn"], "mill");
    assert_eq!(read, ["a picture of mill, standing false"]);
    // How each design stands is read when the handler asks for that too.
    let (_, read) = pictures(json!({"member": "mill", "id": "how it stands"}));
    assert_eq!(read, ["a picture of mill, standing true"]);
    let (_, read) = pictures(json!({"member": "mill"}));
    assert!(read.is_empty(), "{read:?}");
}

/// What a write made is looked for in the hub's other designs once the one it wrote to is let go, and the reply names it by
/// the ids the rest of the reply has. A write that made nothing new, a check only and a refusal have nobody asked, and
/// neither does a write where no other design is reached.
#[test]
fn what_a_write_made_is_looked_for_in_the_other_designs_once_its_own_is_let_go() {
    let log = Log::default();
    let program = Stands::new(&log).program();
    let hub = hub(&log);
    let write = |sent: Value, finds: Finds| {
        let (answer, _) = call(&program, &hub, ("write", sent), &hosted(), &finds.facts());
        (answer, taken(&log))
    };
    let looked = |log: &[String]| log.iter().any(|what| what.starts_with("what others"));

    let new = json!({"id": "mill:req:new", "text": "yes"});
    let (answer, asked) = write(new, on_a_hub(&log));
    let field = &data(answer)["held_elsewhere"];
    assert_eq!(field["records"][0]["written"], "mill:req:new", "{field}");
    assert_eq!(field["records"][0]["other_design"], "dam");
    assert_eq!(field["records"][0]["other_id"], "req:same");
    let last = &asked[asked.len() - 3..];
    assert_eq!(
        last,
        [
            "followed mill",
            "let go mill",
            "what others than mill hold, from H"
        ]
    );

    let (answer, asked) = write(
        json!({"id": "req:of-the-hub", "text": "yes"}),
        on_a_hub(&log),
    );
    let field = &data(answer)["held_elsewhere"];
    assert_eq!(field["records"][0]["written"], "req:of-the-hub");
    assert_eq!(asked.last().unwrap(), "what others than H hold, from H");

    // The same record again is no new one.
    let (answer, asked) = write(
        json!({"id": "req:of-the-hub", "text": "still"}),
        on_a_hub(&log),
    );
    assert_eq!(data(answer).get("held_elsewhere"), None);
    assert!(!looked(&asked));
    let check = json!({"id": "req:another", "text": "yes", "check_only": true});
    assert!(!looked(&write(check, on_a_hub(&log)).1));
    assert!(!looked(
        &write(json!({"id": "req:another", "text": "no"}), on_a_hub(&log)).1
    ));
    let alone = Finds {
        here: "H",
        ..Finds::default()
    };
    assert!(!looked(
        &write(json!({"id": "req:alone", "text": "yes"}), alone).1
    ));
}
