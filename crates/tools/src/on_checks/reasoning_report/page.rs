//! One page of `reasoning_report` held to its size by returning fewer claims, each whole, and never every claim with its
//! words cut: the statements and the warrants are the argument.
//!
//! The claims give from the end of the page, down to one; `next_offset` and `remaining` say where the next page starts, and
//! `page` names the size the reply was held to. A claim that does not fit whole beside the summary comes in parts: its
//! head, which is all of it but its steps, the routes that fail toward it and its objections, and as many of those as fit,
//! each whole; `part_offset` reads on through them, and `next_offset` still goes on to the next claim. Only when the head
//! does not fit is no claim returned, with the size it needs. Prose is cut in the summary alone, and never below
//! [`NEVER_TRIM_BELOW`] characters; a size below what the summary takes then is answered at that, and says so.
//!
//! Drawn from reflow2 0.105.0's `crates/reflow2-mcp/src/tools/query.rs` (`reasoning_page`, `ClaimInParts`,
//! `fit_summary_beside_claims`), with its words and its arithmetic, since both show in the reply.

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use super::said_once::{Moved, move_the_reasons, say_once};
use crate::answer::budget::{NEVER_TRIM_BELOW, bound_reply_sampling_floor, chars_of};

/// The size a reply is held to, in characters.
#[derive(Debug, Clone, Copy)]
pub(super) struct Size {
    pub chars: usize,
    /// The caller named none.
    pub is_default: bool,
}

impl Size {
    fn said(self) -> String {
        let default = if self.is_default {
            " (the default)"
        } else {
            ""
        };
        format!("budget_chars {}{default}", self.chars)
    }

    fn holds(self, reply: &Value) -> bool {
        chars_of(reply) <= self.chars
    }

    /// The reply, with its summary cut to what its claims leave where it does not fit.
    fn fit(self, reply: Value) -> Value {
        if self.holds(&reply) {
            reply
        } else {
            fit_the_summary(reply, self.chars)
        }
    }
}

/// The lists of one claim that are read in turn when it is larger than its size, in the order they are read.
const PART_LISTS: [&str; 3] = ["support", "failed_routes", "objections"];

/// One claim as its head and its parts, each part one item of [`PART_LISTS`].
struct InParts {
    head: Map<String, Value>,
    parts: Vec<Value>,
    counts: [usize; 3],
}

impl InParts {
    fn of(claim: &Value) -> Self {
        let mut head = claim.as_object().cloned().unwrap_or_default();
        let mut parts = Vec::new();
        let counts = PART_LISTS.map(|list| {
            let Some(Value::Array(items)) = head.remove(list) else {
                return 0;
            };
            let count = items.len();
            for item in items {
                parts.push(json!({"part": parts.len(), "in": list, "item": item}));
            }
            count
        });
        Self {
            head,
            parts,
            counts,
        }
    }

    /// The premises that the steps among these parts take up.
    fn premises_in(&self, from: usize, to: usize) -> BTreeSet<&str> {
        let steps = self.parts[from..to].iter().filter(|p| p["in"] == "support");
        steps
            .filter_map(|p| p["item"]["premises"].as_array())
            .flatten()
            .filter_map(|p| p["id"].as_str())
            .collect()
    }

    /// "1 step of support, 15 failed routes and 2 objections".
    fn counted(&self) -> String {
        let said =
            |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        let [steps, routes, objections] = self.counts;
        format!(
            "{}, {} and {}",
            said(steps, "step of support", "steps of support"),
            said(routes, "failed route", "failed routes"),
            said(objections, "objection", "objections")
        )
    }
}

/// The size a page of this many characters is asked for with: rounded up past what was measured.
fn size_for(chars: usize) -> usize {
    (chars + 64).div_ceil(500) * 500
}

/// Add a sentence to what the page says of itself.
fn say_on_the_page(reply: &mut Value, sentence: &str) {
    if let Some(reads) = reply["page"]["reads"].as_str() {
        reply["page"]["reads"] = json!(format!("{reads} {sentence}"));
    }
}

/// A read before it is held to a size.
struct Read {
    size: Size,
    /// The reply but for its claims.
    summary: Map<String, Value>,
    /// The page's claims, the reasons of their premises in short.
    claims: Vec<Value>,
    /// And the reasons moved out of each.
    moved: Vec<Moved>,
    offset: usize,
    total: usize,
}

