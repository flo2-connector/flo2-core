//! `get_skill`, `get_instructions`, `describe_schema` asked about one tool, and the opening text, beside reflow2
//! 0.105.0's (build 6 of 8, step 3; detailed design 10, section 8; detailed design 11, section 8).
//!
//! `captured/skills_and_instructions.json` holds two designs reflow2 made in memory on 2026-12-18, each exported
//! before any call, and its reply or refusal to every call made on it, in order; and the text reflow2 answered a new
//! connection with, on a design held in memory and on one in a folder. A skill's body and the instructions' text are
//! left out of the file and their lengths kept: flo2-core's texts are reflow2's with the documented changes, which
//! `crates/skills/tests/the_documented_changes.rs` holds.
//!
//! - A design with nobody and no lessons: each kept skill by its name, by reflow2's slash commands and other names,
//!   names refused (a command that is no skill, a name that is no skill, an empty one, one in capitals, and two skills
//!   reflow2 serves and flo2-core does not keep); `describe_schema` about three tools, brief and full; and the
//!   opening instructions whole, by section, a section that is not there, an empty one, and held to five sizes.
//! - A design with two people and an automated agent, and lessons: facts and rules naming `root-cause`, `get_node`,
//!   `jot` and `onboarding` in their `steps`, one with an end date, one with a statement past 600 characters, two of
//!   one day, a rule with no date, and forty for `jot`, more than a reply of 30,000 characters holds beside its text;
//!   asked the same skills and tools, and `root-cause` and `jot` held to several sizes.
//!
//! Here each export is imported and each call made. Every reply must be reflow2's but for what flo2-core says
//! otherwise, each a named difference (interface 10, section 8; interface 16, section 5):
//!
//! - the skills served are the twenty kept and flo2-core's own, build-gate since step 9: a refusal lists them, and a skill
//!   reflow2 serves that flo2-core does not keep is refused;
//! - onboarding is served as where-does-it-go, and answered as `onboarding` too, and ci-gate as build-gate, answered
//!   as `ci-gate` too; a lesson filed under `onboarding` is given at where-does-it-go;
//! - a text, its summary, its description and its line in the opening text are flo2-core's, held to reflow2's by the
//!   documented changes; and the lessons beside a text are withheld from the end of their ranking at the same size
//!   asked, so how many are shown follows from the text's length;
//! - the instructions do not list reflow2's section for a terminal command (choice S3), and their note names
//!   `get_skill` alone;
//! - `describe_schema` gives a tool's lessons as records in both forms, says they are given there and not in the
//!   tool list, and names `create_node` where reflow2 names `add_design_rule`;
//! - the opening text has no line on a reminder at the end of a session, its skills' heading names no tool that is
//!   not kept, and its skills are the ones served, in flo2-core's order, its own last.

use std::collections::BTreeMap;

use graph::{ReadCounter, ReadKind};
use serde_json::{Map, Value, json};
use tools::answer::budget::DEFAULT_REPLY_BUDGET_CHARS;
use tools::answer::{Answer, Reply};
use tools::arguments::{Transport, check, refusal};
use tools::assemble::Assembled;
use tools::list::captured_entry;
use tools::served::{Files, Given, Handler, Session};
use tools::served_tool;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{captured, difference, imported, masked};

const CAPTURED: &str = include_str!("captured/skills_and_instructions.json");

/// reflow2's names for the skills it serves that flo2-core serves under another.
const SERVED_HERE_AS: &[(&str, &str)] = &[
    ("onboarding", "where-does-it-go"),
    ("ci-gate", "build-gate"),
];

/// reflow2's line on a reminder at the end of a session, which is not carried (detailed design 12).
const NUDGE: &str = " REFLOW2 HAS NOT INSTALLED A SESSION-END NUDGE here (your harness may have its own): call \
                     `loop_status` before you finish a session that changed the design.";

/// What one call answered, and how it read the design.
struct Asked {
    answer: Result<Value, String>,
    /// Whole types read.
    types_read: u64,
    /// Every read ask.
    reads: u64,
}

