//! Holding a reply to its size (detailed design 11: reflow2's `reply_budget.rs` is kept with `answer.rs`, for the
//! handlers and `callpath`'s stage 10).
//!
//! Brought over from reflow2 0.105.0 `crates/reflow2-mcp/src/reply_budget.rs`, unchanged but for two things: the
//! parameter block for a tool whose only argument is its budget (`BudgetReq`) is not carried, because `tools`
//! checks every call's arguments against the captured list (`arguments.rs`); and the default, which reflow2 keeps
//! in its detection code, is written here. reflow2's own account of why the module exists follows.
//!
//! ONE place a reply is bounded, so a tenth tool cannot quietly miss it.
//!
//! ⭐ WHY THIS MODULE EXISTS AT ALL. Measured 2026-09-13 against reflow2's own
//! 4,403-node design (`fact:the-unbounded-reply-sweep-2026-09-13`): of 181
//! served tools, THREE accepted a reply budget — `detect_gaps`, `reviewed_gaps`
//! and `topic_report` — and each of the three had rolled its own trimming by
//! hand, after somebody met that tool's overflow personally. Nine other read
//! tools returned more than the 30,000-character default with no bound at all:
//!
//! ```text
//!     126,377  confirmation_ledger     4.2x
//!     118,246  describe_schema         3.9x
//!      89,238  invalidated_findings    3.0x
//!      76,155  evidence_report         2.5x
//!      61,669  get_instructions        2.1x
//!      57,449  detect_defects          1.9x
//!      34,319  export_surface          1.1x
//!      30,489  list_skills             1.0x
//!       9-16MB compare_designs         (on two real exports)
//! ```
//!
//! Three fixed one at a time against 178 not fixed is the instance-not-class
//! pattern `fact:the-parallel-batch-class-recurred-because-only-its-instance-was-fixed`
//! already records on this project. A fourth bespoke trimmer would have been a
//! fourth instance, so the trimming lives here instead.
//!
//! 🛑 THE FAILURE THIS STOPS IS NOT A SLOW CALL. It is the CLIENT refusing the
//! reply, at which point the session sees a wall of harness text and reflow2
//! never gets to suggest narrowing. A reader who receives nothing cannot be
//! told to narrow their question.
//!
//! ⭐ THE RULE THE TRIM FOLLOWS: **a shorter answer is never a quieter one.**
//! Numbers are never touched — every count, total and tally survives at full
//! precision. What is withheld is PROSE, and only then list length — every
//! list by the characters it costs, each one named — and the reply always says
//! which happened and how much it dropped. The reply that has to fit is the
//! one the client receives, its `budget` block included. That ordering is
//! deliberate: on every tool measured above, the bytes are in long `statement`,
//! `rationale`, `reason`, `note` and `description` fields, while the part a
//! reader acts on is the counts and the ids.
//!
//! ⚠️ WHAT THIS DOES NOT COVER. `export_graph` is excluded on purpose and must
//! stay excluded: its job IS the whole document, and a truncated export is not
//! a smaller answer but a corrupt one. It needs streaming or a file path, which
//! is a different change. See the same finding.

use serde_json::{Value, json};

/// The default ceiling: 30,000 characters, as reflow2 0.105.0 (`reflow2-core/src/detect.rs`).
pub const DEFAULT_REPLY_BUDGET_CHARS: usize = 30_000;

/// String lengths tried in order before list length is touched at all.
///
/// Prose is cut progressively rather than in one step so a reply that is
/// slightly over budget keeps nearly all of its text, and only a reply that is
/// wildly over loses most of it. The last rung matches the 240 characters
/// `reviewed_gaps` chose by hand, so behaviour there is unchanged.
const PROSE_RUNGS: [usize; 6] = [4000, 2000, 800, 240, 120, 0];

/// A string this short is NEVER trimmed, at any rung — it is a name, an id, an
/// enum value or a status, not prose.
///
/// ⭐ THIS IS WHAT MAKES THE 0 RUNG SAFE, and the 0 rung is what lets a reply
/// keep a COMPLETE list while dropping the prose hanging off it. Without the
/// floor, trimming to 0 would blank every type name in `describe_schema` and
/// leave a vocabulary of `…` — complete in shape and empty of content, which is
/// the quiet-answer failure in its purest form. A `sha256:` hash is 71. An id can
/// be longer than this, and is kept by [`names_a_record`].
pub(crate) const NEVER_TRIM_BELOW: usize = 80;

/// Serialized size of a value, in characters — the same measure every budget
/// in this codebase is stated in.
#[must_use]
pub fn chars_of(v: &Value) -> usize {
    v.to_string().len()
}

/// A search of every design of a hub held to `budget` characters, as reflow2 0.105.0 holds it: whole hits and designs
/// given up from the end of their lists, every count kept. `callpath` asks it, as the reply is put together there.
pub fn hold_a_merged_search(reply: Value, budget: usize) -> Value {
    bound_reply_rows_first(
        reply,
        budget,
        "raise `budget_chars`, lower `limit`, or search one member with `member`",
        &["designs_searched", "hits"],
        &[],
    )
}

/// The size a reply of every design of a hub is held to when its tool takes none: under the 30,000 of a tool that does,
/// by room for what a host puts round a reply it passes on.
pub const EVERY_DESIGN_REPLY_CHARS: usize = 27_000;

/// What a design's own reply says of itself when it was held to its share of a reply of every design.
const HELD: &str = "held_to_a_share";

/// The most characters one of `sizes` may take when all of them together may take `room`: what is smaller than its
/// share is whole, and what it leaves goes to the others.
#[must_use]
pub fn fair_share(sizes: &[usize], room: usize) -> usize {
    let mut sizes = sizes.to_vec();
    sizes.sort_unstable();
    let (mut left, mut designs) = (room, sizes.len());
    for size in sizes {
        let share = left / designs;
        if size > share {
            return share;
        }
        left -= size;
        designs -= 1;
    }
    room
}

/// The reply of every design of a hub held to `budget` characters, whatever each design's own came to. A reply that
/// fits is returned as it is. Over it, each design has a fair share: a design's reply that fits its share is whole, and
/// another keeps whole fields, the smallest first, and says which it leaves out and the call that answers all of it. No
/// number is changed and no list is cut short: a list is there, or its name with how many entries it has. Only a
/// document (`text`) is cut, at the end of a line. No design is left out, so a budget too small for that is passed. A
/// hub alone answers as its one design does, at that design's own least size.
#[must_use]
pub fn hold_every_design(mut reply: Value, budget: usize, tool: &str) -> Value {
    if chars_of(&reply) <= budget {
        return reply;
    }
    let alone = |parts: &Value| parts.as_object().is_none_or(|parts| parts.len() < 2);
    if reply.get("by_design").is_none_or(alone) {
        return reply;
    }
    let Some(Value::Object(mut parts)) = reply.get_mut("by_design").map(Value::take) else {
        return reply;
    };
    if let Some(Value::String(note)) = reply.get_mut("view_note") {
        note.push_str(&format!(
            " The designs' replies together were over budget_chars {budget}, so each has a share of it. One that says \
             `{HELD}` keeps whole fields only: `left_out` names each field that is not here, with how many entries a \
             list has, and `call` gives all of it."
        ));
    }
    // What stands round the replies: the rest of the reply, and each design's id with its quotes, colon and comma.
    let round = chars_of(&reply) + parts.keys().map(|id| id.len() + 4).sum::<usize>();
    let sizes: Vec<usize> = parts.values().map(chars_of).collect();
    let share = fair_share(&sizes, budget.saturating_sub(round));
    for (design, part) in &mut parts {
        if chars_of(part) > share {
            *part = held_to_a_share(part.take(), share, tool, design);
        }
    }
    reply["by_design"] = Value::Object(parts);
    reply
}

