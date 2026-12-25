//! The hints a reply offers are ranked and sized as reflow2 0.105.0 ranked and sized them (build 6 of 8, step 4;
//! detailed design 11, "Hints"; detailed design 12, row 9).
//!
//! Every reply reflow2 gave in `captured/` is read here, each beside the call that asked for it: the block of hints
//! reflow2 put at its top (`cues`), or the absence of one, is set beside the block `tools::hints` makes from the same
//! reply less its block, with the call's `budget_chars`, as stage 9 of the call path makes it. That holds which
//! sentences offer a hint, the measured ranks, the three-hint and 600-character limits, the room left in the reply,
//! the bound each read is asked with, and that a list reply gets none.
//!
//! Two things in reflow2's replies are not flo2-core's to give, each a named difference (interface 10, section 8):
//!
//! - a reply whose hint fields name a tool or a skill flo2-core does not serve offers that hint in reflow2 and not
//!   here, since no reply here names one (interface 10, rule 7). Such a reply is counted apart and not compared: the
//!   comparisons of each tool's own reply say how flo2-core words it;
//! - a hint to a skill says the size of the skill's text, and the texts here are not reflow2's (interface 16): the
//!   size is the text's here (`shared/replay.rs`, `hints_as_given_here`).
//!
//! One kind of capture cannot be compared: a reply of `get_skill` whose text the capture took out, keeping only its
//! size in bytes (`body_bytes`). Whether a block fits is decided by the reply's size as sent, which the capture no
//! longer holds; such replies are counted apart.
//!
//! Every other reply must carry reflow2's block, or none where reflow2 gave none.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

#[path = "shared/added.rs"]
#[allow(dead_code)]
mod added;
use added::WHOLE_ANSWERS;

#[path = "shared/replay.rs"]
#[allow(dead_code)]
mod replay;
use replay::{hints_as_given_here, with_the_hints};

/// The fields whose strings are hints (reflow2's `CUE_FIELDS`).
const HINT_FIELDS: [&str; 6] = [
    "loop_hint",
    "hint",
    "next",
    "nudge",
    "next_step",
    "carry_it",
];

/// reflow2 0.105.0's thirty-six skills, as its `.claude/skills` held them.
const REFLOW2_SKILLS: [&str; 36] = [
    "adopt",
    "brainstorm",
    "capture-intent",
    "capture-session",
    "check-health",
    "ci-gate",
    "design-a-phenomenon",
    "design-a-proof",
    "design-an-argument",
    "detect-and-ask",
    "establish-taxonomy",
    "feedback",
    "genesis",
    "governance-proposal",
    "help",
    "hub",
    "impact-check",
    "ingest-corpus",
    "jot",
    "kpp-proposal",
    "link-artifacts",
    "link-ideas",
    "link-projects",
    "onboarding",
    "optimize",
    "parallel-work",
    "plan-increments",
    "report-friction",
    "retire-from-design",
    "revise-design",
    "root-cause",
    "topic",
    "triage-feedback",
    "where-am-i",
    "why",
    "work-a-proof-hole",
];

/// The tools reflow2 serves that are not served here, and its skills that are not served here: a hint field naming
/// one offers a hint in reflow2 that it cannot offer here.
struct NotHere {
    tools: BTreeSet<String>,
    skills: BTreeSet<&'static str>,
}

impl NotHere {
    fn new() -> Self {
        let names: Value =
            serde_json::from_str(include_str!("captured/reflow2_tool_names.json")).unwrap();
        let tools = names["names"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_str().unwrap().to_string())
            .filter(|n| tools::served::find(n).is_none())
            .collect();
        let skills = REFLOW2_SKILLS
            .into_iter()
            .filter(|s| skills::find(s).is_none_or(|kept| kept.name != *s))
            .collect();
        Self { tools, skills }
    }