/// One call, as the call path makes it: the argument check, then the handler on a view of the design. `files` is
/// the way of running: `Files::NotServed` is hosted.
fn ask(open: &Assembled, tool: &str, args: &Value, files: Files) -> Asked {
    let mut args: Map<String, Value> = args.as_object().cloned().unwrap();
    let entry = captured_entry(tool).unwrap();
    let violations = check(&entry.input_schema, &args);
    if !violations.is_empty() {
        return Asked {
            answer: Err(refusal(tool, &violations, Transport::Session)),
            types_read: 0,
            reads: 0,
        };
    }
    let budget_chars = args.remove("budget_chars").and_then(|v| v.as_u64());
    let identity = open.design().identity();
    let given = Given {
        args,
        design: &identity,
        views: open.views(),
        search: open.search(),
        budget_chars,
        files,
        today: "2026-12-18".into(),
        transport: Transport::Session,
        session: Session::default(),
    };
    let counter = ReadCounter::new();
    let Handler::Reads(handler) = served_tool(tool).unwrap().handler else {
        panic!("{tool} reads");
    };
    let answer = match handler(&given, &open.design().view().with_counter(counter.clone())) {
        Answer::Reply(Reply::Data(map)) => Ok(Value::Object(map)),
        Answer::Reply(Reply::Prose(text)) => Ok(json!({ "text": text })),
        Answer::Refusal(w)
        | Answer::BadArguments(w)
        | Answer::BadArgumentsWithData(w, _)
        | Answer::NotAllowed(w)
        | Answer::Failure(w) => Err(w),
    };
    Asked {
        answer,
        types_read: counter.get(ReadKind::RecordsOfType),
        reads: counter.total(),
    }
}

/// The skills served, by name, in flo2-core's order: the twenty kept, then its own.
fn served_skills() -> Vec<&'static str> {
    skills::NAMES.to_vec()
}

/// flo2-core's name for a skill reflow2 served under the name `theirs`.
fn here_as(theirs: &str) -> &str {
    SERVED_HERE_AS
        .iter()
        .find(|(t, _)| *t == theirs)
        .map_or(theirs, |(_, ours)| ours)
}

/// reflow2's refusal of a name as flo2-core says it: the skills it lists are those served here.
fn refusal_here(asked: &str, theirs: Option<&str>) -> String {
    let lead = theirs
        .map(|t| t.split("This server carries ").next().unwrap().to_string())
        .unwrap_or_else(|| format!("no skill named '{asked}'. "));
    let served = served_skills();
    format!(
        "{lead}This server carries {}: {}",
        served.len(),
        served.join(", ")
    )
}

/// reflow2's reference copy of a text, as `crates/skills/tests/reflow2-0.105.0` holds it.
fn reflow2s_text(path: &str) -> String {
    let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../skills/tests/reflow2-0.105.0")
        .join(path);
    std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()))
}

/// A text of reflow2's as reflow2 serves it on a person's own machine, where the captures were made: each marked
/// block's local lines, the markers and the hosted lines gone (reflow2's `skill_variants.rs`). Of the texts kept,
/// only ci-gate holds a marked block, in reflow2's text and in flo2-core's, build-gate.
fn served_locally(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut hosted_side = false;
    for line in text.split_inclusive('\n') {
        match line.trim_end_matches(['\n', '\r']) {
            "<!-- reflow2:local -->" | "<!-- reflow2:end -->" => hosted_side = false,
            "<!-- reflow2:hosted -->" => hosted_side = true,
            _ if !hosted_side => out.push_str(line),
            _ => {}
        }
    }
    out
}

/// Every lesson reflow2 gave whole on a design, by id, from the calls not held to a size: the rows ours are held to
/// where the same call of reflow2's did not show them.
fn lessons_given(design: &Value) -> BTreeMap<String, Value> {
    let mut by_id = BTreeMap::new();
    for c in design["calls"].as_array().unwrap() {
        if c["args"].get("budget_chars").is_some() {
            continue;
        }
        if let Some(items) = c["reply"]["lessons"]["items"].as_array() {
            for item in items {
                by_id.insert(item["id"].as_str().unwrap().to_string(), item.clone());
            }
        }
    }
    by_id
}

