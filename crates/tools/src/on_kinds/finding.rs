//! The finding unit's tool: `record_finding` (detailed design 6 and 11).
//!
//! A finding's `steps` are checked here, before the unit is asked (detailed design 10, choice S4), against every name
//! flo2-core serves once all its builds are in: the kept skills, twenty since 2026-12-25, and the 76 kept
//! tools (the owner's word of 2026-12-10). A lesson filed for one not served yet is kept, and delivered once it is.
//! Any other name is refused in reflow2's words (`lessons.rs`, `validate_steps`, `nearest`), without its pointer to
//! `list_skills`, which flo2-core does not keep (interface 10, rule 7).
//!
//! The reply is reflow2's: the finding, with `unset` when a null unset a field; its subject and its cause; and the
//! links drawn and found (`temporal_tools.rs`, `record_finding`).

use crate::below::Below;
use crate::cause_stated;
use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use super::{decode, nulled, put_drawn};
use crate::answer::Answer;
use crate::on_kinds::typed_links::link_refused;
use crate::served::GivenOf;
use kinds::finding::RecordFinding;

/// Every name a step may give: the kept skills and the kept tools.
fn step_names() -> BTreeSet<String> {
    skills::NAMES
        .iter()
        .map(|n| (*n).to_string())
        .chain(crate::list::captured().iter().map(|e| e.name.clone()))
        .collect()
}

/// The steps trimmed and each once, in the order given, or the refusal of the first that names nothing kept.
fn checked_steps(steps: &[String], names: &BTreeSet<String>) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for raw in steps {
        let step = raw.trim();
        if step.is_empty() {
            continue;
        }
        if !names.contains(step) {
            let near = nearest(step, names);
            return Err(format!(
                "`steps` names {step:?}, which this server serves as neither a skill nor a tool — so nothing would \
                 ever deliver the lesson there. Nearest served names: {}. A step is a skill name or a tool name, \
                 exactly as served.",
                if near.is_empty() {
                    "none close".to_string()
                } else {
                    near.join(", ")
                }
            ));
        }
        if !out.iter().any(|s| s == step) {
            out.push(step.to_string());
        }
    }
    Ok(out)
}

/// The closest names to a typo, at most five: one containing the other first, then a shared start of three
/// letters, then a short edit distance (reflow2's `nearest`).
fn nearest(step: &str, names: &BTreeSet<String>) -> Vec<String> {
    let lower = step.to_ascii_lowercase();
    let mut scored: Vec<(usize, &String)> = names
        .iter()
        .map(|name| {
            let n = name.to_ascii_lowercase();
            let score = if n.contains(&lower) || lower.contains(&n) {
                0
            } else {
                let prefix = n
                    .chars()
                    .zip(lower.chars())
                    .take_while(|(a, b)| a == b)
                    .count();
                if prefix >= 3 {
                    1
                } else {
                    2 + edit_distance(&n, &lower)
                }
            };
            (score, name)
        })
        .filter(|(score, _)| *score < 6)
        .collect();
    scored.sort();
    scored.into_iter().take(5).map(|(_, n)| n.clone()).collect()
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur.push((prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

fn id_and_type((id, record_type): &(String, String)) -> Value {
    json!({"node_id": id, "node_type": record_type})
}

/// `record_finding`.
pub(crate) fn record_finding<B: Below>(given: &GivenOf<'_, B>, batch: &mut B::Batch) -> Answer {
    let mut args: RecordFinding = match decode("record_finding", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    if let Some(steps) = &args.steps {
        match checked_steps(steps, &step_names()) {
            Ok(checked) => args.steps = Some(checked),
            Err(words) => return Answer::Refusal(words),
        }
    }
    let nulled = nulled(&given.args);
    let recorded = match B::record_finding(batch, args, &nulled) {
        Ok(recorded) => recorded,
        Err(r) => return link_refused(r),
    };
    let mut finding = crate::record::shape(given.design, &recorded.record);
    if !recorded.unset.is_empty() {
        finding.insert("unset".into(), json!(recorded.unset));
    }
    let mut reply = Map::new();
    reply.insert("finding".into(), Value::Object(finding));
    reply.insert("subject".into(), id_and_type(&recorded.subject));
    reply.insert(
        "caused_by".into(),
        recorded.caused_by.as_ref().map_or(Value::Null, id_and_type),
    );
    put_drawn(&mut reply, &recorded.drawn);
    let said = recorded
        .cause_said
        .map(|words| (&*recorded.record.id, words));
    if let Some(field) = cause_stated::field(said.as_slice()) {
        reply.insert(cause_stated::FIELD.into(), field);
    }
    Answer::data(Value::Object(reply))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_may_name_a_kept_skill_or_tool_served_or_not_and_nothing_else() {
        let names = step_names();
        assert_eq!(
            names.len(),
            95,
            "20 skills and 76 tools, `genesis` being both"
        );
        let steps: Vec<String> = [
            " root-cause",
            "detect_gaps",
            "",
            "root-cause",
            "record_finding",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        assert_eq!(
            checked_steps(&steps, &names).unwrap(),
            vec!["root-cause", "detect_gaps", "record_finding"]
        );
        let words = checked_steps(&["frobnicate".to_string()], &names).unwrap_err();
        assert!(
            words.starts_with("`steps` names \"frobnicate\", which this server serves as neither"),
            "{words}"
        );
        assert!(
            words.ends_with("A step is a skill name or a tool name, exactly as served."),
            "{words}"
        );
    }
}
