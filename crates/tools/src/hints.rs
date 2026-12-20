//! The hints a reply offers (detailed design 11, file `hints.rs` and "Hints"; interface 7, section 8; interface 10,
//! section 6): which calls a reply's sentences name, how reflow2's measured counts rank them, how each is asked for,
//! and the block of at most three at the end of the reply; and, for one caller on one design, which end-of-batch
//! hints were offered and are held back. Built in build 6 of 8, step 4.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/cues.rs`, in its words and numbers, with what flo2-core says
//! otherwise:
//!
//! - **The calls a hint may name are the tools served and the skills served**, as reflow2's are its own: a sentence
//!   naming anything else offers nothing. Each read's bound is read off its own published arguments, and each
//!   skill's size is its text as `skills` holds it, which is not reflow2's (interface 16).
//! - **The measured ranks are reflow2's rows for the kept tools and skills.** A row naming a tool or a skill
//!   flo2-core does not keep can never rank a hint here, since no reply names one (interface 10, rule 7), and is
//!   left out; so are reflow2's two end-of-batch hints that name `detect_defects` and the check-health skill. The
//!   handshake's two rows (`instructions/...`) are kept with the rest and rank nothing, as in reflow2, where no reply
//!   offers them.
//! - **A hint is found by one walk of the handler's reply, at the one place every reply passes** (stage 9 of
//!   `callpath`, which asks [`offers`]), as reflow2 finds it. The owner's decision of 2026-12-02 says a handler
//!   returns its hints beside the reply, as data; here the data is made by this module from the reply, before any
//!   stage changes it, and handed to `callpath` beside it.
//! - **What was offered to a caller is kept in the running program**, not read back from a usage file: [`Memory`]
//!   holds it for one caller on one design, and `callpath` keeps the table of them (detailed design 12, choices P2
//!   and P3). The rule that reads it is reflow2's: an end-of-batch hint offered within the caller's last 25 calls and
//!   15 minutes, with no call since acting on it, is held back.
//! - **The usage file's tally of how often each hint was followed is not carried** (`usage_report` is not kept); the
//!   ranks are the counts reflow2 measured, as [`MEASURED`] holds them.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

use crate::answer::budget::chars_of;
use crate::list::Access;

/// The reply fields whose strings are hints, at any depth, never inside a record's `properties` (reflow2's
/// `CUE_FIELDS`).
const CUE_FIELDS: [&str; 6] = [
    "loop_hint",
    "hint",
    "next",
    "nudge",
    "next_step",
    "carry_it",
];

/// A hint field that is reference text on one tool's reply, never a hint: `describe_schema`'s per-type and per-link
/// `hint` says which tool writes a thing, and nobody is asked to call it (reflow2's `REFERENCE_FIELDS`).
const REFERENCE_FIELDS: [(&str, &str); 1] = [("describe_schema", "hint")];

/// Where a reply's notes carry the names of the hints it offers: `_meta["reflow2/cues"]`, reflow2's name for them,
/// kept so a client written against reflow2 reads them unchanged (interface 10, section 9).
pub const NOTES_KEY: &str = "reflow2/cues";

/// At most this many hint names are kept from one reply (reflow2's `MAX_PER_REPLY`).
const MAX_PER_REPLY: usize = 24;

/// The end-of-batch hints, offered once in a batch of writes and not on every write (reflow2's `BATCH_CUES`, less
/// the two that name what flo2-core does not keep: `detect_defects` and the check-health skill).
const BATCH_HINTS: [&str; 4] = [
    "loop_hint/detect_gaps",
    "loop_hint/get_skill:detect-and-ask",
    "loop_hint/loop_status",
    "loop_hint/governed_by",
];

/// An end-of-batch hint offered within this many of the caller's latest calls... (reflow2's `BATCH_CALLS`)
const BATCH_CALLS: u64 = 25;

/// ...and at most this long ago, with nothing since acting on it, is not offered again: the batch it was offered
/// for is still landing (reflow2's `BATCH_SECS`, 900 seconds).
pub const BATCH_TIME: Duration = Duration::from_secs(900);

/// What a write's `loop_hint` says when every hint it carries was offered earlier in the same batch. It names no
/// call, so it offers nothing (reflow2's `WITHHELD_HINT`).
pub(crate) const WITHHELD_HINT: &str = "loop: the step for when this batch lands was named earlier in the batch and \
     is not repeated on every write";

/// The end-of-batch hints held back on one call: none, unless `callpath` found them offered to this caller earlier in
/// the batch (interface 7, section 3: the caller's facts). A handler words its `loop_hint` by it, as reflow2 does.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeldBack {
    ids: BTreeSet<&'static str>,
}