/// One design's reply in `share` characters, for [`hold_every_design`].
fn held_to_a_share(part: Value, share: usize, tool: &str, design: &str) -> Value {
    let full_chars = chars_of(&part);
    let Value::Object(mut fields) = part else {
        return part;
    };
    let text = match fields.get("text") {
        Some(Value::String(text)) => Some(text.clone()),
        _ => None,
    };
    let entries = |v: &Value| v.as_array().map_or(Value::Null, |list| json!(list.len()));
    let mut left_out: serde_json::Map<String, Value> = fields
        .iter()
        .map(|(k, v)| (k.clone(), entries(v)))
        .collect();
    let said = |left_out: Value| {
        json!({
            "full_chars": full_chars,
            "left_out": left_out,
            "call": format!("{tool} with the same arguments and `member`: \"{design}\""),
        })
    };
    let mut by_size: Vec<(usize, String)> = fields
        .iter()
        .map(|(k, v)| (chars_of(v), k.clone()))
        .collect();
    by_size.sort_unstable();

    let mut kept = serde_json::Map::new();
    kept.insert(HELD.into(), said(json!(left_out)));
    if chars_of(&json!(kept)) > share {
        // Not even the names of the fields fit: how many there are.
        return json!({ HELD: said(json!(left_out.len())) });
    }
    for (_, name) in by_size {
        let (Some(value), Some(was)) = (fields.remove(&name), left_out.remove(&name)) else {
            continue;
        };
        let mut with_it = kept.clone();
        with_it.insert(name.clone(), value);
        with_it.insert(HELD.into(), said(json!(left_out)));
        if chars_of(&json!(with_it)) > share {
            left_out.insert(name, was);
            break;
        }
        kept = with_it;
    }
    let Some(text) = text.filter(|_| left_out.contains_key("text")) else {
        return Value::Object(kept);
    };
    // A document: as many of its first lines as there is room for.
    let mut end = text.len().min(share);
    while end > 0 {
        end = text.floor_char_boundary(end);
        end = text[..end].rfind('\n').unwrap_or(0);
        let mut with_it = kept.clone();
        with_it.insert("text".into(), json!(text[..end]));
        left_out.insert(
            "text".into(),
            json!({"characters": text.len(), "shown": end}),
        );
        with_it.insert(HELD.into(), said(json!(left_out)));
        let now = chars_of(&json!(with_it));
        if now <= share {
            return Value::Object(with_it);
        }
        end = end.saturating_sub(now - share);
    }
    Value::Object(kept)
}

/// Truncate every string longer than `limit`, recursively, leaving numbers,
/// booleans, nulls and object KEYS untouched.
///
/// Keys are preserved because they are structure rather than prose: a reader
/// who gets `statement` back as `stat…` cannot tell what was withheld from
/// what was never there. Short strings are left alone, and so is an id of any
/// length, by its field or by its shape: cut, it names no record, and a reader
/// can open nothing by it. reflow2 cuts one over [`NEVER_TRIM_BELOW`]
/// characters, and of flo2's own 3,638 records 861 have a longer one (measured
/// 2026-12-24).
fn truncate_prose(v: &Value, limit: usize, cut: &mut usize) -> Value {
    truncate_prose_of("", v, limit, cut)
}

/// Whether a field of this name holds ids: `id`, `node_id`, `affected_ids`.
fn holds_ids(field: &str) -> bool {
    matches!(field, "id" | "ids") || field.ends_with("_id") || field.ends_with("_ids")
}

/// Whether a text is shaped as an id is, whatever field it is in (an edge's `from`, a list of `seeds`): one word of plain
/// characters with a `:` in it. A longer one than any id is data written with no space, such as a value kept as JSON.
fn names_a_record(text: &str) -> bool {
    text.len() <= 512
        && text.contains(':')
        && text
            .bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'{' | b'['))
}

/// The same for the value of the field `field`; a list's entries are of the field the list is in.
fn truncate_prose_of(field: &str, v: &Value, limit: usize, cut: &mut usize) -> Value {
    match v {
        Value::String(s) => {
            let n = s.chars().count();
            if n > limit && n > NEVER_TRIM_BELOW && !holds_ids(field) && !names_a_record(s) {
                *cut += 1;
                let kept: String = s.chars().take(limit).collect();
                Value::String(format!("{kept}…"))
            } else {
                v.clone()
            }
        }
        Value::Array(a) => Value::Array(
            a.iter()
                .map(|x| truncate_prose_of(field, x, limit, cut))
                .collect(),
        ),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| (k.clone(), truncate_prose_of(k, x, limit, cut)))
                .collect(),
        ),
        _ => v.clone(),
    }
}

/// One list the budget may shorten: an array reached through object keys
/// alone (`design.added`, `edges_removed`), never one nested inside another
/// list's element — a sub-list inside an item is part of that item, and
/// shortening it would leave the item quietly incomplete.
struct ListSlot {
    path: String,
    /// What each element costs on the wire, in characters, in order.
    costs: Vec<usize>,
    /// How many entries are kept, from the front.
    keep: usize,
}

impl ListSlot {
    fn total(&self) -> usize {
        self.costs.len()
    }
    /// The characters the kept entries cost, commas included.
    fn kept_chars(&self) -> usize {
        self.costs[..self.keep].iter().sum::<usize>() + self.keep.saturating_sub(1)
    }
}

/// Every list the budget may shorten, with what each entry costs.
fn collect_lists(v: &Value, path: &str, out: &mut Vec<ListSlot>) {
    match v {
        Value::Array(a) if !a.is_empty() => out.push(ListSlot {
            path: path.to_string(),
            costs: a.iter().map(chars_of).collect(),
            keep: a.len(),
        }),
        Value::Object(o) => {
            for (k, x) in o {
                let p = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                };
                collect_lists(x, &p, out);
            }
        }
        _ => {}
    }
}

/// Take `excess` characters out of the lists, by the characters they cost:
/// the list costing the most gives first, one entry from its tail at a time,
/// so a short list stays whole for as long as a long one can still give. Stops
/// at a floor of one entry per list. Returns how much was taken.
fn shorten_by_chars(lists: &mut [ListSlot], mut excess: usize) -> usize {
    use std::collections::BinaryHeap;
    let mut heap: BinaryHeap<(usize, usize)> = lists
        .iter()
        .enumerate()
        .filter(|(_, l)| l.keep > 1)
        .map(|(i, l)| (l.kept_chars(), i))
        .collect();
    let mut taken = 0usize;
    while excess > 0 {
        let Some((_, i)) = heap.pop() else { break };
        let l = &mut lists[i];
        // The entry's characters and the comma before it.
        let saved = l.costs[l.keep - 1] + 1;
        l.keep -= 1;
        taken += saved;
        excess = excess.saturating_sub(saved);
        if l.keep > 1 {
            heap.push((l.kept_chars(), i));
        }
    }
    taken
}

/// `body` with every shortened list capped at what it keeps.
fn apply_caps(body: &Value, lists: &[ListSlot]) -> Value {
    let mut out = body.clone();
    for l in lists.iter().filter(|l| l.keep < l.total()) {
        out = cap_array_at(&out, &l.path, l.keep);
    }
    out
}

/// Cap the array at `path` to `keep` entries.
fn cap_array_at(v: &Value, path: &str, keep: usize) -> Value {
    fn walk(v: &Value, parts: &[&str], keep: usize) -> Value {
        if parts.is_empty() {
            return match v {
                Value::Array(a) => Value::Array(a.iter().take(keep).cloned().collect()),
                // A map whose entries are rows (bound_reply_rows_first's
                // `only` may name one): its first `keep` entries.
                Value::Object(o) => Value::Object(
                    o.iter()
                        .take(keep)
                        .map(|(k, x)| (k.clone(), x.clone()))
                        .collect(),
                ),
                _ => v.clone(),
            };
        }
        match v {
            Value::Object(o) => Value::Object(
                o.iter()
                    .map(|(k, x)| {
                        if k == parts[0] {
                            (k.clone(), walk(x, &parts[1..], keep))
                        } else {
                            (k.clone(), x.clone())
                        }
                    })
                    .collect(),
            ),
            _ => v.clone(),
        }
    }
    let parts: Vec<&str> = path.split('.').filter(|p| !p.is_empty()).collect();
    walk(v, &parts, keep)
}

