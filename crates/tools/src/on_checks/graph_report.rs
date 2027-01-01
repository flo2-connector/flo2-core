//! `graph_report`: the design rolled up in one read, as an agent parses it or, with `format: "markdown"`, as a
//! document a person reads.
//!
//! Drawn from reflow2 0.105.0's `tools/coherence.rs` (`graph_report`, `graph_report_markdown_kept`), with its words.
//! The whole list of checks is withheld unless `include_verifications` asks for it and the digest `loop_status`
//! gives stands in its place; the open increments are named by id unless `include_open_increments` asks for them in
//! full. `served_by` says whether the program is current, as `loop_status`' does. The saved copy's standing
//! (`export_standing`), the record behind the server (`behind_record`) and, in the document, the note that the
//! shared record moved are not carried, as `loop_status` does not carry them (interface 10, section 8).
//!
//! One field of the JSON report is flo2-core's own, `accepted_unscheduled`, as on `loop_status`'s reply (interface
//! 10, section 11; `crate::on_planning`): put on after the reply is held to its size, on a design with an open
//! increment, and every record of it listed when `include_open_increments` asks. The document holds none of it.
//!
//! A second is flo2-core's own, `delivery_standing`: the requirements the delivery line does not count because nothing says
//! how much of them is covered, or because a part is, and the checks behind the delivered that say what they did not show
//! (interface 10, section 11; `crate::delivery_standing`). The document gives the counts in the delivery line's own
//! paragraph.
//!
//! `no_longer_shown` and `shown_or_claimed`, flo2-core's own too, say what a failed run took back and which functions are only
//! claimed to work (`crate::what_checks_show`).
//!
//! `looked`, flo2-core's own too, says which of the gap checks looked and why the others did not (`crate::looked`); the
//! document says it in a section of its own where one did not.
//!
//! With `page`, an argument of flo2-core's own, it reports nothing here: it writes a page of the design and those it pins
//! (`page.rs`).

use crate::below::Below;
use serde_json::{Value, json};
use views::Results;

use checks::Until;
use checks::reports::graph_report::{GraphReport, markdown};
use checks::reports::loop_status::{OPEN_INCREMENTS_LISTED, digest, needing_attention};

use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply};
use crate::answer::{Answer, Reply};
use crate::on_checks::loop_status::served_by;
use crate::on_checks::page;
use crate::served::{AsksForAPicture, GivenOf};

/// What a trimmed reply says survives (reflow2's words).
const BOUND_HINT: &str = "Every count and id survives trimming; read a section's subject in full with get_node, or \
                          pass a larger budget_chars.";

/// The refusal of `format: "markdown"` beside an argument that shapes the JSON report (reflow2's words).
const MARKDOWN_ALONE: &str = "graph_report: `format: \"markdown\"` is the report as a document, which withholds the \
                              per-check roll, lists the oldest open increments and is not budgeted; \
                              `include_verifications`, `include_open_increments` and `budget_chars` shape the JSON \
                              report. Pass any of them, or `format: \"markdown\"` alone. Nothing was read.";

fn failed(e: impl std::fmt::Display) -> Answer {
    Answer::Failure(e.to_string())
}