impl HeldBack {
    /// Whether a hint is offered on this call: every one is, but an end-of-batch hint held back.
    fn due(&self, id: &str) -> bool {
        !self.ids.contains(id)
    }

    /// Whether any of `ids` is offered on this call.
    fn any_due(&self, ids: &[&str]) -> bool {
        ids.iter().any(|id| self.due(id))
    }
}

/// The detect-gaps pair of end-of-batch hints.
const GAPS: &[&str] = &[
    "loop_hint/detect_gaps",
    "loop_hint/get_skill:detect-and-ask",
];

/// The end-of-batch clauses a hint ends with, each with the hints it offers: said when any of them is due, and left
/// off when none is (reflow2's `batch_clause` at each place it is called). The longer clause that ends the same way
/// comes first.
const CLAUSES: &[(&str, &[&str])] = &[
    (
        "; loop_status says what else is owed",
        &["loop_hint/loop_status"],
    ),
    (
        "; link what it shapes with governed_by",
        &["loop_hint/governed_by"],
    ),
    (
        ", then run detect_gaps when the capture batch lands (detect-and-ask)",
        GAPS,
    ),
    (", then run detect_gaps", &["loop_hint/detect_gaps"]),
];

/// The hints that are nothing but an end-of-batch step, each with the hints it offers: said whole when any of them is
/// due, and [`WITHHELD_HINT`] said in their place when none is (reflow2's `batch_hint` at each place it is called).
fn whole_hints() -> [(&'static str, &'static [&'static str]); 3] {
    [
        (
            kinds::requirement::LOOP_HINT,
            &[
                "loop_hint/detect_gaps",
                "loop_hint/get_skill:detect-and-ask",
                "loop_hint/loop_status",
            ],
        ),
        (kinds::capability::THREAD_DRAWN_HINT, GAPS),
        (crate::on_graph::records::LOOP_HINT, GAPS),
    ]
}

/// A write's `loop_hint` as it is said on this call: whole, or with its end-of-batch clause left off, or said as
/// [`WITHHELD_HINT`], by what `held_back` holds (detailed design 11, choice L3).
pub(crate) fn worded<'a>(hint: &'a str, held_back: &HeldBack) -> Cow<'a, str> {
    if held_back.ids.is_empty() {
        return Cow::Borrowed(hint);
    }
    if let Some((_, ids)) = whole_hints().iter().find(|(whole, _)| *whole == hint) {
        return if held_back.any_due(ids) {
            Cow::Borrowed(hint)
        } else {
            Cow::Borrowed(WITHHELD_HINT)
        };
    }
    for (clause, ids) in CLAUSES {
        if let Some(before) = hint.strip_suffix(clause) {
            return if held_back.any_due(ids) {
                Cow::Borrowed(hint)
            } else {
                Cow::Owned(before.to_string())
            };
        }
    }
    Cow::Borrowed(hint)
}

/// What one caller was offered on one design, and what it did since (detailed design 12, "The table of hints held
/// back"): how many calls it made there, and for each end-of-batch hint the call and the time it was last offered
/// and whether a later call acted on it. `callpath` keeps one for each caller and design; nothing of it is written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Memory {
    /// The caller's calls on the design so far.
    calls: u64,
    /// For each end-of-batch hint, in the order of [`BATCH_HINTS`]: the call and the time it was last offered, and
    /// whether a call since acted on it.
    offered: [Option<Offered>; BATCH_HINTS.len()],
}

/// When an end-of-batch hint was last offered, and whether it was acted on since.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Offered {
    call: u64,
    at: Instant,
    acted_on: bool,
}

impl Memory {
    /// The end-of-batch hints held back on the caller's next call, at `now`: each offered within its last 25 calls
    /// and 15 minutes, with no call since acting on it (reflow2's `withheld`).
    pub fn held_back(&self, now: Instant) -> HeldBack {
        let ids = BATCH_HINTS
            .iter()
            .zip(&self.offered)
            .filter(|(_, offered)| {
                offered.is_some_and(|o| {
                    self.calls.saturating_sub(o.call) < BATCH_CALLS
                        && now.saturating_duration_since(o.at) <= BATCH_TIME
                        && !o.acted_on
                })
            })
            .map(|(id, _)| *id)
            .collect();
        HeldBack { ids }
    }

    /// Calls the caller made that were refused before a design was named for them (an unknown tool, an argument the
    /// tool does not take, a write where only reading is served): counted, as reflow2 counts every line of a
    /// session, and acting on nothing.
    pub fn pass(&mut self, calls: u64) {
        self.calls = self.calls.saturating_add(calls);
    }

