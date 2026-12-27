//! `mint_seat` answers as reflow2 0.105.0's does (`claims_tools.rs`, `mint_seat`; detailed design 11; build 6 of 8,
//! step 5): a seat that names the machine and the process, of its own at each call, what to do with it, and whether
//! a claim carrying it can be followed, read from the caller's facts (interface 9, section 2).

use graph::Design;
use serde_json::Value;
use tools::answer::{Answer, Reply};
use tools::served::{Files, Given, Session};

fn mint(session: Session) -> Value {
    let design = Design::in_memory(
        graph::settings(schema::the_schema()),
        "6666666666666666",
        "seats",
    )
    .unwrap();
    let views =
        views::Views::register(&design, kinds::common::definitions::view_definitions()).unwrap();
    let index = search::Search::attach(
        &design,
        kinds::common::definitions::search_definitions(),
        &search::IndexPlace::Memory,
        views.clone(),
    )
    .unwrap();
    let identity = design.identity();
    let given = Given {
        args: serde_json::Map::new(),
        design: &identity,
        views: &views,
        search: &index,
        budget_chars: None,
        files: Files::Served,
        today: "2026-12-18".into(),
        transport: tools::arguments::Transport::Session,
        session,
    };
    let Some(tools::served::Handler::Reads(handler)) =
        tools::served_tool("mint_seat").map(|t| t.handler)
    else {
        panic!("mint_seat is a served tool that reads");
    };
    match handler(&given, &design.view()) {
        Answer::Reply(Reply::Data(map)) => Value::Object(map),
        other => panic!("{other:?}"),
    }
}

/// reflow2's words for a seat a process serving many sessions mints, but for `claim_report`, which flo2-core does
/// not keep; `release_claim` is named, served since build 7, step 6.
const UNOBSERVABLE: &str = "UNOBSERVABLE for this seat, and a claim carrying it will read `unknown` rather than \
     `live`. This server serves many sessions, and nothing ties a minted seat to your connection — so it cannot tell \
     that you have gone. `unknown` is never read as free, so a claim you leave behind still makes a colleague pause; \
     it will not clear itself. RELEASE IT YOURSELF with release_claim when you are done, because here that is the \
     only thing that clears a claim.";

/// reflow2's words for a seat a process serving one session mints, word for word.
const TRACKED: &str = "Tracked. This process serves exactly this session, so a claim carrying this seat reads `live` \
     while the session is running and `gone` once it is not — including if it crashes rather than exits cleanly.";

#[test]
fn a_seat_names_the_machine_and_the_process_and_is_new_at_each_call() {
    let session = || Session {
        machine: "a-machine".into(),
        ..Session::default()
    };
    let one = mint(session());
    let two = mint(session());
    let prefix = format!("a-machine:{}:", std::process::id());
    for reply in [&one, &two] {
        let seat = reply["seat"].as_str().unwrap();
        let mint = seat
            .strip_prefix(&prefix)
            .unwrap_or_else(|| panic!("{seat}"));
        assert!(
            mint.len() == 8 && mint.chars().all(|c| c.is_ascii_hexdigit()),
            "{seat}"
        );
    }
    assert_ne!(one["seat"], two["seat"]);
    let keys: Vec<&String> = one.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["carry_it", "liveness_of_this_seat", "seat"]);
}

#[test]
fn whether_a_claim_can_be_followed_is_read_from_the_callers_facts() {
    let alone = mint(Session::default());
    assert_eq!(alone["liveness_of_this_seat"], TRACKED);
    let shared = mint(Session {
        serves_many: true,
        ..Session::default()
    });
    assert_eq!(shared["liveness_of_this_seat"], UNOBSERVABLE);
}

/// A reply names no tool that is not served (interface 10, rule 7): `claim_region` and `release_claim`, served
/// since build 7, step 6, are named in reflow2's words; `claim_report`, which is not kept, is not.
#[test]
fn the_reply_names_no_tool_not_served() {
    let reply = mint(Session {
        serves_many: true,
        ..Session::default()
    });
    let text = reply.to_string();
    for name in ["claim_region", "release_claim", "claim_report"] {
        assert_eq!(
            text.contains(name),
            tools::served_tool(name).is_some(),
            "{name} in {text}"
        );
    }
    assert_eq!(
        reply["carry_it"],
        "Pass this as `seat` on claim_region for the rest of this session. Minting a fresh one per call is the \
         failure mode this prevents."
    );
}
