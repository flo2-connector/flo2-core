//! The typed-links unit's tools served so far: `governed_by`, `authored_by` and `review_relations` (detailed design 6
//! and 11). `draw_edges` comes next.
//!
//! `governed_by` and `authored_by` answer the link as stored, in reflow2's `EdgeDto` shape (`edge_type`, `from_id`,
//! `graph_id`, `properties`, `to_id`); `governed_by` adds `parks` for a `parks` ruling and `settled_question_prose`
//! when it links to an accepted decision whose record still reads as an open question
//! (`crates/reflow2-mcp/src/tools/capture.rs`, `governed_by_on`, `authored_by_on`). `review_relations` answers
//! reflow2's `ReviewOutcome`.

use serde_json::{Map, Value, json};

use super::{decode, refused};
use crate::answer::Answer;
use crate::served::Given;
use kinds::typed_links::govern::{
    AuthoredBy, GovernedBy, authored_by as author, governed_by as govern,
};
use kinds::typed_links::review::{Review, review};

/// A link as reflow2's `EdgeDto` gives it.
pub(crate) fn edge(given: &Given<'_>, link: &graph::Link) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("edge_type".into(), json!(link.link_type));
    out.insert("from_id".into(), json!(link.from));
    out.insert("graph_id".into(), json!(given.design.id));
    out.insert("properties".into(), json!(link.properties));
    out.insert("to_id".into(), json!(link.to));
    out
}

/// `governed_by`.
pub fn governed_by(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: GovernedBy = match decode("governed_by", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match govern(batch, args) {
        Ok(governed) => {
            let mut reply = edge(given, &governed.link);
            if let Some(parks) = governed.parks {
                reply.insert("parks".into(), json!(parks));
            }
            if let Some(block) = governed.settled_question_prose {
                reply.insert("settled_question_prose".into(), json!(block));
            }
            Answer::data(Value::Object(reply))
        }
        Err(r) => refused(r),
    }
}

/// `authored_by`.
pub fn authored_by(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: AuthoredBy = match decode("authored_by", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match author(batch, args) {
        Ok(link) => Answer::data(Value::Object(edge(given, &link))),
        Err(r) => refused(r),
    }
}

/// `review_relations`.
pub fn review_relations(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: Review = match decode("review_relations", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match review(batch, &given.design.id, args) {
        Ok(outcome) => Answer::data(json!(outcome)),
        Err(r) => refused(r),
    }
}