    /// One call the caller made, at `now`: the tool, the skill it asked for when it is `get_skill`, and the names of
    /// the hints its reply offered ([`ids`]). Every call counts, a read or a refusal too, as reflow2 counts every
    /// line of a session. Calling the tool a hint names, or reading the skill it names, acts on it; a hint offered
    /// again is offered from this call.
    pub fn record(&mut self, tool: &str, skill: Option<&str>, offered: &[String], now: Instant) {
        self.calls += 1;
        for (id, slot) in BATCH_HINTS.iter().zip(self.offered.iter_mut()) {
            if let Some(o) = slot.as_mut()
                && acts_on(tool, skill, target_of(id))
            {
                o.acted_on = true;
            }
            if offered.iter().any(|o| o == id) {
                *slot = Some(Offered {
                    call: self.calls,
                    at: now,
                    acted_on: false,
                });
            }
        }
    }
}

/// The call a hint's name points at: `loop_hint/loop_status` is `loop_status`, `loop_hint/get_skill:detect-and-ask`
/// is `get_skill:detect-and-ask`.
fn target_of(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, target)| target)
}

/// Whether a call of `tool`, with `skill` asked for, is the call `target` names.
fn acts_on(tool: &str, skill: Option<&str>, target: &str) -> bool {
    match target.strip_prefix("get_skill:") {
        Some(named) => tool == "get_skill" && skill == Some(named),
        None => tool == target,
    }
}

/// How a read can be held to a small reader's room: what a hint to it asks with (reflow2's `ReadBound`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReadBound {
    /// It takes `budget_chars`: the hint asks with [`READ_BUDGET`].
    Budget,
    /// It takes a `limit` and no budget (a search): the hint asks with [`SEARCH_LIMIT`].
    Limit,
    /// Neither: nothing a hint can pass holds it, so it is left out of the block.
    Unbounded,
}

/// Reads whose `budget_chars` trims prose only and never shortens a list, so asking one for 4,000 characters does not
/// hold it there (reflow2's `BUDGET_KEEPS_EVERY_ROW`, for the kept tools among its four).
const BUDGET_KEEPS_EVERY_ROW: [&str; 2] = ["graph_report", "describe_schema"];

/// The budget a hint asks a read for (reflow2's `CUE_READ_BUDGET`).
const READ_BUDGET: usize = 4_000;

/// The `limit` a hint asks a search for (reflow2's `CUE_SEARCH_LIMIT`).
const SEARCH_LIMIT: usize = 5;

/// What a hint may name, and how each is asked for: the tools served and the skills served, each read's bound, and
/// each skill's size (reflow2's `Vocabulary`).
#[derive(Debug, Default)]
struct Vocabulary {
    tools: BTreeSet<String>,
    skills: BTreeSet<String>,
    /// Every served read and how it is bounded. A tool absent here writes, and its reply is a receipt.
    reads: BTreeMap<String, ReadBound>,
    /// Each served skill's text, in characters, as `skills` holds it: what `get_skill` sends whole.
    skill_chars: BTreeMap<String, usize>,
}

/// The vocabulary of the tools and skills this program serves, made once.
fn vocabulary() -> &'static Vocabulary {
    static VOCABULARY: OnceLock<Vocabulary> = OnceLock::new();
    VOCABULARY.get_or_init(|| {
        let served = crate::served::served();
        let reads = served
            .iter()
            .filter(|t| t.access() == Access::Reads)
            .map(|t| {
                let properties = t
                    .entry
                    .input_schema
                    .get("properties")
                    .and_then(Value::as_object);
                let has = |k: &str| properties.is_some_and(|p| p.contains_key(k));
                let name = t.entry.name.as_str();
                let bound = if has("budget_chars") && !BUDGET_KEEPS_EVERY_ROW.contains(&name) {
                    ReadBound::Budget
                } else if has("limit") {
                    ReadBound::Limit
                } else {
                    ReadBound::Unbounded
                };
                (name.to_string(), bound)
            })
            .collect();
        let skills: Vec<&skills::Skill> =
            crate::on_the_rest::skill_texts::served_skills().collect();
        Vocabulary {
            tools: served.iter().map(|t| t.entry.name.clone()).collect(),
            skills: skills.iter().map(|s| s.name.to_string()).collect(),
            reads,
            skill_chars: skills
                .iter()
                .map(|s| (s.name.to_string(), s.body.chars().count()))
                .collect(),
        }
    })
}