/// Whether the argument is `true`.
fn flag<B: Below>(given: &GivenOf<'_, B>, name: &str) -> bool {
    given
        .args
        .get(name)
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// `graph_report`.
pub(crate) fn graph_report<B: Below>(
    given: &GivenOf<'_, B>,
    view: &B::View,
    picture: AsksForAPicture<'_>,
) -> Answer {
    if let Some(asked) = given.args.get(page::PAGE).filter(|asked| !asked.is_null()) {
        return page::page(given, view, asked, picture);
    }
    let include_verifications = flag(given, "include_verifications");
    let include_open_increments = flag(given, "include_open_increments");
    match given.args.get("format").and_then(Value::as_str) {
        None | Some("json") => {}
        Some("markdown") => {
            if include_verifications || include_open_increments || given.budget_chars.is_some() {
                return Answer::BadArguments(MARKDOWN_ALONE.to_string());
            }
            return match B::graph_report(view, &*given.views.kept_of(view)) {
                Ok(r) => {
                    let mut document = markdown(&r);
                    match crate::what_checks_show::in_a_document::<B>(
                        view,
                        &*given.views.kept_of(view),
                    ) {
                        Ok(words) => document.push_str(&words),
                        Err(e) => return failed(e),
                    }
                    match crate::looked::in_a_document::<B>(view, &*given.views.kept_of(view)) {
                        Ok(words) => document.push_str(&words),
                        Err(e) => return failed(e),
                    }
                    if let Some(words) = crate::on_planning::NOT_HERE {
                        document.push_str(&format!("\n## Open increments\n\n_{words}._\n"));
                    }
                    Answer::Reply(Reply::Prose(document))
                }
                Err(e) => failed(e),
            };
        }
        Some(other) => {
            return Answer::BadArguments(format!(
                "graph_report: `format` is `json` (the default) or `markdown`; got {other:?}."
            ));
        }
    }
    let report: GraphReport = match B::graph_report(view, &*given.views.kept_of(view)) {
        Ok(r) => r,
        Err(e) => return failed(e),
    };
    let roll = report.verifications.clone();
    let mut out = match serde_json::to_value(&report) {
        Ok(v) => v,
        Err(e) => return failed(e),
    };
    out["verifications"] = if include_verifications {
        json!(roll)
    } else {
        let claimed = match B::invalidated_verifications(view, &needing_attention(&roll)) {
            Ok(c) => c,
            Err(e) => return failed(e),
        };
        match digest(&roll, &claimed) {
            Ok(d) => d,
            Err(e) => return failed(e),
        }
    };
    let open = match B::open_increments(view, &*given.views.kept_of(view)) {
        Ok(o) => o,
        Err(e) => return failed(e),
    };
    out["open_increments"] = if include_open_increments {
        json!(open)
    } else {
        json!(open.by_id(OPEN_INCREMENTS_LISTED))
    };
    if let Some(words) = crate::on_planning::NOT_HERE {
        out["open_increments"] = words.into();
    }
    out["served_by"] = served_by(&given.session).0;
    let budget = given.budget_chars.map_or(DEFAULT_REPLY_BUDGET_CHARS, |b| {
        usize::try_from(b).unwrap_or(usize::MAX)
    });
    let mut reply = bound_reply(out, budget, BOUND_HINT);
    // What is accepted and scheduled for nothing (interface 10, section 11): flo2-core's own field, put on after
    // reflow2's reply is held to its size. The argument that lists every open increment lists every record
    // scheduled for none of them. On a design with no open increment nothing is asked and the reply is reflow2's.
    if open.open > 0 {
        match crate::on_planning::on_a_report::<B>(
            view,
            &*given.views.kept_of(view),
            include_open_increments,
            Until::none(),
        ) {
            Ok(Some(field)) => {
                if let Some(reply) = reply.as_object_mut() {
                    reply.insert(crate::on_planning::UNSCHEDULED.into(), field);
                }
            }
            Ok(None) => {}
            Err(e) => return failed(e),
        }
    }
    // What is not said of how much is delivered, beside the delivery line's counts of it (interface 10, section 11):
    // flo2-core's own field, put on last. When every link says how much it covers it is absent.
    match crate::delivery_standing::on_a_report::<B>(
        view,
        &*given.views.kept_of(view),
        None,
        Some(budget),
        false,
        Until::none(),
    ) {
        Ok(field) => {
            crate::unanswered::put_on(&mut reply, crate::delivery_standing::FIELD, field);
        }
        Err(e) => return failed(e),
    }
    // What a failed run took back, and what is shown and what only claimed: the same fields as on `loop_status`'s reply.
    match crate::what_checks_show::on_a_report::<B>(
        view,
        &*given.views.kept_of(view),
        Until::none(),
    ) {
        Ok(fields) => {
            for (name, field) in fields {
                crate::unanswered::put_on(&mut reply, name, field);
            }
        }
        Err(e) => return failed(e),
    }
    // Whether each gap check looked: the same field as on `detect_gaps`' reply.
    match crate::looked::on_a_report::<B>(view, &*given.views.kept_of(view), Until::none()) {
        Ok(field) => crate::unanswered::put_on(&mut reply, crate::looked::FIELD, Some(field)),
        Err(e) => return failed(e),
    }
    Answer::data(reply)
}