/// The page of the report, held to its size; from `part_offset`, the claim at its offset read in parts.
pub(super) fn held_to(full: Value, size: Size, part_offset: Option<usize>) -> Value {
    let Value::Object(mut summary) = full else {
        return full;
    };
    let mut claims = match summary.remove("claims") {
        Some(Value::Array(claims)) => claims,
        _ => Vec::new(),
    };
    let number = |field: &str, otherwise: usize| {
        let n = summary.get(field).and_then(Value::as_u64);
        n.map_or(otherwise, |n| usize::try_from(n).unwrap_or(usize::MAX))
    };
    let read = Read {
        size,
        offset: number("offset", 0),
        total: number("total_claims", claims.len()),
        moved: claims.iter_mut().map(move_the_reasons).collect(),
        claims,
        summary,
    };
    match (part_offset, read.claims.first()) {
        // Whatever the size, so that a reader who pages through a claim never has the place moved.
        (Some(from), Some(first)) => {
            let claim = InParts::of(first);
            let whole_needs = size_for(chars_of(&size.fit(read.page_of(1, None))));
            read.in_parts(&claim, from, whole_needs)
        }
        _ => read.whole_claims(),
    }
}

impl Read {
    /// How many claims remain after `end`, and where the next page starts.
    fn after(&self, end: usize) -> (usize, Option<usize>) {
        (
            self.total.saturating_sub(end),
            (end < self.total).then_some(end),
        )
    }

