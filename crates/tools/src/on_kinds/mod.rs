//! The handlers whose work is `kinds`' (detailed design 11), one file per unit, and what they share: decoding the
//! arguments, the ones sent as null, a unit's refusal, and the named fields every constructor's reply carries.

use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::answer::Answer;
use crate::arguments::{Transport, deserializer_refusal};
use kinds::Refused;
use kinds::common::drawn::Drawn;
use kinds::common::keep_prior::Revision;
use kinds::common::near_match::{JudgedDistinct, SearchFirst, Supersession};

pub mod artifact;
pub mod capability;
pub mod change_event;
pub(crate) mod claims;
pub mod component;
pub mod constraint;
pub mod decision;
pub mod epoch;
pub mod finding;
pub mod inference;
pub mod interface;
pub mod project_start;
pub mod question;
pub mod requirement;
pub(crate) mod scheduled_for;
pub mod typed_links;
pub mod verification;

/// The arguments sent as null, sorted, as reflow2's `Nullable` reads them: each is decoded as not given, and the
/// unit unsets it.
pub(crate) fn nulled(args: &Map<String, Value>) -> Vec<String> {
    let mut nulled: Vec<String> = args
        .iter()
        .filter(|(_, v)| v.is_null())
        .map(|(k, _)| k.clone())
        .collect();
    nulled.sort();
    nulled
}

pub(crate) fn decode<T: DeserializeOwned>(
    tool: &str,
    args: &Map<String, Value>,
) -> Result<T, Answer> {
    serde_json::from_value(Value::Object(args.clone())).map_err(|e| {
        let text = format!("failed to deserialize parameters: {e}");
        Answer::BadArguments(deserializer_refusal(tool, &text, Transport::Session).unwrap_or(text))
    })
}

pub(crate) fn refused(r: Refused) -> Answer {
    match r {
        Refused::Refusal(words) => Answer::Refusal(words),
        Refused::Failure(words) => Answer::Failure(words),
    }
}

/// The links a call drew and found, as reflow2's `DrawnEdges::attach` puts them: nothing when there are none, and
/// `edges_drawn` (empty when every one was already there) with `edges_already_present` otherwise.
pub(crate) fn put_drawn(reply: &mut Map<String, Value>, drawn: &Drawn) {
    if !drawn.is_empty() {
        reply.insert("edges_drawn".into(), json!(drawn.drawn));
        if !drawn.already_present.is_empty() {
            reply.insert("edges_already_present".into(), json!(drawn.already_present));
        }
    }
}

/// A constructor's named fields, put in its reply in reflow2's order (`DrawnEdges::attach`, `KeptChoice::attach`,
/// `attach_not_drawn`, `with_source_note`, `with_capture_notes`). Each is left out when the unit has nothing to say.
pub(crate) struct Named<'a> {
    pub unset: &'a [String],
    pub drawn: &'a Drawn,
    pub replaced: &'a [Supersession],
    pub judged_distinct: Option<&'a JudgedDistinct>,
    pub approver_not_drawn: Option<&'a str>,
    pub source_note: Option<&'a str>,
    pub loop_hint: &'a str,
    pub search_first: Option<&'a SearchFirst>,
    pub revision: Option<Revision>,
    pub rebuilt: &'a [search::Rebuilt],
}

impl Named<'_> {
    /// Put the fields in `reply`, the hint worded by what is held back on this call (detailed design 11, choice L3).
    pub(crate) fn put(self, reply: &mut Map<String, Value>, held_back: &crate::hints::HeldBack) {
        if !self.unset.is_empty() {
            reply.insert("unset".into(), json!(self.unset));
        }
        put_drawn(reply, self.drawn);
        if !self.replaced.is_empty() {
            reply.insert("replaced".into(), json!(self.replaced));
        }
        if let Some(judged) = self.judged_distinct {
            reply.insert("judged_distinct".into(), json!(judged));
        }
        if let Some(note) = self.approver_not_drawn {
            reply.insert("approver_not_drawn".into(), Value::String(note.into()));
        }
        if let Some(note) = self.source_note {
            reply.insert("source_note".into(), Value::String(note.into()));
        }
        // A hint that names a kept tool not served yet is left out whole until it is (interface 10, rule 7); a
        // unit with no hint gives an empty one.
        let loop_hint = crate::hints::worded(self.loop_hint, held_back);
        if !loop_hint.is_empty() && crate::writers::names_only_served(&loop_hint) {
            reply.insert("loop_hint".into(), Value::String(loop_hint.into_owned()));
        }
        if let Some(found) = self.search_first.filter(|f| f.speaks()) {
            reply.insert("search_first".into(), json!(found));
        }
        if let Some(mut revision) = self.revision {
            revision.edge_aware(self.drawn.drawn.len());
            reply.insert("revision".into(), json!(revision));
        }
        crate::on_the_rest::search_design::report_rebuilt(reply, self.rebuilt);
    }
}