impl Vocabulary {
    /// The calls one sentence names, as targets, in order of first mention and without repeats: a tool name with an
    /// underscore as a whole word, a one-word tool name only when back-quoted, and a skill after `get_skill`, before
    /// the word `skill`, or anywhere when its name is hyphenated (reflow2's `named_calls`).
    fn named_calls(&self, text: &str) -> Vec<String> {
        let tokens = tokens(text);
        let mut out: Vec<String> = Vec::new();
        let mut push = |t: String| {
            if !out.contains(&t) {
                out.push(t);
            }
        };
        for (i, (word, quoted)) in tokens.iter().enumerate() {
            let prev = i.checked_sub(1).map(|j| tokens[j].0.as_str());
            let next = tokens.get(i + 1).map(|t| t.0.as_str());
            if self.skills.contains(word)
                && (word.contains('-')
                    || prev == Some("get_skill")
                    || next.is_some_and(|n| n.eq_ignore_ascii_case("skill")))
            {
                push(format!("get_skill:{word}"));
                continue;
            }
            if self.tools.contains(word) && (word.contains('_') || *quoted) {
                // `get_skill <name>` is a hint to the skill, said once.
                if word == "get_skill" && next.is_some_and(|n| self.skills.contains(n)) {
                    continue;
                }
                push(word.clone());
            }
        }
        out
    }

    /// Every hint under `v`, once per name (reflow2's `walk`).
    fn walk(&self, v: &Value, found: &mut BTreeMap<String, Offer>, called: &str) {
        match v {
            Value::Object(o) => self.walk_map(o, found, called),
            Value::Array(items) => {
                for x in items {
                    self.walk(x, found, called);
                }
            }
            _ => {}
        }
    }

    fn walk_map(&self, o: &Map<String, Value>, found: &mut BTreeMap<String, Offer>, called: &str) {
        for (k, child) in o {
            // A record's properties are the design's content, never a hint.
            if k == "properties" {
                continue;
            }
            let reference = REFERENCE_FIELDS
                .iter()
                .any(|(tool, field)| *tool == called && field == k);
            if CUE_FIELDS.contains(&k.as_str()) && !reference {
                let mut texts = Vec::new();
                strings(child, &mut texts);
                for t in texts {
                    for target in self.named_calls(t) {
                        if target != called {
                            let id = format!("{k}/{target}");
                            found.entry(id.clone()).or_insert(Offer {
                                id,
                                field: k.clone(),
                                target,
                                record: None,
                            });
                        }
                    }
                }
            } else if reference {
                continue;
            } else if let Some(record) = record_cue(k, child) {
                if called != "get_node" && self.tools.contains("get_node") {
                    let id = format!("{k}/get_node");
                    found.entry(id.clone()).or_insert(Offer {
                        id,
                        field: k.clone(),
                        target: "get_node".into(),
                        record: Some(record),
                    });
                }
            } else {
                self.walk(child, found, called);
            }
        }
    }
}

/// The record a `lessons` or `near_matches` field points at, when it points at one: the first id
/// `lessons.withheld_ids` names, or the first near-match's `node_id` (reflow2's `record_cue`).
fn record_cue(field: &str, v: &Value) -> Option<String> {
    match field {
        "lessons" => v
            .get("withheld_ids")?
            .as_array()?
            .first()?
            .as_str()
            .map(str::to_string),
        "near_matches" => v
            .as_array()?
            .first()?
            .get("node_id")?
            .as_str()
            .map(str::to_string),
        _ => None,
    }
}

/// Every string under `v`, depth first.
fn strings<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
    match v {
        Value::String(s) => out.push(s),
        Value::Array(items) => items.iter().for_each(|x| strings(x, out)),
        Value::Object(o) => o.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

/// Words made of letters, digits, `_` and `-`, each with whether it was back-quoted; a leading or trailing `-` is
/// dropped (reflow2's `tokens`).
fn tokens(text: &str) -> Vec<(String, bool)> {
    let chars: Vec<char> = text.chars().collect();
    let in_a_word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if in_a_word(chars[i]) {
            let start = i;
            while i < chars.len() && in_a_word(chars[i]) {
                i += 1;
            }
            let raw: String = chars[start..i].iter().collect();
            let word = raw.trim_matches('-').to_string();
            let quoted = start > 0 && chars[start - 1] == '`' && chars.get(i) == Some(&'`');
            if !word.is_empty() {
                out.push((word, quoted));
            }
        } else {
            i += 1;
        }
    }
    out
}

/// One hint a reply offers: its name (`<field>/<call>`), the field it came from, the call it names, and the record
/// that call should read when it points at one (reflow2's `Offer`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    id: String,
    field: String,
    target: String,
    record: Option<String>,
}

/// The hints a handler's reply offers, as data, sorted by name: every call named under a hint field other than the
/// tool just called, and the record a withheld lesson or a near-match points at (reflow2's `offers`). Read off the
/// reply the handler built, before any stage changes it.
pub fn offers(reply: &Map<String, Value>, called: &str) -> Vec<Offer> {
    let mut found = BTreeMap::new();
    vocabulary().walk_map(reply, &mut found, called);
    found.into_values().collect()
}

