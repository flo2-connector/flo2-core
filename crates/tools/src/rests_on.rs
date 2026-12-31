//! What rests on a decision a write settles, said on its reply, and the question put first where much does (interface 10,
//! section 11, "What rests on a decision"; detailed design 11).
//!
//! `checks` counts it (`checks::reports::rests_on`), `kinds` keeps the person's answer (`kinds::undoing`), and the words are
//! here, once. It is asked of every write, in the one place the numbers a write set off are ([`crate::worked_out`]), so a
//! decision cannot be settled past it with another tool. A write that brings decisions settled elsewhere, `import_graph`, is
//! not asked. reflow2 0.105.0 has none of this, and where nothing rests on the decision the reply is reflow2's.

use checks::ChecksError;
use checks::reports::rests_on::RestsOn;
use graph::Reader;
use kinds::undoing::IfUndone;
use schema::names::record;
use serde_json::{Value, json};

use crate::below::Below;

/// The field of a write that settled such a decision.
pub(crate) const FIELD: &str = "rests_on_what_was_settled";

/// What a write that settles a decision comes to.
pub(crate) enum Settles {
    /// Much rests on one of them and nobody was asked: the write is refused, in these words.
    AskFirst(String),
    /// What rests on each; nothing where nothing does.
    Say(Option<Value>),
}

pub(crate) fn of_a_write<B: Below>(batch: &B::Batch) -> Result<Settles, ChecksError> {
    let settled = B::settled(B::before(batch), batch, &B::changes_so_far(batch)?)?;
    let mut unasked = Vec::new();
    for one in settled.iter().filter(|one| one.is_much()) {
        let decision = batch.record(record::DECISION, &one.decision)?;
        if decision.is_none_or(|d| IfUndone::of(&d.properties).is_none()) {
            unasked.push(one);
        }
    }
    Ok(match unasked.is_empty() {
        true => Settles::Say((!settled.is_empty()).then(|| json!(settled))),
        false => Settles::AskFirst(ask(&unasked)),
    })
}

/// The refusal: what rests on each, the questions, and the way on.
fn ask(unasked: &[&RestsOn]) -> String {
    let mut words = String::from("Ask the person first. ");
    for one in unasked {
        let first: Vec<String> = one
            .first
            .iter()
            .map(|r| format!("'{}' ({})", r.name, r.node_id))
            .collect();
        let of_those = match one.checked {
            0 => String::new(),
            n => format!(", {n} of them checked,"),
        };
        let replaced = match one.replaces.as_slice() {
            [] => String::new(),
            ids => format!(
                ", counting what rested on {}, which it replaces",
                ids.join(", ")
            ),
        };
        words.push_str(&format!(
            "{} built thing(s){of_those} and {} other decision(s) rest directly on '{}' ({}){replaced}: {}{}. ",
            one.built,
            one.decisions,
            one.name,
            one.decision,
            first.join("; "),
            if one.built + one.decisions > first.len() {
                "; and more"
            } else {
                ""
            },
        ));
    }
    words.push_str(
        "Tell them so, and ask: if this is wrong, what does undoing it cost, and is that cost capped? If it is right, how far \
         does it go? Send their own words with `add_decision` for that id, in `if_undone`: {\"undoing_costs\": …, \"capped\": \
         …, \"if_right\": …}, or {\"rather_not_say\": true}. Then make this call again. Never answer it for them. Nothing was \
         written.",
    );
    words
}