    /// Whether any hint field under `v` names what is not served here, read as reflow2 reads a hint's words: a tool
    /// as a word, a skill when hyphenated, after `get_skill` or before `skill`.
    fn named_in(&self, v: &Value, tool: &str) -> bool {
        match v {
            Value::Object(o) => o.iter().any(|(k, child)| {
                if k == "properties" || (tool == "describe_schema" && k == "hint") {
                    false
                } else if HINT_FIELDS.contains(&k.as_str()) {
                    let mut texts = Vec::new();
                    strings(child, &mut texts);
                    texts.iter().any(|t| self.named_in_text(t))
                } else {
                    self.named_in(child, tool)
                }
            }),
            Value::Array(items) => items.iter().any(|x| self.named_in(x, tool)),
            _ => false,
        }
    }

    fn named_in_text(&self, text: &str) -> bool {
        let words: Vec<&str> = text
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .map(|w| w.trim_matches('-'))
            .filter(|w| !w.is_empty())
            .collect();
        words.iter().enumerate().any(|(i, w)| {
            let skill_said = w.contains('-')
                || (i > 0 && words[i - 1] == "get_skill")
                || words
                    .get(i + 1)
                    .is_some_and(|n| n.eq_ignore_ascii_case("skill"));
            self.tools.contains(*w) || (self.skills.contains(w) && skill_said)
        })
    }
}

fn strings<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
    match v {
        Value::String(s) => out.push(s),
        Value::Array(items) => items.iter().for_each(|x| strings(x, out)),
        Value::Object(o) => o.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

/// Every call in a capture that reflow2 answered with data: an object naming its `tool`, with its `args` and its
/// `reply`, at any depth.
fn answered<'a>(v: &'a Value, out: &mut Vec<(&'a str, &'a Value, &'a Value)>) {
    match v {
        Value::Object(o) => {
            if let (Some(Value::String(tool)), Some(reply @ Value::Object(_))) =
                (o.get("tool"), o.get("reply"))
            {
                out.push((tool, o.get("args").unwrap_or(&Value::Null), reply));
            }
            o.values().for_each(|x| answered(x, out));
        }
        Value::Array(items) => items.iter().for_each(|x| answered(x, out)),
        _ => {}
    }
}

#[test]
fn every_reply_carries_reflow2s_hints() {
    let not_here = NotHere::new();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/captured");
    let mut files: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    // The answers kept whole are compared with their hints as the program sends them, by `host`'s acceptance pass.
    // `reasoning/` holds answers flo2-core does not give yet: a folder is not one of the files.
    files.retain(|file| {
        file.is_file()
            && !WHOLE_ANSWERS.contains(&file.file_name().unwrap().to_string_lossy().as_ref())
    });
    files.sort();
    let (mut with_a_block, mut with_none, mut not_compared, mut text_taken_out) = (0, 0, 0, 0);
    let mut out = Vec::new();
    for file in files {
        let doc: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        let mut calls = Vec::new();
        answered(&doc, &mut calls);
        let name = file.file_name().unwrap().to_string_lossy().to_string();
        for (i, (tool, args, reply)) in calls.into_iter().enumerate() {
            if not_here.named_in(reply, tool) {
                not_compared += 1;
                continue;
            }
            if reply.get("body_bytes").is_some() {
                text_taken_out += 1;
                continue;
            }
            let mut theirs = reply.clone();
            hints_as_given_here(&mut theirs);
            let their_block = theirs.as_object_mut().unwrap().remove("cues");
            let ours = with_the_hints(tool, args, theirs);
            let our_block = ours.get("cues").cloned();
            if our_block != their_block {
                out.push(format!(
                    "{name}, reply {i} ({tool}): here {our_block:?}, reflow2 {their_block:?}"
                ));
            }
            if their_block.is_some() {
                with_a_block += 1;
            } else {
                with_none += 1;
            }
        }
    }
    println!(
        "compared: {with_a_block} with a block, {with_none} with none; not compared, naming what is not served \
         here: {not_compared}; a skill's text taken out by the capture: {text_taken_out}"
    );
    assert!(
        out.is_empty(),
        "{} differences:\n{}",
        out.len(),
        out.join("\n")
    );
    // How many replies fell in each, so a capture added or a reply moving between them is seen.
    assert_eq!(
        (with_a_block, with_none, not_compared, text_taken_out),
        (63, 1182, 67, 69)
    );
}
