//! flo2-core calls itself flo2-core (the owner's word of 2026-12-22, done on 2026-12-23; interface 10, section 8), and
//! the comparisons with reflow2 0.105.0's recorded replies read that as one named difference (`shared/as_here.rs`). Here
//! it is shown that the reading is as narrow as it says, on the recorded answers themselves, none of which is changed:
//! an answer that calls the program reflow2 still, one that says flo2-core where the sentence is about reflow2, and one
//! that differs in anything else beside the name, each fails.
//!
//! That no text served calls the program reflow2 is held by `names_only_served.rs`.

use serde_json::{Value, json};

#[path = "shared/as_here.rs"]
#[allow(dead_code)]
mod as_here;
use as_here::{Answer, AsHere, SoFar, each_text};

#[path = "shared/captures.rs"]
#[allow(dead_code)]
mod captures;

/// Texts of flo2-core's own, each held whole by its own test: the comparison looks at the rest of such a reply.
const OWN_TEXTS: [&str; 3] = ["find_tools", "get_instructions", "get_skill"];

/// What the comparison finds of `ours` beside reflow2's recorded answer.
fn found(here: &mut AsHere, call: &Value, theirs: &Answer, ours: &Answer) -> Vec<String> {
    let nowhere = ("no capture", "no design", "no label");
    here.differences(nowhere, call, theirs, ours, &mut SoFar::default())
}

/// `answer` with every text in it made what `change` makes of it.
fn with_texts(answer: &Answer, change: &dyn Fn(&str) -> String) -> Answer {
    match answer {
        Answer::Reply { data, notes } => {
            let mut data = data.clone();
            each_text(&mut data, change);
            Answer::Reply {
                data,
                notes: notes.clone(),
            }
        }
        Answer::Refused { words, code } => Answer::Refused {
            words: change(words),
            code: code.clone(),
        },
    }
}

/// `words` with one `from` of them, the one numbered `n`, made `to`, when there are so many.
fn one_changed(words: &str, n: usize, from: &str, to: &str) -> Option<String> {
    let (at, _) = words.match_indices(from).nth(n)?;
    Some(format!("{}{to}{}", &words[..at], &words[at + from.len()..]))
}

#[test]
fn a_recorded_answer_is_flo2_cores_with_its_own_name_and_with_no_other_difference() {
    let mut here = AsHere::new();
    // The refusals met that call the program by its name, and those that name reflow2 for another reason.
    let (mut named, mut about_reflow2) = (0, 0);
    for design in captures::all() {
        for call in &design.calls {
            let theirs = Answer::captured(&call.call);
            let Answer::Refused { words, code } = &theirs else {
                continue;
            };
            if !words.contains("reflow2") || words.contains('…') {
                continue;
            }
            let said = here.words(words);
            let ours = |words: String| Answer::Refused {
                words,
                code: code.clone().or(Some(Value::Null)),
            };
            let at = format!("{}, {}, {}", design.capture, design.name, call.label);
            if OWN_TEXTS.contains(&call.call["tool"].as_str().unwrap()) {
                continue;
            }
            let same = found(&mut here, &call.call, &theirs, &ours(said.clone()));
            assert_eq!(same, Vec::<String>::new(), "{at}");
            // One name of the answer the other way round, each in turn: neither is read as the same.
            let mut n = 0;
            while let Some(other) = one_changed(&said, n, "flo2-core", "reflow2") {
                // A place it says both names at, or reflow2 did not name: only what was the program's name counts.
                let differs = found(&mut here, &call.call, &theirs, &ours(other));
                assert!(!differs.is_empty(), "{at}: the program is called reflow2");
                n += 1;
                named += 1;
            }
            let mut n = 0;
            while let Some(other) = one_changed(&said, n, "reflow2", "flo2-core") {
                let differs = found(&mut here, &call.call, &theirs, &ours(other));
                assert!(!differs.is_empty(), "{at}: flo2-core is said of reflow2");
                n += 1;
                about_reflow2 += 1;
            }
            let more = found(&mut here, &call.call, &theirs, &ours(format!("{said}.")));
            assert!(!more.is_empty(), "{at}: a character more");
        }
    }
    println!("names changed in refusals: {named} of the program, {about_reflow2} of reflow2");
    assert!(named > 50 && about_reflow2 > 10, "{named}, {about_reflow2}");
}

#[test]
fn in_a_reply_the_name_is_read_only_where_reflow2s_sentence_calls_the_program_by_it() {
    let mut here = AsHere::new();
    let call = json!({"tool": "graph_report", "args": {}});
    let reply = |note: &str| Answer::Reply {
        data: json!({"maturity": {"notes": [note]}, "count": 1}),
        notes: Value::Null,
    };
    let theirs = reply(
        "there is no threshold here to default, because where this design SHOULD be is not reflow2's to say. Measured \
         on reflow2's own design.",
    );
    let ours = reply(
        "there is no threshold here to default, because where this design SHOULD be is not flo2-core's to say. Measured \
         on reflow2's own design.",
    );
    assert!(found(&mut here, &call, &theirs, &ours).is_empty());
    assert_eq!(
        here.met.get("the program calls itself flo2-core"),
        Some(&1),
        "it is met as the one named difference"
    );
    // reflow2's own answer, unchanged; the name in the sentence about reflow2 too; and another word beside the name.
    for (from, to) in [
        ("flo2-core's to say", "reflow2's to say"),
        ("on reflow2's own design", "on flo2-core's own design"),
        ("SHOULD be", "could be"),
        ("flo2-core's to say", "Flo2-Core's to say"),
    ] {
        let otherwise = with_texts(&ours, &|text| text.replace(from, to));
        let differs = found(&mut here, &call, &theirs, &otherwise);
        assert_eq!(differs.len(), 1, "{to}: {differs:?}");
    }
}