/// What a bounded reply says about itself, assembled once per candidate so
/// its own size is counted against the budget — the client receives the block
/// too, so a reply that fit "before its budget block" did not fit.
struct Block<'a> {
    budget: usize,
    full_chars: usize,
    prose_limit: usize,
    fields_trimmed: usize,
    list_note: String,
    lists_shortened: Vec<Value>,
    hint: &'a str,
    /// Where the prose was cut, when it was cut in one list only
    /// ([`bound_reply_list_first`]); `None` means anywhere in the reply.
    prose_in: Option<&'a str>,
}

impl Block<'_> {
    fn value(&self, reply_chars: usize) -> Value {
        let place = self
            .prose_in
            .map(|p| format!(" in `{p}`"))
            .unwrap_or_default();
        // No text cut (rows alone made it fit) says so, rather than "0 text
        // field(s) cut to 0 characters".
        let prose = if self.fields_trimmed == 0 && !self.lists_shortened.is_empty() {
            "No text was cut.".to_string()
        } else {
            format!(
                "What was withheld is PROSE{place}: {} text field(s) cut to {} characters.",
                self.fields_trimmed, self.prose_limit
            )
        };
        let note = format!(
            "WITHHELD TO FIT. The whole answer is {} characters against a budget of {}, which \
             is the size at which a client refuses the reply outright — and a reader who \
             receives nothing cannot be told to narrow their question. {prose} Every number, \
             count and id is untouched and at full precision, so a shorter answer here is never \
             a quieter one.{} Raise `budget_chars` if this client has the room. {}",
            self.full_chars, self.budget, self.list_note, self.hint
        );
        let mut block = json!({
            "applied": true,
            "budget_chars": self.budget,
            "full_chars": self.full_chars,
            "reply_chars": reply_chars,
            "prose_limit": self.prose_limit,
            "fields_trimmed": self.fields_trimmed,
            "note": note,
        });
        if !self.lists_shortened.is_empty() {
            block["lists_shortened"] = Value::Array(self.lists_shortened.clone());
        }
        block
    }

    /// The reply: `body` carrying the block, its `reply_chars` the size of
    /// the reply it sits in (settled by a short fixpoint, since the number is
    /// part of what it measures).
    fn assemble(&self, body: &Value) -> Value {
        let mut reply_chars = chars_of(body);
        let mut out = Value::Null;
        for _ in 0..4 {
            out = match body {
                Value::Object(o) => {
                    let mut o = o.clone();
                    o.insert("budget".to_string(), self.value(reply_chars));
                    Value::Object(o)
                }
                // A bare array or scalar has nowhere to carry the block, so it
                // is wrapped rather than silently returned without its own
                // explanation.
                other => json!({"items": other, "budget": self.value(reply_chars)}),
            };
            let n = chars_of(&out);
            if n == reply_chars {
                break;
            }
            reply_chars = n;
        }
        out
    }
}

/// Bound `full` to `budget` characters, withholding prose first and list
/// length only if prose was not enough.
///
/// Returns the value unchanged when it already fits — including the absence of
/// any `budget` key, so a reply that never needed trimming is byte-identical to
/// what the tool returned before this module existed.
///
/// `hint` is the one tool-specific sentence: where to read the withheld detail
/// (`"read one in full with get_node on its id"`, `"narrow with scope"`). It is
/// required rather than optional because a reply that says what it dropped and
/// not how to get it back has told the reader only the bad half.
/// Whether shortening a LIST is an honest answer for this tool.
///
/// 🛑 THIS IS OPT-IN AND THE DEFAULT IS NO, because the first version of this
/// module capped lists for everybody and a committed test caught it within the
/// hour: `describe_schema` went from 65 edge types to ONE, still shaped like a
/// complete vocabulary. That is the exact failure this module's own rule
/// forbids — a shorter answer that is also a quieter one — and no note attached
/// to a gutted list makes it safe, because the caller's next move is to believe
/// the design has one edge type.
///
/// Say `Sampling::Allowed` only where a partial list still answers the question
/// asked and a `total` beside it makes the sample legible. Say `Forbidden`
/// wherever completeness IS the answer: a vocabulary, a catalogue an agent
/// picks from, a list of everything that exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sampling {
    /// A partial list plus its true count still answers the question.
    Allowed,
    /// Completeness is the answer. Over budget, overflow LOUDLY instead.
    Forbidden,
}

/// Bound a reply, trimming prose only — never list length.
///
/// The right default: on every tool measured, the bytes are in long prose
/// fields while the part a reader acts on is the counts, the ids and the
/// completeness of the list.
#[must_use]
pub(crate) fn bound_reply(full: Value, budget: usize, hint: &str) -> Value {
    bound_reply_with(full, budget, hint, Sampling::Forbidden, None)
}

/// Bound a reply, and permit shortening its lists if prose alone could not
/// make it fit: every list gives by the characters it costs, the longest
/// first, down to a floor of one entry, and the budget block names each one
/// shortened (`lists_shortened: [{path, shown, total}]`). See [`Sampling`]
/// before reaching for this.
///
/// Until 2026-10-12 only the ONE list with the most entries was shortened,
/// halved down to one entry, and every other list stayed whole: measured on
/// flo2.io, `compare_designs` with a 4,000 budget answered 1,421,523
/// characters, one id list of 608,049 characters among several.
#[must_use]
pub(crate) fn bound_reply_sampling(full: Value, budget: usize, hint: &str) -> Value {
    bound_reply_with(full, budget, hint, Sampling::Allowed, None)
}

/// [`bound_reply_sampling`], shortening ONLY the lists named in `only` — a
/// path ending in `.` names every list directly under that object, any other
/// is one list's exact path. Every other list stays whole, at any budget: for
/// a reply that is a sample of findings beside lists that say WHAT was asked
/// (which designs were composed, which were not), where a sample of the
/// second kind would be a quieter answer wearing a complete one's shape.
#[must_use]
// Not called yet: carried from reflow2 for a tool of a later build.
#[allow(dead_code)]
pub(crate) fn bound_reply_sampling_only(
    full: Value,
    budget: usize,
    hint: &str,
    only: &[&str],
) -> Value {
    bound_reply_with(full, budget, hint, Sampling::Allowed, Some(only))
}

/// [`bound_reply_sampling`] whose prose is NEVER CUT BELOW `floor`
/// characters: the last rung keeps the first `floor` characters of a longer
/// string and marks the cut, where the usual last rung keeps none. For a reply
/// whose prose is NAMES a reader recognises an item by, which the 0 rung
/// blanked to "…" (reasoning_report's summary: argument names with pinpoint
/// cites routinely pass 80 characters,
/// fact:the-zero-rung-blanks-every-name-over-80-characters-so-a-reasoning-summary-reads-as-dots-2026-10-25).
/// Lists give rows after that, as in [`bound_reply_sampling`].
#[must_use]
// Not called yet: carried from reflow2 for a tool of a later build.
#[allow(dead_code)]
pub(crate) fn bound_reply_sampling_floor(
    full: Value,
    budget: usize,
    hint: &str,
    floor: usize,
) -> Value {
    let rungs: Vec<usize> = PROSE_RUNGS
        .iter()
        .copied()
        .filter(|r| *r > floor)
        .chain(std::iter::once(floor))
        .collect();
    bound_reply_rungs(full, budget, hint, Sampling::Allowed, None, &rungs)
}

#[must_use]
fn bound_reply_with(
    full: Value,
    budget: usize,
    hint: &str,
    sampling: Sampling,
    only: Option<&[&str]>,
) -> Value {
    bound_reply_rungs(full, budget, hint, sampling, only, &PROSE_RUNGS)
}