/// The names of the hints offered, at most 24: what the reply's notes carry, and what `callpath`'s table records
/// as offered.
pub fn ids(offers: &[Offer]) -> Vec<String> {
    offers
        .iter()
        .map(|o| o.id.clone())
        .take(MAX_PER_REPLY)
        .collect()
}

/// At most this many hints in one reply's block (reflow2's `BLOCK_MAX_CUES`).
const BLOCK_MAX: usize = 3;

/// The block's own size, in characters of JSON (reflow2's `BLOCK_MAX_CHARS`).
const BLOCK_MAX_CHARS: usize = 600;

/// Where the block rides: this key, at the top of the reply (reflow2's `BLOCK_KEY`).
const BLOCK_KEY: &str = "cues";

/// A hint counts as never followed only on at least this many offers, none followed (reflow2's `MIN_EVIDENCE`).
const MIN_EVIDENCE: usize = 20;

/// The four types a hint has, in the order an uncounted hint is ranked by (reflow2's `Kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    /// The call to make next: `hint`, `next_step`, `nudge`, `carry_it`.
    NextCall,
    /// A lesson the design holds for the step, withheld from the reply.
    Lesson,
    /// A record the write resembles.
    Related,
    /// What the loop is owed: `loop_hint`, and `loop_status`' `next`.
    Owed,
}

impl Kind {
    fn of(field: &str) -> Self {
        match field {
            "loop_hint" | "next" => Kind::Owed,
            "lessons" => Kind::Lesson,
            "near_matches" => Kind::Related,
            _ => Kind::NextCall,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Kind::NextCall => "next_call",
            Kind::Lesson => "lesson",
            Kind::Related => "related",
            Kind::Owed => "owed",
        }
    }
}

/// What reflow2's counts say of one hint: offers, followed within five calls, followed at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Measured {
    id: &'static str,
    offered: usize,
    followed_within_5: usize,
    followed_at_all: usize,
}

/// The counts the block is chosen by, as reflow2 0.105.0 measured them (re-ranked 2026-11-21 from flo2.io's counts),
/// in its rank order, for the hints that name a kept tool or skill (reflow2's `MEASURED`). A hint not listed is
/// uncounted.
const MEASURED: &[Measured] = &[
    Measured {
        id: "carry_it/claim_region",
        offered: 38,
        followed_within_5: 38,
        followed_at_all: 38,
    },
    Measured {
        id: "next_step/set_artifact_checksums",
        offered: 118,
        followed_within_5: 67,
        followed_at_all: 95,
    },
    Measured {
        id: "next/add_change_event",
        offered: 67,
        followed_within_5: 9,
        followed_at_all: 64,
    },
    Measured {
        id: "loop_hint/governed_by",
        offered: 25,
        followed_within_5: 2,
        followed_at_all: 24,
    },
    Measured {
        id: "loop_hint/loop_status",
        offered: 228,
        followed_within_5: 17,
        followed_at_all: 221,
    },
    Measured {
        id: "next/set_decision_status",
        offered: 45,
        followed_within_5: 3,
        followed_at_all: 43,
    },
    Measured {
        id: "loop_hint/set_decision_status",
        offered: 320,
        followed_within_5: 16,
        followed_at_all: 312,
    },
    Measured {
        id: "loop_hint/detect_gaps",
        offered: 122,
        followed_within_5: 0,
        followed_at_all: 68,
    },
    Measured {
        id: "loop_hint/get_skill:detect-and-ask",
        offered: 120,
        followed_within_5: 0,
        followed_at_all: 6,
    },
    Measured {
        id: "loop_hint/reconcile_artifacts",
        offered: 73,
        followed_within_5: 0,
        followed_at_all: 21,
    },
    Measured {
        id: "next/get_skill:detect-and-ask",
        offered: 125,
        followed_within_5: 0,
        followed_at_all: 8,
    },
    Measured {
        id: "next/reconcile_artifacts",
        offered: 96,
        followed_within_5: 0,
        followed_at_all: 3,
    },
    Measured {
        id: "next/external_dependency",
        offered: 46,
        followed_within_5: 0,
        followed_at_all: 21,
    },
    Measured {
        id: "next/detect_gaps",
        offered: 12,
        followed_within_5: 0,
        followed_at_all: 4,
    },
    Measured {
        id: "instructions/search_design",
        offered: 158,
        followed_within_5: 0,
        followed_at_all: 0,
    },
    Measured {
        id: "instructions/graph_report",
        offered: 158,
        followed_within_5: 0,
        followed_at_all: 0,
    },
    Measured {
        id: "next/repair_report",
        offered: 67,
        followed_within_5: 0,
        followed_at_all: 0,
    },
    Measured {
        id: "next/open_questions",
        offered: 46,
        followed_within_5: 0,
        followed_at_all: 0,
    },
];

