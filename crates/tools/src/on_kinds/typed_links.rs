//! The typed-links unit's tools: `governed_by`, `authored_by`, `review_relations` and `draw_edges` (detailed design 6
//! and 11).
//!
//! `governed_by` and `authored_by` answer the link as stored, in reflow2's `EdgeDto` shape (`edge_type`, `from_id`,
//! `graph_id`, `properties`, `to_id`); `governed_by` adds `parks` for a `parks` ruling and `settled_question_prose`
//! when it links to an accepted decision whose record still reads as an open question
//! (`crates/reflow2-mcp/src/tools/capture.rs`, `governed_by_on`, `authored_by_on`). `review_relations` answers
//! reflow2's `ReviewOutcome`.
//!
//! `draw_edges` runs each item through its typed link tool's own body in `kinds` (`kinds::typed_links::draw`), after
//! checking the item's arguments against that tool's own (`crate::link_tools`), and answers as reflow2's
//! `bulk_edges::reply` does: each item's reply is the one its tool gives, shaped here by the same code as the served
//! tools' (reflow2's `draw_one`, `sentence_of`; `query.rs`, `draw_edges`). A refused link of a type that does not
//! join the two ends names what does, as reflow2's `dyno_err` adds to every link tool's refusal.

use serde_json::{Map, Value, json};

use super::{decode, refused};
use crate::answer::Answer;
use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply};
use crate::arguments::{check, item_refusal, refusal};
use crate::now_refuted;
use crate::served::Given;
use checks::reports::reasoning::Readings;
use kinds::Refused;
use kinds::typed_links::draw::{Drawn, Drew, Item, draw_edges as draw_all};
use kinds::typed_links::govern::{
    AuthoredBy, Governed, GovernedBy, authored_by as author, governed_by as govern,
};
use kinds::typed_links::link_tools::Linked;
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

/// `governed_by`'s reply: the link, with `parks` and `settled_question_prose` when there is something to say.
fn governed_reply(given: &Given<'_>, governed: &Governed) -> Map<String, Value> {
    let mut reply = edge(given, &governed.link);
    if let Some(parks) = &governed.parks {
        reply.insert("parks".into(), json!(parks));
    }
    if let Some(block) = &governed.settled_question_prose {
        reply.insert("settled_question_prose".into(), json!(block));
    }
    reply
}

/// What a typed link tool answers, as reflow2's tool answers it.
pub(crate) fn linked_reply(given: &Given<'_>, linked: &Linked) -> Value {
    match linked {
        Linked::Link(link) => Value::Object(edge(given, link)),
        Linked::Complies {
            element,
            element_type,
            rule,
            verified,
        } => {
            json!({"element": element, "element_type": element_type, "rule": rule, "verified": verified})
        }
        Linked::Imposes { environment, rule } => json!({"environment": environment, "rule": rule}),
        Linked::OperatesIn {
            project,
            environment,
        } => json!({"project": project, "environment": environment}),
        Linked::Pinned { pinned, at_epoch } => json!({"pinned": pinned, "at_epoch": at_epoch}),
        Linked::Precedes { earlier, later } => json!({"earlier": earlier, "later": later}),
        Linked::Violates { element, rule } => {
            json!({"element": element, "rule": rule, "status": "proposed"})
        }
        Linked::Moved(moved) => json!({
            "child_id": moved.child_id,
            "new_parent_id": moved.new_parent_id,
            "detached": moved.detached,
            "already_there": moved.already_there,
            "level_note": moved.level_note,
            "history_note": moved.history_note,
        }),
        Linked::Step { link, edges } => {
            // Every link to a part or join the call named, drawn or already there; nothing when it named none
            // (reflow2's `DrawnEdges::attach`).
            let mut reply = edge(given, link);
            if !edges.is_empty() {
                reply.insert("edges_drawn".into(), json!(edges.drawn));
                if !edges.already_present.is_empty() {
                    reply.insert("edges_already_present".into(), json!(edges.already_present));
                }
            }
            Value::Object(reply)
        }
        Linked::Scheduled {
            item,
            target,
            modality,
        } => json!({"scheduled": item, "for": target, "modality": modality}),
    }
}

/// A typed link tool's refusal, with what does join the two ends when the link's type does not (reflow2's
/// `dyno_err` on an invalid edge: `crate::on_links::invalid_pair_detail`).
pub(crate) fn with_pair_detail(words: String) -> String {
    let pair = words
        .strip_prefix("Invalid edge: ")
        .filter(|rest| !rest.contains('\n'))
        .and_then(|rest| rest.split_once(" cannot connect "))
        .and_then(|(_, ends)| ends.split_once(" to "));
    match pair {
        Some((from, to)) => {
            let detail = crate::on_links::invalid_pair_detail(from, to);
            format!("{words}{detail}")
        }
        None => words,
    }
}