    /// The reply with these claims and this account of itself.
    fn reply<'m>(
        &self,
        claims: Vec<Value>,
        page: Value,
        moved: impl IntoIterator<Item = &'m Moved>,
    ) -> Value {
        let mut reply = self.summary.clone();
        reply.insert("claims".into(), Value::Array(claims));
        reply.insert("remaining".into(), page["remaining"].clone());
        match &page["next_offset"] {
            Value::Null => reply.remove("next_offset"),
            next => reply.insert("next_offset".into(), next.clone()),
        };
        reply.insert("page".into(), page);
        say_once(&mut reply, moved);
        Value::Object(reply)
    }

    /// The page with its first `keep` claims, each whole. `needs` is the size the next claim needs, when none fits.
    fn page_of(&self, keep: usize, needs: Option<usize>) -> Value {
        let (offset, total, allowed) = (self.offset, self.total, self.claims.len());
        let (remaining, next) = self.after(offset + keep);
        let fewer = if keep < allowed && keep > 0 {
            format!(
                " To fit, it returns {keep} of the {allowed} this page's `limit` allows; no claim is cut."
            )
        } else {
            String::new()
        };
        let on = match (needs, next) {
            (Some(n), Some(at)) => format!(
                " THE CLAIM AT offset {at} DOES NOT FIT beside the summary in this budget: it needs budget_chars {n}. \
                 Read on with `offset: {at}` and `budget_chars: {n}`, or read that claim alone with reasoning_report on \
                 its id. {remaining} remain."
            ),
            (None, Some(n)) => format!(" {remaining} remain: read on with `offset: {n}`."),
            (_, None) => " This is the last page.".to_string(),
        };
        let mut page = json!({
            "offset": offset,
            "returned": keep,
            "total": total,
            "remaining": remaining,
            "next_offset": next,
            "budget_chars": self.size.chars,
            "reads": format!(
                "{keep} of {total} claims, from offset {offset}, each WHOLE (its words in `says`, each step's rule and \
                 warrant, each premise's name and its reason in short; each premise's full reason once, in \
                 `premise_whys`), in proof order.{on} This reply was held to {}.{fewer} The summary lists cover the \
                 whole walk, not this page.",
                self.size.said()
            ),
        });
        if let Some(needs) = needs {
            page["claim_needs_budget_chars"] = json!(needs);
        }
        self.reply(self.claims[..keep].to_vec(), page, &self.moved[..keep])
    }

    /// As many of the claims as fit, each whole; the first in parts when it does not fit by itself.
    fn whole_claims(&self) -> Value {
        // Counted from what each claim takes, then settled on the reply itself: what the page says of itself moves its
        // size by a few characters.
        let costs: Vec<usize> = self.claims.iter().map(chars_of).collect();
        let mut keep = costs.len();
        let mut spent =
            chars_of(&self.page_of(0, None)) + costs.iter().sum::<usize>() + keep.saturating_sub(1);
        while keep > 1 && spent > self.size.chars {
            keep -= 1;
            spent -= costs[keep] + 1;
        }
        let mut reply = self.page_of(keep, None);
        while keep > 1 && !self.size.holds(&reply) {
            keep -= 1;
            reply = self.page_of(keep, None);
        }
        let reply = self.size.fit(reply);
        match self.claims.first() {
            Some(first) if !self.size.holds(&reply) => {
                self.in_parts(&InParts::of(first), 0, size_for(chars_of(&reply)))
            }
            _ => reply,
        }
    }

    /// The first claim as its head and as many of its parts from `from` as fit, each whole.
    fn in_parts(&self, claim: &InParts, from: usize, whole_needs: usize) -> Value {
        let page = |count: usize, part_needs: Option<usize>| {
            self.size
                .fit(self.page_in_parts(claim, from, count, whole_needs, part_needs))
        };
        // More parts leave the summary less room, so whether a page fits turns once from yes to no: found by halving.
        let mut best = Some(page(0, None)).filter(|p| self.size.holds(p));
        let (mut fits, mut most) = (0, claim.parts.len().saturating_sub(from));
        while best.is_some() && fits < most {
            let middle = (fits + most).div_ceil(2);
            let tried = page(middle, None);
            if self.size.holds(&tried) {
                fits = middle;
                best = Some(tried);
            } else {
                most = middle - 1;
            }
        }
        if fits == 0 && from < claim.parts.len() {
            let needs = size_for(chars_of(&page(1, None)));
            let reply = page(0, Some(needs));
            return if self.size.holds(&reply) {
                reply
            } else {
                self.without_the_claim(reply, whole_needs)
            };
        }
        best.unwrap_or_else(|| self.without_the_claim(page(0, None), whole_needs))
    }

    fn page_in_parts(
        &self,
        claim: &InParts,
        from: usize,
        count: usize,
        whole_needs: usize,
        part_needs: Option<usize>,
    ) -> Value {
        let offset = self.offset;
        let parts = claim.parts.len();
        let start = from.min(parts);
        let stop = start.saturating_add(count).min(parts);
        let left = parts - stop;
        let next_part = (stop < parts).then_some(stop);
        let carried = if parts == 0 {
            "It has no parts, so the head is the whole of it.".to_string()
        } else if stop - start == 1 {
            format!("This page carries part {start} of {parts} in `parts`.")
        } else if stop > start {
            let last = stop - 1;
            format!("This page carries parts {start} to {last} of {parts} in `parts`.")
        } else if from >= parts {
            format!(
                "part_offset {from} is past its last part: it has {parts}, numbered from 0, so this page carries none."
            )
        } else {
            "This page carries none of them.".to_string()
        };
        let on = match (part_needs, next_part) {
            (Some(needs), Some(at)) => format!(
                "THE PART AT part_offset {at} DOES NOT FIT beside the head and the summary in this budget: it needs \
                 budget_chars {needs}. Read on with `offset: {offset}`, `part_offset: {at}` and `budget_chars: \
                 {needs}`. {left} part(s) remain."
            ),
            (None, Some(at)) => format!(
                "{left} part(s) remain: read on with `offset: {offset}` and `part_offset: {at}`."
            ),
            (_, None) => "No part of it remains after this page.".to_string(),
        };
        let held = self.size.said();
        let counts: Map<String, Value> = PART_LISTS
            .iter()
            .zip(claim.counts)
            .map(|(list, n)| ((*list).to_string(), json!(n)))
            .collect();
        let mut in_parts = json!({
            "counts": counts,
            "total": parts,
            "part_offset": from,
            "returned": stop - start,
            "remaining": left,
            "next_part_offset": next_part,
            "claim_needs_budget_chars": whole_needs,
            "reads": format!(
                "THIS CLAIM IS READ IN PARTS: its whole read needs budget_chars {whole_needs}, and this reply was held \
                 to {held}. So it comes as its HEAD (what it says, how it reads and why, and all it carries but its \
                 parts) and its PARTS, each whole: {}, {parts} part(s) in all, in that order. Each part names the list \
                 it belongs to (`in`); on this page the claim's own `support`, `failed_routes` and `objections` are not \
                 listed, only counted here. {carried} {on}",
                claim.counted()
            ),
        });
        if let Some(needs) = part_needs {
            in_parts["part_needs_budget_chars"] = json!(needs);
        }
        let mut head = claim.head.clone();
        head.insert("in_parts".into(), in_parts);
        head.insert("parts".into(), json!(claim.parts[start..stop]));

        let total = self.total;
        let id = head["id"].as_str().unwrap_or_default().to_string();
        let (remaining, next) = self.after(offset + 1);
        let after = match next {
            Some(n) => {
                format!(" {remaining} claim(s) remain after it: read on with `offset: {n}`.")
            }
            None => " It is the last claim.".to_string(),
        };
        let page = json!({
            "offset": offset,
            "returned": 1,
            "total": total,
            "remaining": remaining,
            "next_offset": next,
            "budget_chars": self.size.chars,
            "claim_in_parts": id,
            "part_offset": from,
            "next_part_offset": next_part,
            "claim_needs_budget_chars": whole_needs,
            "reads": format!(
                "1 of {total} claims, from offset {offset}: {id} IS LARGER THAN THIS BUDGET, so it comes as its head and \
                 its parts, each whole; its `in_parts` says which parts this page carries and how to read the rest \
                 (`part_offset`).{after} This reply was held to {held}. The summary lists cover the whole walk, not this \
                 page."
            ),
        });
        // The reasons of the premises on this page, and no others.
        let premises = claim.premises_in(start, stop);
        let mut moved = self.moved.first().cloned().unwrap_or_default();
        moved.retain(|id, _| premises.contains(id.as_str()));
        self.reply(vec![Value::Object(head)], page, [&moved])
    }

    /// The reply when the claim's head does not fit beside the summary: no claim, and the size it needs. When the summary by
    /// itself passes the size at the least it takes, that and the claim's head, `with_the_head`.
    fn without_the_claim(&self, mut with_the_head: Value, whole_needs: usize) -> Value {
        let head_needs = size_for(chars_of(&with_the_head));
        let mut reply = self.page_of(0, Some(whole_needs));
        say_on_the_page(
            &mut reply,
            &format!(
                "Its head alone, with its parts read in turn (`part_offset`), needs budget_chars {head_needs}."
            ),
        );
        reply["page"]["head_needs_budget_chars"] = json!(head_needs);
        let reply = self.size.fit(reply);
        if self.size.holds(&reply) {
            return reply;
        }
        let least = chars_of(&with_the_head);
        say_on_the_page(
            &mut with_the_head,
            &format!(
                "THE SUMMARY ALONE IS OVER budget_chars {} AT ITS FLOOR (every count, one entry of each list, each name \
                 at {NEVER_TRIM_BELOW} characters): that floor and the claim's head, about {least} characters, are the \
                 least this read answers.",
                self.size.chars
            ),
        );
        settle_reply_chars(&mut with_the_head);
        with_the_head
    }
}