/// Where the counts put a hint (reflow2's `Standing`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    /// Followed at least once: ranked first, by how often within five calls, per thousand offers.
    Followed { per_mille: usize },
    /// Not counted, or too few offers to say: ranked after every followed hint, by type.
    Uncounted,
    /// Offered at least [`MIN_EVIDENCE`] times and never followed: left out of the block, and kept in its field.
    NeverFollowed,
}

fn standing(id: &str) -> Standing {
    match MEASURED.iter().find(|m| m.id == id) {
        Some(m) if m.followed_at_all > 0 => Standing::Followed {
            per_mille: m.followed_within_5 * 1000 / m.offered.max(1),
        },
        Some(m) if m.offered >= MIN_EVIDENCE => Standing::NeverFollowed,
        _ => Standing::Uncounted,
    }
}

/// One block item for a hint, or none when following it could lead a small reader into a large read: a read that
/// takes neither a budget nor a limit, or a skill whose size is not known (reflow2's `block_item`).
fn block_item(o: &Offer, v: &Vocabulary) -> Option<Value> {
    let (call, mut args) = match o.target.strip_prefix("get_skill:") {
        Some(skill) => ("get_skill".to_string(), json!({ "name": skill })),
        None => (o.target.clone(), json!({})),
    };
    if let Some(record) = &o.record {
        args["id"] = json!(record);
    }
    let mut item = json!({ "cue": o.id, "type": Kind::of(&o.field).word(), "call": call });
    match v.reads.get(&call) {
        // A write: its reply is a receipt, whatever the design's size.
        None => {}
        Some(ReadBound::Budget) => args["budget_chars"] = json!(READ_BUDGET),
        Some(ReadBound::Limit) => args["limit"] = json!(SEARCH_LIMIT),
        Some(ReadBound::Unbounded) => return None,
    }
    // A skill's text comes whole, whatever the budget: say how long it is.
    if let Some(skill) = o.target.strip_prefix("get_skill:") {
        item["size_chars"] = json!(v.skill_chars.get(skill)?);
    }
    if args.as_object().is_some_and(|a| !a.is_empty()) {
        item["args"] = args;
    }
    Some(item)
}

/// The block for one reply's hints, ranked and held to `room` characters (never more than 600, nor more than three
/// hints), or none when no hint earns a place (reflow2's `block`). Followed hints first, the most often followed
/// within five calls first; then uncounted ones by type; ties by name. Left out, and counted in `left_out`: hints
/// never followed, hints to a read nothing bounds, a second hint to a call already in the block, and whatever the
/// room did not hold.
fn block(offers: &[Offer], v: &Vocabulary, room: usize) -> Option<Value> {
    let mut left_out = 0usize;
    let mut ranked: Vec<((u8, usize, Kind, String), Value)> = Vec::new();
    for o in offers {
        let key = match standing(&o.id) {
            Standing::NeverFollowed => {
                left_out += 1;
                continue;
            }
            Standing::Followed { per_mille } => (0u8, 1000usize.saturating_sub(per_mille)),
            Standing::Uncounted => (1u8, 0usize),
        };
        let Some(item) = block_item(o, v) else {
            left_out += 1;
            continue;
        };
        ranked.push(((key.0, key.1, Kind::of(&o.field), o.id.clone()), item));
    }
    ranked.sort_by(|a, b| a.0.cmp(&b.0));
    let limit = room.min(BLOCK_MAX_CHARS);
    let mut items: Vec<Value> = Vec::new();
    let mut calls: Vec<(Value, Value)> = Vec::new();
    let assemble =
        |items: &[Value], left_out: usize| json!({ "items": items, "left_out": left_out });
    let total = ranked.len();
    for (_, item) in ranked {
        let same = (item["call"].clone(), item["args"].clone());
        if calls.contains(&same) || items.len() == BLOCK_MAX {
            continue;
        }
        items.push(item);
        if chars_of(&assemble(&items, left_out + total - items.len())) > limit {
            items.pop();
            continue;
        }
        calls.push(same);
    }
    if items.is_empty() {
        return None;
    }
    Some(assemble(&items, left_out + total - items.len()))
}

/// The fields a list reply may carry beside `count` and `items` and still be read as a bare list (reflow2's
/// `LIST_ENVELOPE_KEYS`).
const LIST_ENVELOPE_KEYS: [&str; 4] = ["count", "items", "loop_hint", "empty_because"];

/// Whether a reply is the bare list envelope, which clients unwrap into the list, so that a field beside it they do
/// not know would stop the unwrap (reflow2's `is_list_envelope`).
fn is_list_envelope(reply: &Map<String, Value>) -> bool {
    reply.contains_key("count")
        && reply.contains_key("items")
        && reply
            .keys()
            .all(|k| LIST_ENVELOPE_KEYS.contains(&k.as_str()))
}