/// A link-drawing unit's refusal as an answer, with what does join the two ends (`with_pair_detail`).
pub(crate) fn link_refused(r: Refused) -> Answer {
    match r {
        Refused::Refusal(words) => Answer::Refusal(with_pair_detail(words)),
        failure => refused(failure),
    }
}

/// `governed_by`.
pub(crate) fn governed_by(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: GovernedBy = match decode("governed_by", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match govern(batch, args) {
        Ok(governed) => Answer::data(Value::Object(governed_reply(given, &governed))),
        Err(r) => link_refused(r),
    }
}

/// `authored_by`.
pub(crate) fn authored_by(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: AuthoredBy = match decode("authored_by", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    match author(batch, args) {
        Ok(link) => {
            let mut reply = edge(given, &link);
            // Beside reflow2's fields, each role the link names no agent for (interface 10, section 11).
            match crate::who_acted::beside_link(&*batch, &link, &mut reply) {
                Ok(()) => Answer::data(Value::Object(reply)),
                Err(e) => Answer::Failure(e.to_string()),
            }
        }
        Err(r) => link_refused(r),
    }
}

/// `review_relations`.
pub(crate) fn review_relations(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: Review = match decode("review_relations", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let attacks = now_refuted::reviewed(&args.node_id, args.links.as_ref());
    let watched = match now_refuted::watch(batch, Some(&args.node_id), &attacks) {
        Ok(watched) => watched,
        Err(answer) => return answer,
    };
    let mut reply = match review(batch, &given.design.id, args) {
        Ok(outcome) => json!(outcome),
        Err(r) => return refused(r),
    };
    if let Some(reply) = reply.as_object_mut()
        && let Err(answer) = now_refuted::put(&*batch, &watched, reply)
    {
        return answer;
    }
    Answer::data(reply)
}

/// `draw_edges`' arguments (reflow2's `DrawEdgesReq`, less `budget_chars`, which the call path hands over).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DrawEdges {
    edges: Vec<Item>,
    #[serde(default)]
    check_only: bool,
}

/// The note on a reply too long for its budget (reflow2's, in `bulk_edges::reply`).
const ITEMS_WHOLE: &str = "Each item's own reply is what the helper would have sent; ask for a smaller batch to read \
                           them in full.";

/// An item's arguments, checked as its tool's own call would be before its body reads anything: against the
/// arguments that tool takes, in the served tool's words for the three served on their own and in words naming
/// `draw_edges` for the others. An item `draw_edges` does not run, or whose arguments are not an object, is not
/// checked here: its body refuses it.
fn unfit(given: &Given<'_>, item: &Item) -> Option<String> {
    let schema = crate::link_tools::schema_of(&item.tool)?;
    let arguments = item.arguments.as_object()?;
    let violations = check(schema, arguments);
    if violations.is_empty() {
        return None;
    }
    Some(if crate::writers::is_served(&item.tool) {
        refusal(&item.tool, &violations, given.transport)
    } else {
        item_refusal(&item.tool, &violations)
    })
}

/// Each link an item's reply says it drew, subject first: the link the reply describes, then the ones its
/// `edges_drawn` names (`part_of_flow` draws a step's PUTS_TOGETHER and CLOSES with it), as reflow2's `sentences_of`
/// gives them. A reply that describes no link (a move, a schedule) names none.
fn sentences(reply: &Value) -> Vec<String> {
    let drawn = reply
        .get("edges_drawn")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_string));
    sentence(reply).into_iter().chain(drawn).collect()
}

/// The link a reply describes, subject first (reflow2's `sentence_of`).
fn sentence(reply: &Value) -> Option<String> {
    let text = |key: &str| reply.get(key).and_then(Value::as_str);
    Some(kinds::common::drawn::sentence(
        text("from_id")?,
        text("edge_type")?,
        text("to_id")?,
    ))
}