#[must_use]
fn bound_reply_rungs(
    full: Value,
    budget: usize,
    hint: &str,
    sampling: Sampling,
    only: Option<&[&str]>,
    rungs: &[usize],
) -> Value {
    let full_chars = chars_of(&full);
    if full_chars <= budget {
        return full;
    }
    let mut block = Block {
        budget,
        full_chars,
        prose_limit: rungs.last().copied().unwrap_or(0),
        fields_trimmed: 0,
        list_note: String::new(),
        lists_shortened: Vec::new(),
        hint,
        prose_in: None,
    };

    // ① Prose first, progressively. Numbers and ids are never candidates. The
    //    reply that has to fit is the one the client receives, block included.
    let mut body = full.clone();
    for &rung in rungs {
        let mut cut = 0usize;
        body = truncate_prose(&full, rung, &mut cut);
        block.prose_limit = rung;
        block.fields_trimmed = cut;
        if chars_of(&block.assemble(&body)) <= budget {
            return block.assemble(&body);
        }
    }

    // ② Only if prose was not enough, and only where a sample is honest for
    //    this tool: shorten the lists, by the characters each costs, until the
    //    reply fits or every list is at its floor — and name every one.
    if sampling == Sampling::Forbidden {
        block.list_note = format!(
            " THE LIST ITSELF IS NOT shortened AND THE REPLY IS STILL {} CHARACTERS: for this \
             tool completeness IS the answer, so returning part of the list would be a quieter \
             answer wearing a complete one's shape. Narrow the question instead, or raise \
             `budget_chars`.",
            chars_of(&body)
        );
        return block.assemble(&body);
    }
    let mut lists = Vec::new();
    collect_lists(&body, "", &mut lists);
    if let Some(only) = only {
        lists.retain(|l| {
            only.iter().any(|o| match o.strip_suffix('.') {
                Some(parent) => l
                    .path
                    .strip_prefix(parent)
                    .and_then(|rest| rest.strip_prefix('.'))
                    .is_some_and(|key| !key.contains('.')),
                None => l.path == *o,
            })
        });
    }
    let mut capped = body.clone();
    // Each round takes the measured excess out of the lists and re-measures,
    // because the block that names them grows as they are named; a round that
    // can take nothing more ends it.
    for _ in 0..32 {
        let out = block.assemble(&capped);
        let now = chars_of(&out);
        if now <= budget {
            return out;
        }
        if shorten_by_chars(&mut lists, now - budget) == 0 {
            // Every list is at its floor of one entry and the reply is still
            // over: what remains is structure, not length.
            block.list_note.push_str(&format!(
                " EVERY LIST IS AT ITS FLOOR OF ONE ENTRY AND THE REPLY IS STILL {now} \
                 CHARACTERS: what remains is its structure, which this budget cannot hold — \
                 raise `budget_chars`, or ask for less."
            ));
            return block.assemble(&capped);
        }
        capped = apply_caps(&body, &lists);
        let shortened: Vec<&ListSlot> = lists.iter().filter(|l| l.keep < l.total()).collect();
        block.lists_shortened = shortened
            .iter()
            .map(|l| json!({"path": l.path, "shown": l.keep, "total": l.total()}))
            .collect();
        let named = shortened
            .iter()
            .map(|l| {
                format!(
                    "`{}` is shown as {} of {} entries",
                    l.path,
                    l.keep,
                    l.total()
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        block.list_note = format!(
            " THEN LIST LENGTH, because trimming prose alone still did not fit: {} list(s) \
             shortened by the characters each costs, the longest giving first — {named}. \
             `lists_shortened` names each with `shown` and `total`.",
            shortened.len()
        );
    }
    block.assemble(&capped)
}

/// Bound a reply whose weight is ONE named top-level list of items, giving
/// in this order until it fits: that list's prose, then ROWS from every list
/// in the reply but those in `keep_whole` (that list included), and only then
/// prose anywhere else.
///
/// For a reply that is mostly a fixed report with one list that grows with
/// the design — `loop_status`'s owner-scoped `awaiting_word`, measured
/// 2026-10-14 at 27,951 of the 38,939 characters it brought the scoped answer
/// to on reflow2's own design, against flo2.io's 30,000. Cutting prose across
/// the whole reply first, as [`bound_reply`] does, would cut the to-do lines in
/// `next` before the names in the list that caused the overflow.
///
/// ROWS FROM EVERY LIST, NOT ONLY THE NAMED ONE
/// (fact:loop-status-answered-10605-chars-to-a-3000-char-budget-2026-10-26):
/// until 2026-10-26 only `list` gave rows, and with it empty (every unscoped
/// `loop_status`) the reply fell straight to [`bound_reply`], which cut 104
/// texts to nothing, `next`'s to-do lines with them, and kept all 20 breach
/// rows: 11,767 characters to a budget of 3,000. Each list the reply holds is
/// counted beside it, so a row withheld from its tail is counted, never lost.
/// The lists give by what they cost, the costliest first, from the tail, to a
/// floor of one row each.
///
/// The same rules as everywhere here: numbers and ids are never touched (a
/// string under [`NEVER_TRIM_BELOW`] survives every rung, an id of any length does, and a row is dropped
/// whole, never thinned), no list is emptied (a floor of one row), and the
/// `budget` block says which prose was cut, which rows were withheld
/// (`lists_shortened: [{path, shown, total}]`) and how to see the rest. The
/// reply's own counts of each list are the caller's to keep, beside the list.
#[must_use]
pub(crate) fn bound_reply_list_first(
    full: Value,
    budget: usize,
    list: &str,
    keep_whole: &[&str],
    hint: &str,
) -> Value {
    let full_chars = chars_of(&full);
    if full_chars <= budget {
        return full;
    }
    let mut block = Block {
        budget,
        full_chars,
        prose_limit: *PROSE_RUNGS.last().unwrap(),
        fields_trimmed: 0,
        list_note: String::new(),
        lists_shortened: Vec::new(),
        hint,
        prose_in: Some(list),
    };
    let rows = full
        .get(list)
        .and_then(Value::as_array)
        .cloned()
        .filter(|r| !r.is_empty());
    let with_rows = |rows: Vec<Value>| -> Value {
        let mut v = full.clone();
        if let Some(o) = v.as_object_mut() {
            o.insert(list.to_string(), Value::Array(rows));
        }
        v
    };

    // ① The list's prose, progressively — its long names and evidence text.
    let mut body = full.clone();
    if let Some(rows) = &rows {
        for rung in PROSE_RUNGS {
            let mut cut = 0usize;
            let trimmed: Vec<Value> = rows
                .iter()
                .map(|r| truncate_prose(r, rung, &mut cut))
                .collect();
            block.prose_limit = rung;
            block.fields_trimmed = cut;
            body = with_rows(trimmed);
            let out = block.assemble(&body);
            if chars_of(&out) <= budget {
                return out;
            }
        }
    } else {
        // Nothing in the list: no prose was cut there.
        block.prose_in = None;
        block.fields_trimmed = 0;
    }

    // ② Rows, from every list but those kept whole, the costliest first, each
    //    withheld whole from its tail, to a floor of one.
    let mut lists = Vec::new();
    collect_lists(&body, "", &mut lists);
    lists.retain(|l| !keep_whole.contains(&l.path.as_str()));
    let mut capped = body.clone();
    let note_rows = |block: &mut Block, lists: &[ListSlot]| {
        block.lists_shortened = lists
            .iter()
            .filter(|l| l.keep < l.total())
            .map(|l| json!({"path": l.path, "shown": l.keep, "total": l.total()}))
            .collect();
        // The block names each list once, in `lists_shortened`; the note
        // says how many, so the explanation does not cost what it explains.
        let n = block.lists_shortened.len();
        block.list_note = if n == 0 {
            String::new()
        } else {
            format!(
                " ROWS WITHHELD from {n} list(s), the costliest first, each whole from its tail: \
                 `lists_shortened` says how many each shows of its total."
            )
        };
    };
    for _ in 0..256 {
        note_rows(&mut block, &lists);
        let out = block.assemble(&capped);
        let now = chars_of(&out);
        if now <= budget {
            return out;
        }
        if shorten_by_chars(&mut lists, now - budget) == 0 {
            break;
        }
        capped = apply_caps(&body, &lists);
    }
    note_rows(&mut block, &lists);
    let body = capped;

    // ③ Every list is at its floor: prose anywhere else in the reply.
    block.prose_in = None;
    for rung in PROSE_RUNGS {
        let mut cut = 0usize;
        let everywhere = truncate_prose(&body, rung, &mut cut);
        block.prose_limit = rung;
        block.fields_trimmed = cut;
        let out = block.assemble(&everywhere);
        if chars_of(&out) <= budget {
            return out;
        }
        if rung == *PROSE_RUNGS.last().unwrap() {
            block.list_note.push_str(&format!(
                " AND THE REPLY IS STILL {} CHARACTERS with every list at one row and every \
                 long text cut: what remains is the report's own counts and structure, which \
                 this budget cannot hold — raise `budget_chars`.",
                chars_of(&out)
            ));
            return block.assemble(&everywhere);
        }
    }
    block.assemble(&body)
}

/// How many withheld rows a list names by id, at most: past it the count
/// (`withheld_not_named`) stands for the rest, so the names cannot outgrow the
/// budget they were withheld to fit.
const WITHHELD_NAMED_MAX: usize = 50;

/// Bound a reply by withholding ROWS first, each whole, from the tail of the
/// lists named in `only` (exact paths), by the characters each costs, to a
/// floor of one row per list — and cut prose only if that was not enough.
///
/// For a reply whose rows are each an answer read whole (a step a change
/// breaks, with its rule and premises), where cutting every row's prose
/// would leave every row unreadable to keep them all. Each shortened list is
/// named in `budget.lists_shortened` with `shown`, `total` and the ids of the
/// rows withheld (`withheld`: each row's `id`, `node_id` or `inference`, the
/// first [`WITHHELD_NAMED_MAX`] of them, `withheld_not_named` counting the
/// rest), so each can be read on its own. A list in `paged` is read on by an
/// offset instead, so its withheld rows are counted and not named
/// (`read_on: "offset"`). A path in `only` that holds an OBJECT gives its
/// entries as rows, each named by its key. Every count elsewhere in the reply is untouched. A
/// reply that fits is returned unchanged, byte for byte.
#[must_use]
pub(crate) fn bound_reply_rows_first(
    full: Value,
    budget: usize,
    hint: &str,
    only: &[&str],
    paged: &[&str],
) -> Value {
    let full_chars = chars_of(&full);
    if full_chars <= budget {
        return full;
    }
    let mut lists = Vec::new();
    collect_lists(&full, "", &mut lists);
    lists.retain(|l| only.contains(&l.path.as_str()));
    // A MAP NAMED IN `only` GIVES ITS ENTRIES AS ROWS, from the tail of its
    // key order, each withheld whole and named by its key: a per-node report
    // keyed by id (propagate_change's `stale_edge_evidence`) grows with the
    // change exactly as a list does.
    for path in only {
        if let Some(Value::Object(o)) = path_value(&full, path)
            && !o.is_empty()
        {
            lists.push(ListSlot {
                path: (*path).to_string(),
                costs: o
                    .iter()
                    .map(|(k, x)| k.chars().count() + 3 + chars_of(x))
                    .collect(),
                keep: o.len(),
            });
        }
    }
    let row_id = |r: &Value| -> Option<Value> {
        // A list of ids (a radius's `seeds`) is its own names.
        if r.is_string() {
            return Some(r.clone());
        }
        ["id", "node_id", "inference"]
            .iter()
            .find_map(|k| r.get(*k).filter(|v| v.is_string()).cloned())
    };
    // `name`: name each withheld row by id. The names are what lets a row be
    // read on its own, and they cost characters too, so when they are what
    // would push the reply over, the rows are counted without them.
    let assemble = |lists: &[ListSlot], capped: &Value, name: bool| -> Value {
        let shortened: Vec<Value> = lists
            .iter()
            .filter(|l| l.keep < l.total())
            .map(|l| {
                if !name {
                    return json!({"path": l.path, "shown": l.keep, "total": l.total(),
                                  "withheld_not_named": l.total() - l.keep});
                }
                if paged.contains(&l.path.as_str()) {
                    // Read on by offset: naming every row a page leaves for
                    // the next would cost what the page saved.
                    return json!({"path": l.path, "shown": l.keep, "total": l.total(),
                                  "read_on": "offset"});
                }
                let ids: Vec<Value> = match path_value(&full, &l.path) {
                    Some(Value::Object(o)) => o.keys().skip(l.keep).map(|k| json!(k)).collect(),
                    _ => path_array(&full, &l.path)[l.keep..]
                        .iter()
                        .filter_map(row_id)
                        .collect(),
                };
                let more = ids.len().saturating_sub(WITHHELD_NAMED_MAX);
                let withheld: Vec<Value> = ids.into_iter().take(WITHHELD_NAMED_MAX).collect();
                let mut row = json!({"path": l.path, "shown": l.keep, "total": l.total(),
                                     "withheld": withheld});
                if more > 0 {
                    row["withheld_not_named"] = json!(more);
                }
                row
            })
            .collect();
        let mut out = capped.clone();
        let mut reply_chars = chars_of(&out);
        for _ in 0..4 {
            let named = shortened
                .iter()
                .map(|l| {
                    format!(
                        "`{}` shows {} of {}",
                        l["path"].as_str().unwrap_or(""),
                        l["shown"],
                        l["total"]
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let block = json!({
                "applied": true,
                "budget_chars": budget,
                "full_chars": full_chars,
                "reply_chars": reply_chars,
                "lists_shortened": shortened,
                "note": format!(
                    "WITHHELD TO FIT. The whole answer is {full_chars} characters against a \
                     budget of {budget}. What was withheld is ROWS, each whole, from the end of \
                     its list: {named}. {which} No row shown was cut, and every count is \
                     untouched. Raise `budget_chars` if this client has the room. {hint}",
                    which = if name {
                        "Each row withheld is named by id in `lists_shortened[].withheld`."
                    } else {
                        "The rows withheld are counted, not named: their names did not fit."
                    }
                ),
            });
            out = capped.clone();
            if let Some(o) = out.as_object_mut() {
                o.insert("budget".into(), block);
            }
            let n = chars_of(&out);
            if n == reply_chars {
                break;
            }
            reply_chars = n;
        }
        out
    };
    let mut capped = full.clone();
    for _ in 0..64 {
        let out = assemble(&lists, &capped, true);
        let now = chars_of(&out);
        if now <= budget {
            return out;
        }
        if shorten_by_chars(&mut lists, now - budget) == 0 {
            break;
        }
        capped = apply_caps(&full, &lists);
    }
    // EVERY NAMED LIST IS AT ONE ROW, or the rounds ran out: the same way down
    // from either. The withheld rows' names go first (they are counted all the
    // same), then the block says it short, then prose is cut, and whatever comes
    // back is never larger than the reply it shortens.
    let bare = assemble(&lists, &capped, false);
    if chars_of(&bare) <= budget {
        return bare;
    }
    // THE NOTE IS WHAT PUSHES IT OVER (2026-11-21: a hub search of 1,393
    // characters asked at 1,044 answered 1,724): say the same thing short.
    let short = compact_rows_note(&lists, &capped, budget, full_chars, hint);
    if chars_of(&short) <= budget {
        return short;
    }
    let rows_note = bare;
    // The prose rung is asked to leave ROOM FOR THE BLOCK: given the whole
    // budget, a reply whose rows already fit without a note is returned
    // unchanged, and the note then pushes it over.
    // Its block is the short one plus `prose_limit`, `fields_trimmed` and the
    // clause naming the prose cut, so those are counted in.
    let prose_clause = ", and prose cut to `prose_limit` characters";
    let block_cost = chars_of(&short).saturating_sub(chars_of(&capped))
        + prose_clause.len()
        + r#","prose_limit":4000,"fields_trimmed":"#.len()
        + 10;
    let mut out = bound_reply(capped, budget.saturating_sub(block_cost), hint);
    if let (Some(o), Some(b)) = (out.as_object_mut(), rows_note.get("budget")) {
        match o.get_mut("budget").and_then(Value::as_object_mut) {
            Some(prose) => {
                prose.insert("lists_shortened".into(), b["lists_shortened"].clone());
            }
            None => {
                o.insert("budget".into(), b.clone());
            }
        }
    }
    // And the prose rung's block in short as well: its long note can outweigh
    // the prose it cut on a small reply, as the rows' did.
    let mut terse = out.clone();
    if let Some(o) = terse.as_object_mut() {
        let had = o.get("budget").cloned().unwrap_or(Value::Null);
        let mut block = short["budget"].clone();
        for k in ["prose_limit", "fields_trimmed"] {
            if let Some(v) = had.get(k) {
                block[k] = v.clone();
            }
        }
        block["note"] = json!(format!(
            "WITHHELD TO FIT: rows from the end of each list in `lists_shortened`{prose_clause}. \
             {hint}"
        ));
        o.insert("budget".into(), block);
    }
    let held = if chars_of(&terse) < chars_of(&out) {
        terse
    } else {
        out
    };
    never_larger(held, short, full, full_chars)
}

/// The rows-first hold's budget block in short: what was withheld, by count,
/// and the hint, for when the long note is what keeps the reply over.
fn compact_rows_note(
    lists: &[ListSlot],
    capped: &Value,
    budget: usize,
    full_chars: usize,
    hint: &str,
) -> Value {
    let shortened: Vec<Value> = lists
        .iter()
        .filter(|l| l.keep < l.total())
        .map(|l| json!({"path": l.path, "shown": l.keep, "total": l.total()}))
        .collect();
    let mut out = capped.clone();
    if let Some(o) = out.as_object_mut() {
        o.insert(
            "budget".into(),
            json!({
                "applied": true,
                "budget_chars": budget,
                "full_chars": full_chars,
                "lists_shortened": shortened,
                "note": format!("WITHHELD TO FIT: rows from the end of each list in `lists_shortened`. {hint}"),
            }),
        );
    }
    out
}

/// A reply held to a budget is NEVER LARGER FOR IT: of the held answers, the
/// smaller is returned while it is smaller than the reply it shortens; when
/// neither is, the reply comes back unchanged, which is the closest to the
/// budget anything here can come.
fn never_larger(held: Value, short: Value, full: Value, full_chars: usize) -> Value {
    let (h, s) = (chars_of(&held), chars_of(&short));
    let (best, n) = if s < h { (short, s) } else { (held, h) };
    if n < full_chars { best } else { full }
}

/// The value at a dotted path, if every step is an object key.
fn path_value<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let mut at = v;
    for part in path.split('.').filter(|p| !p.is_empty()) {
        at = at.get(part)?;
    }
    Some(at)
}

/// The array at a dotted object path, or an empty slice.
fn path_array<'a>(v: &'a Value, path: &str) -> &'a [Value] {
    let mut at = v;
    for part in path.split('.').filter(|p| !p.is_empty()) {
        match at.get(part) {
            Some(x) => at = x,
            None => return &[],
        }
    }
    at.as_array().map(Vec::as_slice).unwrap_or(&[])
}

/// Hold a reply to `budget` by withholding rows of ONE RANKED LIST from its
/// tail, each WHOLE, down to none, and touch nothing else: for a reply whose
/// every other part must arrive whole (a skill's body) beside a list that
/// grows with the design (the lessons it holds for that skill).
///
/// The list lives at `list` inside the object at `at` (`at` empty: the
/// reply's top level). When rows are withheld, that object says so:
/// `shown` and `total` (counts, never budgeted away), `withheld_ids` (each
/// withheld row's `id`, so it can be read on its own), and `withheld_note`,
/// which says how many and how to get them (`how`). A reply that already
/// fits is returned unchanged, byte for byte.
///
/// Measured 2026-10-21 (fact:root-cause-get-skill-attaches-every-lesson-
/// unbounded-so-six-skills-outgrow-a-chat-reply-on-reflow2s-design-2026-10-21):
/// get_skill root-cause answered 54,054 characters on reflow2's own design,
/// a 19,230-character body and 26 lessons, because nothing bounded the list.
#[must_use]
pub(crate) fn keep_ranked_rows_whole(
    full: Value,
    budget: usize,
    at: &str,
    list: &str,
    how: &str,
) -> Value {
    if chars_of(&full) <= budget {
        return full;
    }
    let holder = |v: &Value| -> Option<Value> {
        if at.is_empty() {
            Some(v.clone())
        } else {
            v.get(at).cloned()
        }
    };
    let Some(rows) = holder(&full)
        .and_then(|h| h.get(list).and_then(Value::as_array).cloned())
        .filter(|r| !r.is_empty())
    else {
        return full;
    };
    let total = rows.len();
    let with = |keep: usize| -> Value {
        let mut v = full.clone();
        let target = if at.is_empty() {
            Some(&mut v)
        } else {
            v.get_mut(at)
        };
        if let Some(o) = target.and_then(Value::as_object_mut) {
            o.insert(list.to_string(), Value::Array(rows[..keep].to_vec()));
            if keep < total {
                let withheld: Vec<Value> = rows[keep..]
                    .iter()
                    .filter_map(|r| r.get("id").cloned())
                    .collect();
                o.insert("shown".into(), json!(keep));
                o.insert("total".into(), json!(total));
                o.insert("withheld_ids".into(), Value::Array(withheld));
                o.insert(
                    "withheld_note".into(),
                    Value::String(format!(
                        "WITHHELD TO FIT budget_chars {budget}: {} of the {total} in `{list}`, \
                         whole, from the end of the ranking, so {keep} are shown. Nothing else \
                         in this reply was cut. {how}",
                        total - keep
                    )),
                );
            }
        }
        v
    };
    let mut keep = total;
    let mut out = with(keep);
    while keep > 0 && chars_of(&out) > budget {
        keep -= 1;
        out = with(keep);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn long(n: usize) -> String {
        "x".repeat(n)
    }

    /// An id of any length is whole in every reply that is shortened, by its field or by its shape; prose is cut as it was,
    /// and so is data written with no space.
    #[test]
    fn an_id_of_any_length_is_never_cut() {
        let id = format!("ver:{}", "a-long-id-".repeat(14));
        let odd = format!("un nom {}", "\u{e9}t\u{e9} ".repeat(20));
        let data = format!("{{\"a\":\"{}\"}}", long(300));
        let row = json!({"from": id, "node_id": odd, "affected_ids": [id, odd], "why": "It holds. ".repeat(40),
            "value": data, "digest": long(300)});
        let reply = json!({"seeds": [id], "items": [row], "said": "It holds. ".repeat(400)});
        let shortened = [
            bound_reply(reply.clone(), 1_500, "hint"),
            bound_reply_list_first(reply.clone(), 1_500, "items", &[], "hint"),
        ];
        for out in shortened {
            assert_eq!(out["budget"]["applied"], true, "{out}");
            let kept = &out["items"][0];
            assert_eq!((&out["seeds"][0], &kept["from"]), (&json!(id), &json!(id)));
            assert_eq!(
                (&kept["node_id"], &kept["affected_ids"]),
                (&json!(odd), &json!([id, odd]))
            );
            for cut in ["why", "value", "digest"] {
                let text = kept[cut].as_str().unwrap();
                assert!(text.ends_with('\u{2026}'), "{cut}: {text}");
            }
        }
    }

    #[test]
    fn a_reply_that_fits_is_returned_byte_identical() {
        let v = json!({"count": 3, "items": ["a", "b"]});
        let out = bound_reply(v.clone(), 30_000, "hint");
        assert_eq!(out, v, "a reply under budget must not be rewritten at all");
        assert!(
            out.get("budget").is_none(),
            "no budget block when nothing was withheld"
        );
    }

    #[test]
    fn prose_is_cut_but_numbers_never_are() {
        let v = json!({"count": 12345, "total": 999, "statement": long(50_000)});
        let out = bound_reply(v, 1_000, "hint");
        assert_eq!(out["count"], 12345, "counts must survive trimming exactly");
        assert_eq!(out["total"], 999);
        assert!(chars_of(&out) <= 2_000, "must be near the budget");
        assert_eq!(out["budget"]["applied"], true);
    }

    #[test]
    fn ids_are_short_enough_to_survive_every_rung() {
        let v = json!({
            "node_id": "req:one-open-design-costs-a-deliberate-amount-of-memory",
            "checksum": "sha256:acccfe9a30a4c45a273299fdf8cc35c8f722ff76dea00e8adf003824f3422e2e",
            "statement": long(80_000),
        });
        let out = bound_reply(v, 500, "hint");
        assert_eq!(
            out["node_id"], "req:one-open-design-costs-a-deliberate-amount-of-memory",
            "an id must never be truncated — it is structure, not prose"
        );
        assert!(out["checksum"].as_str().unwrap().starts_with("sha256:"));
        assert!(!out["checksum"].as_str().unwrap().ends_with('…'));
    }

    #[test]
    fn a_list_is_never_shortened_unless_the_tool_opted_in() {
        // THE REGRESSION THIS PINS. The first version of this module capped
        // lists for every caller, and `describe_schema` came back with ONE of
        // its 65 edge types — still shaped exactly like a whole vocabulary.
        // A committed test caught it; this one keeps it caught.
        let items: Vec<Value> = (0..4000).map(|i| json!({"id": format!("n:{i}")})).collect();
        let v = json!({"count": 4000, "items": items});
        let out = bound_reply(v, 2_000, "narrow the question");
        assert_eq!(
            out["items"].as_array().unwrap().len(),
            4000,
            "completeness is the default: a list must survive whole unless the tool opted in"
        );
        assert!(
            out["budget"]["note"]
                .as_str()
                .unwrap()
                .contains("NOT shortened"),
            "and the reply must say it chose to overflow rather than go quiet"
        );
    }

    #[test]
    fn list_length_is_touched_only_after_prose_and_says_so() {
        // Many rows of SHORT strings: prose trimming cannot help, so the list
        // itself has to give. This is the path that must announce itself.
        let items: Vec<Value> = (0..4000).map(|i| json!({"id": format!("n:{i}")})).collect();
        let v = json!({"count": 4000, "items": items});
        let out = bound_reply_sampling(v, 2_000, "narrow with scope");
        assert_eq!(out["count"], 4000, "the COUNT still reports every row");
        assert!(
            out["budget"]["note"]
                .as_str()
                .unwrap()
                .contains("THEN LIST LENGTH"),
            "a shortened list must be named, not silent"
        );
        assert!(out["items"].as_array().unwrap().len() < 4000);
    }

    #[test]
    fn every_long_list_gives_by_the_characters_it_costs_until_the_reply_fits() {
        // MEASURED 2026-10-11 on flo2.io: compare_designs with budget_chars
        // 4,000 against an unrelated design answered 1,421,523 characters —
        // edges_removed alone was 608,049 and design.added 340,314 — because
        // only the ONE list with the most entries was shortened and every
        // other list stayed whole. Two long lists under one object, short ids:
        // prose trimming cannot help, so both lists have to give.
        let a: Vec<Value> = (0..4000).map(|i| json!({"id": format!("a:{i}")})).collect();
        let b: Vec<Value> = (0..4000).map(|i| json!({"id": format!("b:{i}")})).collect();
        let v = json!({"count_a": 4000, "count_b": 4000, "a": a, "b": b});
        let out = bound_reply_sampling(v, 2_000, "page one list with list and offset");
        assert!(
            chars_of(&out) <= 2_000,
            "the WHOLE reply, budget block included, fits the budget: {} chars",
            chars_of(&out)
        );
        assert_eq!(out["count_a"], 4000, "counts are never budgeted away");
        assert_eq!(out["count_b"], 4000);
        let shortened = out["budget"]["lists_shortened"]
            .as_array()
            .unwrap_or_else(|| panic!("the block names every shortened list: {out}"));
        let mut paths: Vec<&str> = shortened
            .iter()
            .map(|l| l["path"].as_str().expect("a path"))
            .collect();
        paths.sort_unstable();
        assert_eq!(
            paths,
            ["a", "b"],
            "BOTH lists were shortened and named: {out}"
        );
        for l in shortened {
            assert_eq!(l["total"], 4000, "each names its true length: {l}");
            let shown = l["shown"].as_u64().expect("shown") as usize;
            assert!((1..4000).contains(&shown), "{l}");
            let path = l["path"].as_str().unwrap();
            assert_eq!(
                out[path].as_array().map(Vec::len),
                Some(shown),
                "`shown` is what the list holds: {out}"
            );
        }
        let note = out["budget"]["note"].as_str().unwrap();
        assert!(
            note.contains("THEN LIST LENGTH") && note.contains("`a`") && note.contains("`b`"),
            "the note names every shortened list: {note}"
        );
    }

    #[test]
    fn a_shortened_reply_fits_with_its_own_budget_block() {
        // The block is part of the reply the client receives, so it counts.
        let items: Vec<Value> = (0..4000).map(|i| json!({"id": format!("n:{i}")})).collect();
        let v = json!({"count": 4000, "items": items});
        let out = bound_reply_sampling(v, 1_500, "narrow with scope");
        assert!(chars_of(&out) <= 1_500, "{} chars", chars_of(&out));
        assert_eq!(out["budget"]["reply_chars"], chars_of(&out));
        assert!(
            !out["items"].as_array().unwrap().is_empty(),
            "a floor of one entry"
        );
    }

    #[test]
    fn the_hint_always_reaches_the_reader() {
        let v = json!({"statement": long(50_000)});
        let out = bound_reply(v, 500, "read one in full with get_node on its id");
        assert!(
            out["budget"]["note"]
                .as_str()
                .unwrap()
                .contains("read one in full with get_node on its id"),
            "saying what was dropped without saying how to get it back is half an answer"
        );
    }

    #[test]
    fn a_name_survives_the_zero_rung_that_drops_every_hint() {
        // The vocabulary case: describe_schema must come back COMPLETE — every
        // type and edge name present — even when its prose is dropped whole.
        // Without the floor, the 0 rung would blank the names too and return a
        // vocabulary of ellipses that still counted 65 edge types.
        let types: Vec<Value> = (0..200)
            .map(|i| json!({"edge_type": format!("EDGE_TYPE_{i}"), "hint": long(3_000)}))
            .collect();
        let out = bound_reply(
            json!({"edge_types": types}),
            5_000,
            "narrow with from and to",
        );
        let got = out["edge_types"].as_array().unwrap();
        assert_eq!(got.len(), 200, "every edge type must still be listed");
        assert_eq!(
            got[7]["edge_type"], "EDGE_TYPE_7",
            "a NAME is not prose and must survive every rung"
        );
        assert!(
            got[7]["hint"].as_str().unwrap().chars().count() < 100,
            "its hint, which is prose, should be gone"
        );
    }

    #[test]
    fn the_named_list_gives_its_prose_then_its_rows_before_anything_else_does() {
        // The loop_status shape: a to-do list whose lines must survive, and a
        // list that grows with the design and is where the bytes are.
        let rows: Vec<Value> = (0..60)
            .map(|i| json!({"node_id": format!("req:r{i}"), "name": long(600), "closed_by": "set_requirement_status"}))
            .collect();
        let next = vec![json!(long(300))];
        let v = json!({"count": 60, "next": next.clone(), "awaiting_word": rows});
        let out = bound_reply_list_first(
            v.clone(),
            12_000,
            "awaiting_word",
            &["next"],
            "get_node on its id",
        );
        assert!(chars_of(&out) <= 12_000, "{} chars", chars_of(&out));
        assert_eq!(
            out["next"],
            json!(next),
            "prose outside the list is untouched"
        );
        let got = out["awaiting_word"].as_array().unwrap();
        assert_eq!(
            got.len(),
            60,
            "its prose alone was enough, so every row stays"
        );
        assert_eq!(got[59]["node_id"], "req:r59");
        assert_eq!(got[59]["closed_by"], "set_requirement_status");
        assert!(
            out["budget"]["note"]
                .as_str()
                .unwrap()
                .contains("in `awaiting_word`")
        );

        // Smaller: rows go, from the tail, named with shown and total.
        let out =
            bound_reply_list_first(v, 3_000, "awaiting_word", &["next"], "get_node on its id");
        assert!(chars_of(&out) <= 3_000, "{} chars", chars_of(&out));
        assert_eq!(out["count"], 60, "a count is never budgeted away");
        let shown = out["awaiting_word"].as_array().unwrap().len();
        assert!((1..60).contains(&shown));
        assert_eq!(
            out["awaiting_word"][0]["node_id"], "req:r0",
            "the head is kept"
        );
        assert_eq!(
            out["budget"]["lists_shortened"],
            json!([{"path": "awaiting_word", "shown": shown, "total": 60}])
        );
    }

    #[test]
    fn a_bare_array_is_wrapped_so_it_can_carry_its_own_explanation() {
        let v = json!([{"statement": long(50_000)}]);
        let out = bound_reply(v, 500, "hint");
        assert!(out.get("items").is_some());
        assert_eq!(out["budget"]["applied"], true);
    }

    /// A hub's reply as `hub` puts it together: `designs` with these many entries in a list each.
    fn every_design(entries: &[usize]) -> Value {
        let by_design: serde_json::Map<String, Value> = entries
            .iter()
            .enumerate()
            .map(|(n, many)| {
                let items: Vec<Value> = (0..*many)
                    .map(|i| json!({"id": format!("req:{i}"), "title": long(200)}))
                    .collect();
                let reply =
                    json!({"count": many * 10, "clean": false, "items": items, "note": long(300)});
                (format!("design-{n}"), reply)
            })
            .collect();
        json!({"view": ["design-1"], "by_design": by_design, "unreachable": [], "view_note": "A VIEW."})
    }

    #[test]
    fn a_share_is_what_the_small_ones_leave() {
        assert_eq!(fair_share(&[10, 10, 10], 100), 100);
        assert_eq!(fair_share(&[10, 500, 500], 110), 50);
        assert_eq!(fair_share(&[500, 500], 100), 50);
        assert_eq!(fair_share(&[], 100), 100);
        assert_eq!(fair_share(&[1, 1], 0), 0);
    }

    #[test]
    fn a_reply_of_every_design_that_fits_is_returned_as_it_is() {
        let reply = every_design(&[2, 2]);
        assert_eq!(hold_every_design(reply.clone(), 30_000, "t"), reply);
    }

    /// fact:root-cause-a-report-over-a-whole-hub-is-held-to-no-size-2026-12-24: twelve designs' reports were 153,497
    /// characters to a budget of 29,267, and flo2.io refused them whole.
    #[test]
    fn a_reply_of_every_design_is_held_to_one_size_and_says_what_each_leaves_out() {
        let reply = every_design(&[1, 40, 80, 0, 40, 40, 40, 40, 40, 40, 40, 40]);
        assert!(chars_of(&reply) > 90_000);
        for budget in [5_000, 10_000, 30_000, 90_000] {
            let held = hold_every_design(reply.clone(), budget, "detect_gaps");
            assert!(chars_of(&held) <= budget, "{budget}: {}", chars_of(&held));
            let (parts, whole) = (held["by_design"].as_object().unwrap(), &reply["by_design"]);
            assert_eq!(parts.len(), 12, "no design is left out");
            for (design, part) in parts {
                let Some(said) = part.get(HELD) else {
                    assert_eq!(part, &whole[design]);
                    continue;
                };
                assert_eq!(said["full_chars"], chars_of(&whole[design]));
                assert!(said["call"].as_str().unwrap().contains(design.as_str()));
                // Each field is here as it was, or named as left out.
                for (name, value) in whole[design].as_object().unwrap() {
                    match (part.get(name), said["left_out"].get(name)) {
                        (Some(here), None) => assert_eq!(here, value),
                        (None, Some(entries)) if name == "items" => {
                            assert_eq!(entries, value.as_array().unwrap().len());
                        }
                        (None, Some(entries)) => assert_eq!(entries, &Value::Null),
                        (None, None) => assert!(said["left_out"].is_number(), "{part}"),
                        both => panic!("{name} is both here and left out: {both:?}"),
                    }
                }
            }
            assert!(held["view_note"].as_str().unwrap().contains(HELD));
        }
        // The counts are what is kept longest.
        let held = hold_every_design(reply, 10_000, "detect_gaps");
        assert_eq!(held["by_design"]["design-2"]["count"], 800);
    }

    #[test]
    fn a_hub_with_no_other_design_answers_as_that_design_does() {
        let reply = every_design(&[40]);
        assert_eq!(hold_every_design(reply.clone(), 700, "loop_status"), reply);
    }

    /// The same at a size nothing fits: every design is still named, with the call that answers it, and the reply is
    /// far under what a client takes.
    #[test]
    fn a_budget_too_small_for_every_design_still_names_each_with_its_call() {
        let held = hold_every_design(every_design(&[40; 12]), 100, "loop_status");
        let parts = held["by_design"].as_object().unwrap();
        assert_eq!(parts.len(), 12);
        assert!(
            parts
                .values()
                .all(|p| p[HELD]["left_out"] == 4 && p[HELD]["call"].is_string())
        );
        assert!(chars_of(&held) < 5_000, "{}", chars_of(&held));
    }

    #[test]
    fn a_document_of_every_design_is_cut_at_the_end_of_a_line() {
        let text = "a line of the r\u{e9}port\n".repeat(400);
        let by_design: serde_json::Map<String, Value> = (0..6)
            .map(|n| (format!("d{n}"), json!({ "text": text })))
            .collect();
        let reply = json!({"by_design": by_design, "view_note": ""});
        let held = hold_every_design(reply, 12_000, "graph_report");
        assert!(chars_of(&held) <= 12_000);
        for part in held["by_design"].as_object().unwrap().values() {
            let shown = part["text"].as_str().unwrap();
            assert!(shown.len() > 1_000 && shown.ends_with("port"), "{part}");
            assert_eq!(
                part[HELD]["left_out"]["text"],
                json!({"characters": text.len(), "shown": shown.len()})
            );
        }
    }

    /// A SMALL REPLY HELD TO A BUDGET IS NEVER LARGER FOR IT. Measured
    /// 2026-11-21: a hub search of 1,393 characters asked at 1,044 cut its rows
    /// and came back at 1,724, because the note saying what was withheld cost
    /// more than the rows it withheld. The hold now says it in a short note
    /// when the long one is what pushes the reply over, and never answers
    /// larger than the reply it was asked to shorten.
    #[test]
    fn a_small_reply_held_to_a_budget_is_never_larger_for_it() {
        let rows = |p: &str| -> Vec<Value> {
            (0..8)
                .map(|i| json!({"node_id": format!("{p}:{i}"), "name": format!("{p} row {i} {}", long(60))}))
                .collect()
        };
        // Eight rows, so three quarters of the reply sits above its floor (one row
        // per list, prose cut to nothing, and the block): a budget that can be met.
        let full = json!({"hits": rows("h"), "designs_searched": ["hub", "a", "b"], "searched": 42,
                          "view_note": long(300)});
        let full_chars = chars_of(&full);
        let budget = full_chars * 3 / 4;
        let out = bound_reply_rows_first(
            full.clone(),
            budget,
            "raise `budget_chars`",
            &["designs_searched", "hits"],
            &[],
        );
        let got = chars_of(&out);
        assert!(
            got <= full_chars,
            "held at {budget}, a reply of {full_chars} answered {got}: {out}"
        );
        assert!(
            got <= budget,
            "a budget the rows can meet is met: {got} > {budget}: {out}"
        );
        assert_eq!(out["searched"], json!(42), "every count survives: {out}");
        assert_eq!(
            out["budget"]["applied"],
            json!(true),
            "it says it withheld: {out}"
        );
        // A budget no cut can meet: the reply is never larger than unheld.
        let tiny = bound_reply_rows_first(
            full.clone(),
            10,
            "raise `budget_chars`",
            &["designs_searched", "hits"],
            &[],
        );
        assert!(
            chars_of(&tiny) <= full_chars,
            "held at 10, a reply of {full_chars} answered {}: {tiny}",
            chars_of(&tiny)
        );
    }
}