/// Put the block on a reply, at its top under `cues`, when it offers a hint that earns a place, and only within
/// `budget`, the reply's own size: the block takes what is left of it and never pushes the reply past it, and a reply
/// over its size gets none. A list reply gets none, and a reply that offers no hint is left as it was (reflow2's
/// `attach_block`). `callpath`'s stage 9 asks it after every other stage has shaped the reply.
pub fn put_block(reply: &mut Map<String, Value>, offers: &[Offer], budget: usize) {
    if offers.is_empty() || reply.contains_key(BLOCK_KEY) || is_list_envelope(reply) {
        return;
    }
    let used = serde_json::to_string(reply).map_or(usize::MAX, |s| s.len());
    // `,"cues":` beside what is already there.
    let room = budget.saturating_sub(used.saturating_add(BLOCK_KEY.len() + 4));
    if let Some(b) = block(offers, vocabulary(), room) {
        reply.insert(BLOCK_KEY.to_string(), b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vocab() -> Vocabulary {
        let mut v = Vocabulary {
            tools: [
                "set_decision_status",
                "loop_status",
                "detect_gaps",
                "get_skill",
                "genesis",
                "add_decision",
                "ask_question",
                "get_node",
            ]
            .map(String::from)
            .into(),
            skills: ["detect-and-ask", "root-cause", "where-am-i"]
                .map(String::from)
                .into(),
            ..Vocabulary::default()
        };
        v.reads.insert("loop_status".into(), ReadBound::Budget);
        v.reads.insert("detect_gaps".into(), ReadBound::Budget);
        v.reads.insert("get_skill".into(), ReadBound::Budget);
        v.reads.insert("get_node".into(), ReadBound::Budget);
        v.skill_chars.insert("detect-and-ask".into(), 100);
        v
    }

    fn offers_in(v: &Vocabulary, reply: Value, called: &str) -> Vec<Offer> {
        let mut found = BTreeMap::new();
        v.walk(&reply, &mut found, called);
        found.into_values().collect()
    }

    #[test]
    fn a_hint_names_a_call_in_reflow2s_way() {
        let v = vocab();
        assert_eq!(
            v.named_calls("run detect_gaps (detect-and-ask) — loop_status says what's owed"),
            ["detect_gaps", "get_skill:detect-and-ask", "loop_status"]
        );
        // A one-word tool only when back-quoted; a one-word skill only beside `get_skill` or `skill`.
        assert!(v.named_calls("a genesis of where things stand").is_empty());
        assert_eq!(v.named_calls("call `genesis`"), ["genesis"]);
        assert_eq!(
            v.named_calls("get_skill root-cause, then the where-am-i skill"),
            ["get_skill:root-cause", "get_skill:where-am-i"]
        );
    }

    #[test]
    fn the_offers_are_read_from_hint_fields_and_never_from_a_records_properties() {
        let v = vocab();
        let reply = json!({
            "properties": {"loop_hint": "loop_status"},
            "loop_hint": "loop: a Decision lands `proposed` — only the owner's word moves it (set_decision_status)",
            "search_first": {"near_matches": [{"node_id": "dec:b"}, {"node_id": "dec:c"}]},
            "nested": [{"next": ["run detect_gaps"]}],
        });
        let ids: Vec<String> = offers_in(&v, reply.clone(), "add_decision")
            .into_iter()
            .map(|o| o.id)
            .collect();
        assert_eq!(
            ids,
            [
                "loop_hint/set_decision_status",
                "near_matches/get_node",
                "next/detect_gaps"
            ]
        );
        // The tool just called is never offered.
        assert!(
            offers_in(&v, reply, "set_decision_status")
                .iter()
                .all(|o| o.target != "set_decision_status")
        );
    }

    #[test]
    fn the_block_ranks_by_the_counts_asks_each_read_small_and_holds_its_size() {
        let v = vocab();
        let reply = json!({
            "loop_hint": "loop: when this capture batch lands, run detect_gaps (detect-and-ask) — loop_status says \
                          what's owed",
            "near_matches": [{"node_id": "req:x"}],
        });
        let offers = offers_in(&v, reply, "add_requirement");
        let b = block(&offers, &v, 10_000).unwrap();
        // loop_status is followed, so first; detect_gaps and detect-and-ask are followed too but less often; the
        // near-match is uncounted, so last, and only three fit.
        let cues: Vec<&str> = b["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["cue"].as_str().unwrap())
            .collect();
        assert_eq!(
            cues,
            [
                "loop_hint/loop_status",
                "loop_hint/detect_gaps",
                "loop_hint/get_skill:detect-and-ask"
            ]
        );
        assert_eq!(b["left_out"], 1);
        assert_eq!(b["items"][0]["args"], json!({"budget_chars": 4000}));
        assert_eq!(b["items"][2]["size_chars"], 100);
        assert_eq!(
            b["items"][2]["args"],
            json!({"budget_chars": 4000, "name": "detect-and-ask"})
        );
        // No room, no block.
        assert!(block(&offers, &v, 10).is_none());
    }

    #[test]
    fn a_list_reply_and_a_reply_with_no_hint_get_no_block() {
        let mut list = json!({"count": 1, "items": [1], "loop_hint": "run detect_gaps"})
            .as_object()
            .cloned()
            .unwrap();
        let offers = offers(&list, "scan_nodes");
        put_block(&mut list, &offers, 30_000);
        assert!(!list.contains_key(BLOCK_KEY));
        let mut plain = Map::new();
        put_block(&mut plain, &[], 30_000);
        assert!(plain.is_empty());
    }

    #[test]
    fn an_end_of_batch_hint_is_held_back_until_acted_on_or_the_batch_ends() {
        let start = Instant::now();
        let mut m = Memory::default();
        assert_eq!(m.held_back(start), HeldBack::default());
        m.record(
            "add_requirement",
            None,
            &[
                "loop_hint/detect_gaps".into(),
                "loop_hint/loop_status".into(),
            ],
            start,
        );
        let held = m.held_back(start);
        assert!(!held.due("loop_hint/detect_gaps") && !held.due("loop_hint/loop_status"));
        assert!(held.due("loop_hint/governed_by"));
        // Calling the tool a hint names acts on it.
        m.record("detect_gaps", None, &[], start);
        let held = m.held_back(start);
        assert!(held.due("loop_hint/detect_gaps") && !held.due("loop_hint/loop_status"));
        // Fifteen minutes on, nothing is held back.
        assert_eq!(
            m.held_back(start + BATCH_TIME + Duration::from_secs(1)),
            HeldBack::default()
        );
        // Nor once 25 calls were made since the one that offered it: offered on the first call, it is held back while
        // that call is among the caller's last 25.
        for _ in 0..23 {
            m.record("get_node", None, &[], start);
        }
        assert!(!m.held_back(start).due("loop_hint/loop_status"));
        m.record("get_node", None, &[], start);
        assert!(m.held_back(start).due("loop_hint/loop_status"));
        // A skill read acts on the hint that names it.
        m.record(
            "add_capability",
            None,
            &["loop_hint/get_skill:detect-and-ask".into()],
            start,
        );
        assert!(!m.held_back(start).due("loop_hint/get_skill:detect-and-ask"));
        m.record("get_skill", Some("detect-and-ask"), &[], start);
        assert!(m.held_back(start).due("loop_hint/get_skill:detect-and-ask"));
    }

    #[test]
    fn a_hint_is_worded_by_what_is_held_back() {
        let none = HeldBack::default();
        let gaps = HeldBack {
            ids: GAPS.iter().copied().collect(),
        };
        let all = HeldBack {
            ids: BATCH_HINTS.iter().copied().collect(),
        };
        let req = kinds::requirement::LOOP_HINT;
        assert_eq!(worded(req, &none), req);
        // One of its three still due: said whole.
        assert_eq!(worded(req, &gaps), req);
        assert_eq!(worded(req, &all), WITHHELD_HINT);
        assert_eq!(
            worded(kinds::capability::WIRE_SATISFIES_HINT, &gaps),
            "loop: wire SATISFIES to the requirement this serves"
        );
        assert_eq!(
            worded(kinds::constraint::LOOP_HINT, &gaps),
            "loop: a Constraint binds what it CONSTRAINS — wire it"
        );
        assert_eq!(
            worded(kinds::artifact::register::LINK_LOOP_HINT, &all),
            "loop: as-built moved — reconcile_artifacts confirms the design still describes what's on disk"
        );
        assert_eq!(
            worded(kinds::artifact::register::LINK_LOOP_HINT, &gaps),
            kinds::artifact::register::LINK_LOOP_HINT
        );
        // A hint with no end-of-batch step is said as it is.
        assert_eq!(worded("loop: nothing moved", &all), "loop: nothing moved");
    }

    #[test]
    fn every_measured_row_and_end_of_batch_hint_names_a_kept_tool_or_skill() {
        let kept: BTreeSet<&str> = crate::list::captured()
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        for id in MEASURED.iter().map(|m| m.id).chain(BATCH_HINTS) {
            let target = target_of(id);
            match target.strip_prefix("get_skill:") {
                Some(skill) => assert!(skills::NAMES.contains(&skill), "{id}"),
                None => assert!(kept.contains(target), "{id}"),
            }
        }
    }
}