/// `draw_edges`.
pub(crate) fn draw_edges(given: &Given<'_>, batch: &mut graph::Batch) -> Answer {
    let args: DrawEdges = match decode("draw_edges", &given.args) {
        Ok(args) => args,
        Err(answer) => return answer,
    };
    let unfit: Vec<Option<String>> = args.edges.iter().map(|item| unfit(given, item)).collect();
    let arguments = args
        .edges
        .iter()
        .filter_map(|item| item.arguments.as_object());
    let watched = match now_refuted::watch_links(batch, arguments) {
        Ok(watched) => watched,
        Err(answer) => return answer,
    };
    let drawn = match draw_all(batch, &args.edges, &unfit, args.check_only) {
        Ok(drawn) => drawn,
        Err(r) => return refused(r),
    };
    let applied = drawn.applied;
    // The links this call wrote that do not say how much of a requirement they cover (interface 10, section 11).
    let satisfying: Vec<graph::Link> = drawn
        .written
        .iter()
        .filter(|_| drawn.applied)
        .filter_map(|(_, _, drew)| match drew {
            Drew::Linked(Linked::Link(link)) => Some(link.clone()),
            _ => None,
        })
        .collect();
    let reply = match drawn_reply(given, &*batch, drawn) {
        Ok(reply) => reply,
        Err(answer) => return answer,
    };
    let budget = given.budget_chars.map_or(DEFAULT_REPLY_BUDGET_CHARS, |n| {
        usize::try_from(n).unwrap_or(usize::MAX)
    });
    // The items are fitted to the budget as reflow2 fits them, and the member is put on those still shown.
    let mut reply = reply;
    let held = crate::who_acted::take_off(
        reply.get_mut("written"),
        crate::who_acted::index_key,
        Some("reply"),
    );
    let mut reply = bound_reply(reply, budget, ITEMS_WHOLE);
    crate::who_acted::put_back(
        reply.get_mut("written"),
        crate::who_acted::index_key,
        Some("reply"),
        held,
    );
    if let Some(reply) = reply.as_object_mut() {
        crate::delivery_standing::on_a_write(&*batch, satisfying.iter(), reply);
        if applied && let Err(answer) = now_refuted::put(&*batch, &watched, reply) {
            return answer;
        }
    }
    Answer::data(reply)
}

/// The typed link tools whose link may name the claim that argues for it.
const ARGUED: [&str; 2] = ["depends_on", "satisfies"];

/// Beside a link that names in `argued_by` the claim that argues for it, what that claim reads (reflow2's
/// `edge_with_argument`), as the design stands once every item is drawn. One evaluator, `reasoning`, reads them all, made
/// for the first link that names one.
fn with_its_argument<'a>(
    reader: &'a graph::Batch,
    reasoning: &mut Option<Readings<'a>>,
    link: &graph::Link,
    out: &mut Map<String, Value>,
) -> Result<(), checks::ChecksError> {
    if !link.properties.contains_key("argued_by") {
        return Ok(());
    }
    let reasoning = match reasoning {
        Some(reasoning) => reasoning,
        None => reasoning.insert(Readings::of(reader, None)?),
    };
    if let Some(argument) = reasoning.of_a_link(link)? {
        out.insert("argument".into(), json!(argument));
    }
    Ok(())
}

/// The reply for what `draw_edges` did (reflow2's `bulk_edges::reply`). An item that drew an author link naming no
/// agent for one of its roles says so beside reflow2's fields, as `authored_by`'s own reply does, outside the budget
/// (interface 10, section 11).
fn drawn_reply(given: &Given<'_>, reader: &graph::Batch, drawn: Drawn) -> Result<Value, Answer> {
    let failures: Vec<Value> = drawn
        .failures
        .into_iter()
        .map(|f| json!({"index": f.index, "tool": f.tool, "error": with_pair_detail(f.error)}))
        .collect();
    let mut written: Vec<(usize, String, Value)> = Vec::with_capacity(drawn.written.len());
    let mut reasoning = None;
    for (index, tool, drew) in drawn.written {
        let mut reply = match &drew {
            Drew::Governed(governed) => Value::Object(governed_reply(given, governed)),
            Drew::Linked(linked) => linked_reply(given, linked),
        };
        if let (Drew::Linked(Linked::Link(link)), Value::Object(out)) = (&drew, &mut reply) {
            crate::who_acted::beside_link(reader, link, out)
                .map_err(|e| Answer::Failure(e.to_string()))?;
            if drawn.applied && ARGUED.contains(&tool.as_str()) {
                with_its_argument(reader, &mut reasoning, link, out)
                    .map_err(|e| Answer::Failure(e.to_string()))?;
            }
        }
        written.push((index, tool, reply));
    }
    let sentences: Vec<String> = written.iter().flat_map(|(_, _, r)| sentences(r)).collect();
    Ok(if drawn.check_only {
        json!({
            "check_only": true,
            "applied": false,
            "would_apply": failures.is_empty(),
            "would_draw": sentences,
            "failures": failures,
            "note": "every item ran its helper's own checks and nothing was written",
        })
    } else if drawn.applied {
        let written: Vec<Value> = written
            .into_iter()
            .map(|(index, tool, reply)| json!({"index": index, "tool": tool, "reply": reply}))
            .collect();
        json!({
            "applied": true,
            "drawn": sentences,
            "written": written,
            "failures": failures,
        })
    } else {
        json!({
            "applied": false,
            "failures": failures,
            "note": "NOTHING was written: fix the listed items and send the whole batch again — a bulk write is all \
                     or nothing",
        })
    })
}