/// Make `budget.reply_chars` count the reply it is in: twice, since its own digits are among what it counts.
fn settle_reply_chars(reply: &mut Value) {
    if reply.get("budget").is_some_and(Value::is_object) {
        for _ in 0..2 {
            reply["budget"]["reply_chars"] = json!(chars_of(reply));
        }
    }
}

const CUT_HINT: &str = "The claims are whole; what was cut is outside them. Read one claim with reasoning_report on its id, \
     or pass a larger budget_chars.";

/// The reply with its summary cut to what the claims leave of the budget: prose first, then items of its lists, as the
/// `budget` it then carries says. The claims, the page and the reasons said once stay whole.
fn fit_the_summary(reply: Value, budget: usize) -> Value {
    let Value::Object(mut summary) = reply else {
        return reply;
    };
    let claims = summary.remove("claims").unwrap_or_default();
    let page = summary.remove("page").unwrap_or_default();
    let mut kept_whole = 0;
    let mut whole = Map::new();
    for key in ["premise_whys", "premise_whys_note", "advisories"] {
        if let Some(value) = summary.remove(key) {
            kept_whole += key.len() + 4 + chars_of(&value);
            whole.insert(key.to_string(), value);
        }
    }
    let mut room = budget.saturating_sub(chars_of(&claims) + chars_of(&page) + kept_whole + 32);
    whole.insert("claims".into(), claims);
    whole.insert("page".into(), page);
    let summary = Value::Object(summary);
    let cut_to = |room: usize| {
        let mut reply =
            bound_reply_sampling_floor(summary.clone(), room, CUT_HINT, NEVER_TRIM_BELOW);
        if let Some(fields) = reply.as_object_mut() {
            fields.extend(whole.clone());
        }
        name_the_callers_budget(&mut reply, room, budget);
        settle_reply_chars(&mut reply);
        reply
    };
    let mut reply = cut_to(room);
    // The summary is given what the reply leaves unused, while it fits.
    for _ in 0..6 {
        let used = chars_of(&reply);
        if used >= budget || room >= budget {
            break;
        }
        let more = (room + (budget - used)).min(budget);
        let tried = cut_to(more);
        if chars_of(&tried) > budget {
            break;
        }
        room = more;
        reply = tried;
    }
    while room > 0 && chars_of(&reply) > budget {
        room = room.saturating_sub((chars_of(&reply) - budget).max(64));
        reply = cut_to(room);
    }
    reply
}

/// Have the account of what was cut name the budget the caller gave, and the room it left the summary.
fn name_the_callers_budget(reply: &mut Value, room: usize, budget: usize) {
    let Some(cut) = reply.get_mut("budget").filter(|b| b.is_object()) else {
        return;
    };
    let room = cut["budget_chars"].as_u64().unwrap_or(room as u64);
    cut["budget_chars"] = json!(budget);
    cut["summary_room"] = json!(room);
    cut["reply_chars"] = json!(0);
    if let Some(note) = cut["note"].as_str() {
        cut["note"] = json!(note.replacen(
            &format!("against a budget of {room},"),
            &format!(
                "outside its whole claims, against the {room} characters the claims leave of budget_chars {budget},"
            ),
            1,
        ));
    }
}