/// The ranking a lessons block holds: the ids shown, then those withheld.
fn ranking(block: &Value) -> Vec<String> {
    let shown = block["items"].as_array().cloned().unwrap_or_default();
    let withheld = block["withheld_ids"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    shown
        .iter()
        .map(|i| i["id"].clone())
        .chain(withheld)
        .map(|id| id.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn each_skill_is_served_under_its_names_as_reflow2_serves_it() {
    let captured = captured(CAPTURED);
    let mut compared = BTreeMap::<&str, usize>::new();
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        let given_rows = lessons_given(d);
        for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
            if c["tool"] != "get_skill" {
                continue;
            }
            let label = c["label"].as_str().unwrap();
            let at = format!("{name}, call {i} ({label})");
            let asked = c["args"]["name"].as_str().unwrap();
            let ours = ask(&open, "get_skill", &c["args"], Files::Served);
            let skill = skills::find(asked);
            // A name refused by reflow2, or served by it and not here: refused, listing the skills served here,
            // before the design is read.
            let Some(skill) = skill else {
                let theirs = c["refused"].as_str();
                assert_eq!(ours.answer, Err(refusal_here(asked, theirs)), "{at}");
                assert_eq!(ours.reads, 0, "{at}: refused before the design is read");
                *compared.entry("refused").or_default() += 1;
                continue;
            };
            let theirs = c["reply"].clone();
            assert!(theirs.is_object(), "{at}: reflow2 served it: {c}");
            let ours = ours.answer.unwrap_or_else(|w| panic!("{at} refused: {w}"));
            // The texts: flo2-core's own, and reflow2's from its reference copy, each the text it is served from.
            let reflow2s = served_locally(&reflow2s_text(&format!(
                "skills/{}/SKILL.md",
                theirs["name"].as_str().unwrap()
            )));
            assert_eq!(theirs["body_bytes"], json!(reflow2s.len()), "{at}");
            for field in ["summary", "description", "audience"] {
                assert!(
                    reflow2s.contains(theirs[field].as_str().unwrap()),
                    "{at}: reflow2's {field}"
                );
                assert!(
                    skill.body.contains(ours[field].as_str().unwrap()),
                    "{at}: our {field}"
                );
            }
            // Served on a person's own machine, as the captures were: a marked block reads its local side.
            assert_eq!(ours["body"], json!(served_locally(skill.body)), "{at}");
            // Then every other field is reflow2's, said as flo2-core says it.
            let mut expected = theirs.clone();
            replay::AsHere::new().named_as_here(&mut expected);
            let e = expected.as_object_mut().unwrap();
            e.remove("body_bytes");
            for field in ["summary", "description", "audience", "body"] {
                e.insert(field.into(), ours[field].clone());
            }
            e.insert(
                "name".into(),
                json!(here_as(theirs["name"].as_str().unwrap())),
            );
            if asked == skill.name {
                e.remove("requested_as");
            } else {
                e.insert("requested_as".into(), json!(asked));
            }
            if let (Some(theirs_block), Some(ours_block)) =
                (theirs.get("lessons"), ours.get("lessons"))
            {
                // The same lessons in the same ranking, each row reflow2's, withheld from the end at the size asked.
                assert_eq!(ranking(ours_block), ranking(theirs_block), "{at}");
                // Each row is the one reflow2 showed in the same call, or, where its longer text left that row out,
                // the one it showed whole.
                let same_call: BTreeMap<&str, &Value> = theirs_block["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|i| (i["id"].as_str().unwrap(), i))
                    .collect();
                for item in ours_block["items"].as_array().unwrap() {
                    let id = item["id"].as_str().unwrap();
                    let row = same_call.get(id).copied().or_else(|| given_rows.get(id));
                    assert_eq!(Some(item), row, "{at}");
                }
                let budget = c["args"]["budget_chars"]
                    .as_u64()
                    .map_or(DEFAULT_REPLY_BUDGET_CHARS, |b| usize::try_from(b).unwrap());
                let shown = ours_block["items"].as_array().unwrap().len();
                assert!(
                    shown == 0 || serde_json::to_string(&ours).unwrap().chars().count() <= budget,
                    "{at}: held to {budget}"
                );
                let total = ranking(theirs_block).len();
                let mut block = theirs_block.clone();
                let b = block.as_object_mut().unwrap();
                b.insert(
                    "note".into(),
                    json!(
                        theirs_block["note"]
                            .as_str()
                            .unwrap()
                            .replace("`onboarding` step", "`where-does-it-go` step")
                    ),
                );
                b.insert("items".into(), ours_block["items"].clone());
                if shown < total {
                    let withheld = &ranking(ours_block)[shown..];
                    b.insert("shown".into(), json!(shown));
                    b.insert("total".into(), json!(total));
                    b.insert("withheld_ids".into(), json!(withheld));
                    b.insert(
                        "withheld_note".into(),
                        json!(format!(
                            "WITHHELD TO FIT budget_chars {budget}: {} of the {total} in `items`, whole, from the \
                             end of the ranking, so {shown} are shown. Nothing else in this reply was cut. Read one \
                             with get_node on its id, or ask again with a larger budget_chars.",
                            total - shown
                        )),
                    );
                } else {
                    for k in ["shown", "total", "withheld_ids", "withheld_note"] {
                        b.remove(k);
                    }
                }
                e.insert("lessons".into(), block);
                *compared.entry("with lessons").or_default() += 1;
            }
            if let Some(d) = difference(&masked(ours.clone()), &masked(expected), &at) {
                panic!("{d}");
            }
            *compared.entry("served").or_default() += 1;
        }
    }
    // Every captured call was compared: on each design 29 served and 9 refused, and on the second seven more held
    // to a size; 17 of them with lessons.
    assert_eq!(
        compared,
        BTreeMap::from([("refused", 18), ("served", 65), ("with lessons", 17)])
    );
}

#[test]
fn a_skill_reads_the_lens_and_the_lessons_and_nothing_more() {
    let captured = captured(CAPTURED);
    let d = &captured["designs"][1];
    let open = imported(&captured["stamp"], &d["export"]);
    // Three whole types: the facts and the rules for the lessons, as reflow2 reads them, and the contributors for
    // the lens beside the text, as reflow2 reads them for it; and one ask of each of the three contributors, whether
    // it was withdrawn (the owner's word of 2026-12-23).
    let asked = ask(
        &open,
        "get_skill",
        &json!({"name": "root-cause"}),
        Files::Served,
    );
    assert!(asked.answer.is_ok());
    assert_eq!((asked.types_read, asked.reads), (3, 3 + 3));
    // `describe_schema` about one tool reads the two for the lessons.
    let asked = ask(
        &open,
        "describe_schema",
        &json!({"tool": "get_node"}),
        Files::Served,
    );
    assert!(asked.answer.is_ok());
    assert_eq!((asked.types_read, asked.reads), (2, 2));
    // The instructions read nothing of the design.
    let asked = ask(&open, "get_instructions", &json!({}), Files::Served);
    assert!(asked.answer.is_ok());
    assert_eq!(asked.reads, 0);
}

#[test]
fn hosted_and_local_each_skill_reads_its_own_side() {
    let captured = captured(CAPTURED);
    let open = imported(&captured["stamp"], &captured["designs"][0]["export"]);
    for name in served_skills() {
        let skill = skills::find(name).unwrap();
        for (files, side) in [
            (Files::Served, skills::Served::Local),
            (Files::ReadOnly, skills::Served::Local),
            (Files::NotServed, skills::Served::Hosted),
        ] {
            let reply = ask(&open, "get_skill", &json!({"name": name}), files)
                .answer
                .unwrap();
            assert_eq!(reply["body"], json!(skill.served_body(side)), "{name}");
        }
    }
    // build-gate is the one text with a marked line, served since step 9 of build 6 under both its names: how the
    // committed export is made differs on a person's own machine and on a server run for others.
    let skill = skills::find("build-gate").unwrap();
    assert_ne!(
        skill.served_body(skills::Served::Local),
        skill.served_body(skills::Served::Hosted)
    );
    for asked in ["build-gate", "/build-gate", "ci-gate", "/ci-gate"] {
        for (files, side) in [
            (Files::Served, skills::Served::Local),
            (Files::NotServed, skills::Served::Hosted),
        ] {
            let reply = ask(&open, "get_skill", &json!({"name": asked}), files)
                .answer
                .unwrap();
            assert_eq!(reply["name"], "build-gate", "{asked}");
            assert_eq!(reply["body"], json!(skill.served_body(side)), "{asked}");
        }
    }
}

/// reflow2's reply to `get_instructions` as flo2-core gives it: its text and its sizes are flo2-core's, the terminal
/// section is not listed, the note names `get_skill` alone, and a section whose heading names the program is named with
/// flo2-core's name.
fn instructions_here(theirs: &Value) -> Value {
    let sections = skills::sections();
    let pointer = skills::pointer_section();
    let bytes_of = |slug: &str| -> Option<usize> {
        sections
            .iter()
            .chain([&pointer])
            .find(|s| s.slug == slug)
            .map(|s| s.body.len())
    };
    let body_of = |slug: &str| -> String {
        sections
            .iter()
            .chain([&pointer])
            .find(|s| s.slug == slug)
            .map(|s| s.body.clone())
            .unwrap()
    };
    let mut named = theirs.clone();
    replay::AsHere::new().named_as_here(&mut named);
    let theirs = &named;
    let total = skills::INSTRUCTIONS.len();
    let reflow2s_total = theirs["total_bytes"].as_u64().unwrap().to_string();
    let mut v = theirs.clone();
    let o = v.as_object_mut().unwrap();
    let manifest: Vec<Value> = theirs["sections"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["section"] != "vscode-terminal-route")
        .map(|s| {
            let mut s = s.clone();
            let bytes = bytes_of(s["section"].as_str().unwrap()).expect("the same sections");
            s["bytes"] = json!(bytes);
            s
        })
        .collect();
    o.insert("sections".into(), json!(manifest));
    o.insert("total_bytes".into(), json!(total));
    let instructions = match (theirs.get("instructions_bytes"), theirs["section"].as_str()) {
        (None, _) => Value::Null,
        (Some(_), None) => json!(skills::INSTRUCTIONS),
        (Some(_), Some(slug)) => json!(body_of(slug)),
    };
    o.remove("instructions_bytes");
    let returned = instructions.as_str().map_or(0, str::len);
    o.insert("instructions".into(), instructions);
    o.insert("returned_bytes".into(), json!(returned));
    if let Some(note) = theirs["note"].as_str() {
        o.insert(
            "note".into(),
            json!(note.replace("come from list_skills / get_skill.", "come from get_skill.")),
        );
    }
    if let Some(budget) = o.get_mut("budget") {
        budget["full_chars"] = json!(total);
        let note = budget["note"].as_str().unwrap().replace(
            &format!("are {reflow2s_total} characters"),
            &format!("are {total} characters"),
        );
        budget["note"] = json!(note);
    }
    v
}

#[test]
fn the_instructions_are_served_as_reflow2_serves_them() {
    let captured = captured(CAPTURED);
    let d = &captured["designs"][0];
    let open = imported(&captured["stamp"], &d["export"]);
    // The reference copy is what reflow2 served.
    let reflow2s = reflow2s_text("AGENTS.md");
    let mut compared = 0;
    for (i, c) in d["calls"].as_array().unwrap().iter().enumerate() {
        if c["tool"] != "get_instructions" {
            continue;
        }
        let at = format!("call {i} ({})", c["label"].as_str().unwrap());
        let ours = ask(&open, "get_instructions", &c["args"], Files::Served);
        assert_eq!(ours.reads, 0, "{at}: nothing of the design is read");
        if let Some(Value::String(words)) = c.get("refused") {
            // The sections are the same, so the refusal is reflow2's word for word, but for the program's name.
            assert_eq!(ours.answer, Err(replay::said_as_here(words)), "{at}");
        } else {
            let theirs = &c["reply"];
            assert_eq!(theirs["total_bytes"], json!(reflow2s.len()), "{at}");
            let ours = ours.answer.unwrap_or_else(|w| panic!("{at} refused: {w}"));
            if let Some(d) = difference(&ours, &instructions_here(theirs), &at) {
                panic!("{d}");
            }
        }
        compared += 1;
    }
    assert_eq!(compared, 13);
}

#[test]
fn describe_schema_gives_a_tools_lessons_as_reflow2_ranks_them() {
    let captured = captured(CAPTURED);
    let mut compared = 0;
    for d in captured["designs"].as_array().unwrap() {
        let name = d["design"].as_str().unwrap();
        let open = imported(&captured["stamp"], &d["export"]);
        let calls = d["calls"].as_array().unwrap();
        for (i, c) in calls.iter().enumerate() {
            if c["tool"] != "describe_schema" {
                continue;
            }
            let at = format!("{name}, call {i} ({})", c["label"].as_str().unwrap());
            let tool = c["args"]["tool"].as_str().unwrap();
            let ours = ask(&open, "describe_schema", &c["args"], Files::Served)
                .answer
                .unwrap_or_else(|w| panic!("{at} refused: {w}"));
            let theirs = &c["reply"];
            // reflow2's rows, from its brief answer about the same tool, which carries them as records.
            let brief = calls
                .iter()
                .find(|b| b["tool"] == "describe_schema" && b["args"] == json!({"tool": tool}))
                .unwrap();
            let rows = &brief["reply"]["lessons"]["items"];
            let count = theirs["lessons"]["count"].as_u64().unwrap();
            let expected = if count == 0 {
                json!({
                    "count": 0,
                    "items": [],
                    "none_because": theirs["lessons"]["none_because"].as_str().unwrap().replace(
                        "with record_finding or add_design_rule (`steps`)",
                        "with record_finding, or with create_node for a DesignRule (`steps`)"
                    ),
                })
            } else {
                json!({
                    "count": count,
                    "items": rows,
                    "note": format!(
                        "{count} lesson(s) THIS DESIGN holds for `{tool}`, recorded by earlier sessions on it. They \
                         are given here, and not appended to the tool's description: this server's tool list is the \
                         same for every design. Read them before you call it; get_node reads any one in full."
                    ),
                })
            };
            if c["args"].get("budget_chars").is_some() {
                // Held to a size, prose is cut as reflow2 cuts it: the rows and their ids stay whole.
                assert_eq!(ours["lessons"]["count"], expected["count"], "{at}");
                let ids = |v: &Value| -> Vec<Value> {
                    v.as_array()
                        .unwrap()
                        .iter()
                        .map(|r| r["id"].clone())
                        .collect()
                };
                assert_eq!(ids(&ours["lessons"]["items"]), ids(rows), "{at}");
                assert_eq!(ours["budget"]["applied"], json!(true), "{at}");
            } else {
                if let Some(d) = difference(&ours["lessons"], &expected, &at) {
                    panic!("{d}");
                }
                // The rest of the answer is reflow2's: the full form is the entry as listed, which carries no lessons.
                if c["args"]["full"] == json!(true) {
                    let entry = served_tool(tool).unwrap().entry.as_served();
                    assert_eq!(ours["served"], entry, "{at}");
                } else {
                    // Its description and arguments are the tool's entry as listed here, edited where reflow2's name a
                    // tool not kept (`describe_schema.rs` holds them).
                    for field in ["tool", "form", "annotations", "full_form"] {
                        assert_eq!(ours[field], theirs[field], "{at}: {field}");
                    }
                }
            }
            compared += 1;
        }
    }
    assert_eq!(compared, 14);
}

#[test]
fn the_opening_text_is_reflow2s_less_what_is_not_carried() {
    let captured = captured(CAPTURED);
    let on_a_place = captured["opening"]["on_a_named_place"].as_str().unwrap();
    let in_memory = captured["opening"]["held_in_memory"].as_str().unwrap();
    // reflow2 puts its warning for a design held in memory in front of the same text, as `callpath` does here.
    assert!(in_memory.starts_with("🛑 THIS DESIGN IS EPHEMERAL."));
    assert!(in_memory.ends_with(on_a_place));
    let (head, list) = on_a_place.split_once("\n\nSKILLS ARE SERVED").unwrap();
    // The program's own name (interface 10, section 8).
    let named = head.replace(
        "reflow2 is the persistent, coherent design brain",
        "flo2-core is the persistent, coherent design brain",
    );
    assert_ne!(named, head);
    let head = named.replace(NUDGE, "").replace(
        "TO LEARN WHERE THIS DESIGN STANDS",
        // flo2-core's own sentence, agreed by the owner on 2026-12-23 (interface 10, section 8).
        "Never write what a licensed professional must sign, such as a stamped drawing, a permit or a safety \
         certificate: record what it must meet, and who signs it. TO LEARN WHERE THIS DESIGN STANDS",
    );
    let mut lines = list.lines();
    let heading = lines.next().unwrap().replace(
        " (`list_skills` has full triggers; `find_skills` finds one by its job)",
        "",
    );
    let theirs: BTreeMap<&str, &str> = lines
        .map(|l| l.strip_prefix("- ").unwrap().split_once(": ").unwrap())
        .map(|(n, w)| (here_as(n), w))
        .collect();
    let listed: Vec<String> = served_skills()
        .into_iter()
        .map(|n| {
            let ours = skills::find(n).unwrap().use_when;
            // flo2-core's own skills are not in reflow2's list; each other line is reflow2's.
            let own = skills::OWN.contains(&n);
            assert_eq!(theirs.get(n).copied(), (!own).then_some(ours), "{n}");
            format!("\n- {n}: {ours}")
        })
        .collect();
    let expected = format!("{head}\n\nSKILLS ARE SERVED{heading}{}", listed.concat());
    if let Some(d) = difference(
        &json!(tools::opening::fixed_text()),
        &json!(expected),
        "opening",
    ) {
        panic!("{d}");
    }
}

/// Detailed design 10, choice S4: a finding's `steps` are checked against the skills, each whether served
/// yet or not, and the kept tools; a step that is neither is refused in reflow2's words and nothing is written.
/// reflow2's name `onboarding` is not one of them: a lesson for where-does-it-go is filed under that name.
#[test]
fn a_findings_steps_name_the_kept_skills() {
    let captured = captured(CAPTURED);
    let open = imported(&captured["stamp"], &captured["designs"][1]["export"]);
    let finding = |id: &str, steps: Value| {
        json!({"id": id, "subject_id": "req:pump", "name": "A lesson", "statement": "Learned once.",
               "steps": steps})
    };
    let all: Vec<&str> = skills::NAMES.to_vec();
    let called = replay::call(
        &open,
        "record_finding",
        &finding("fact:every-skill", json!(all)),
    );
    assert!(called.answer.is_ok(), "{:?}", called.answer);
    assert!(called.committed);
    for step in ["onboarding", "frobnicate"] {
        let called = replay::call(
            &open,
            "record_finding",
            &finding("fact:not-a-step", json!([step])),
        );
        let words = called.answer.unwrap_err();
        assert!(
            words.starts_with(&format!(
                "`steps` names {step:?}, which this server serves as neither a skill nor a tool — so nothing \
                 would ever deliver the lesson there."
            )),
            "{words}"
        );
        assert!(!called.committed, "nothing is written");
    }
    // The lesson filed under every skill is given at each skill served, build-gate's included.
    for name in served_skills() {
        let reply = ask(
            &open,
            "get_skill",
            &json!({"name": name, "budget_chars": 1_000_000}),
            Files::Served,
        )
        .answer
        .unwrap();
        assert!(
            ranking(&reply["lessons"]).contains(&"fact:every-skill".to_string()),
            "{name}"
        );
    }
}
