//! The questions put to a person that still bear on something open (detailed design 7, section 2): `open_questions`'
//! report, and the count `loop_status` reads.
//!
//! A question waiting for its reply is open. A question answered is open while the finding it was asked about is
//! still open, because the answer has not yet been written into the design. A question an accepted decision has
//! withdrawn is not read.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`open_questions`, `open_questions_for`, `open_questions_among`,
//! `AskedRecord`, `EvidenceLink`) and `detect_gaps`, whose open findings are every finding no accepted
//! acknowledgement answers.

use schema::names;
use std::collections::BTreeSet;

use graph::Reader;
use serde::Serialize;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{into, out_of, record_by_id, text};
use crate::run::{Until, run_checks, set_acknowledged_apart};
use crate::shared::live_records;

/// One link a question carries to what it rests on: a record the finding concerned or evidence the asker attached,
/// named so its addressee can open it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EvidenceLink {
    /// The record's id.
    pub id: String,
    /// Its type, or empty when no record has the id.
    pub node_type: String,
    /// Its `name`, when it has one.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
}

/// A question already put to a person, as a later session finds it. The fields and the rules for leaving them out
/// are reflow2's.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AskedRecord {
    /// The question's id.
    pub question_id: String,
    /// The finding it was asked about; empty on a question an asker put of their own.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub gap_id: String,
    /// `gap` (a finding raised it) or `asker` (the asker put it, with no finding behind it).
    pub origin: &'static str,
    /// The wording the person saw.
    pub question: String,
    /// The context said before it.
    pub context_setter: String,
    /// When it was asked.
    pub asked_at: String,
    /// Whether its wording was degraded when rephrased.
    pub rephrase_degraded: bool,
    /// `asked` (still waiting) or `answered` (they replied, and the finding is still open).
    pub status: String,
    /// What they said, when answered.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub answer: String,
    /// The contributor it was put to, or `null` when nobody was named.
    pub asked_of: Option<String>,
    /// Who answered: absent until it is answered, then `null` when nobody said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered_by: Option<Option<String>>,
    /// The agent the answer was recorded through, when one was named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered_via: Option<String>,
    /// The batch it was put in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch: Option<String>,
    /// Its number in the batch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch_position: Option<i64>,
    /// Every record it ASKS_ABOUT, in order of id.
    pub evidence: Vec<EvidenceLink>,
    /// The records that ANSWER it, in order of id.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub answered_in: Vec<String>,
}

/// The ids of the open findings: every finding the gap checks raise that no accepted acknowledgement answers
/// (reflow2's `detect_gaps`).
pub(crate) fn open_finding_ids(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<BTreeSet<String>, ChecksError> {
    let found = run_checks(view, views, crate::gaps::ALL, Until::none(), "detect_gaps")?;
    let apart = set_acknowledged_apart(view, found.findings)?;
    Ok(apart.open.into_iter().map(|f| f.id).collect())
}

/// The open questions, or those put to `asked_of` (reflow2's `open_questions_for`). The caller has checked that
/// `asked_of` names a contributor.
pub fn open_questions_for(
    view: &dyn Reader,
    views: &dyn Kept,
    asked_of: Option<&str>,
) -> Result<Vec<AskedRecord>, ChecksError> {
    let still_open = open_finding_ids(view, views)?;
    open_questions_among(view, views, &still_open, asked_of)
}

/// The open questions, given which findings are still open (reflow2's `open_questions_among`): in order of id, or,
/// for one addressee, as the batch they travel in (batch, then number, then id; a question in no batch last).
pub(crate) fn open_questions_among(
    view: &dyn Reader,
    views: &dyn Kept,
    still_open: &BTreeSet<String>,
    asked_of: Option<&str>,
) -> Result<Vec<AskedRecord>, ChecksError> {
    let mut out = Vec::new();
    for n in live_records(view, views, names::record::QUESTION)? {
        let get = |k: &str| text(&n.properties, k).unwrap_or_default().to_string();
        let status = get("status");
        let gap_id = get("gap_id");
        let live = match status.as_str() {
            "asked" => true,
            "answered" => still_open.contains(&gap_id),
            _ => false,
        };
        if !live {
            continue;
        }
        let opt = |k: &str| Some(get(k)).filter(|v| !v.is_empty());
        let addressee = opt("asked_of");
        if asked_of.is_some() && addressee.as_deref() != asked_of {
            continue;
        }
        let mut evidence = Vec::new();
        for l in out_of(view, &n.id, names::link::ASKS_ABOUT)? {
            let (node_type, name) = match record_by_id(view, &l.to)? {
                Some(r) => {
                    let name = text(&r.properties, "name")
                        .map(str::to_string)
                        .unwrap_or_default();
                    (r.record_type, name)
                }
                None => (String::new(), String::new()),
            };
            evidence.push(EvidenceLink {
                id: l.to,
                node_type,
                name,
            });
        }
        evidence.sort_by(|a, b| a.id.cmp(&b.id));
        let mut answered_in: Vec<String> = into(view, &n.id, names::link::ANSWERS)?
            .into_iter()
            .map(|l| l.from)
            .collect();
        answered_in.sort();
        let answered = status == "answered";
        out.push(AskedRecord {
            question_id: n.id.clone(),
            origin: if gap_id.is_empty() { "asker" } else { "gap" },
            gap_id,
            question: get("question"),
            context_setter: get("context_setter"),
            asked_at: get("asked_at"),
            rephrase_degraded: n
                .properties
                .get("rephrase_degraded")
                .and_then(schema::Value::as_bool)
                .unwrap_or(false),
            answer: get("answer"),
            answered_by: answered.then(|| opt("answered_by")),
            answered_via: opt("answered_via").filter(|_| answered),
            status,
            asked_of: addressee,
            batch: opt("batch"),
            batch_position: n
                .properties
                .get("batch_position")
                .and_then(schema::Value::as_i64),
            evidence,
            answered_in,
        });
    }
    if asked_of.is_some() {
        out.sort_by(|a, b| {
            (
                a.batch.is_none(),
                &a.batch,
                a.batch_position,
                &a.question_id,
            )
                .cmp(&(
                    b.batch.is_none(),
                    &b.batch,
                    b.batch_position,
                    &b.question_id,
                ))
        });
    } else {
        out.sort_by(|a, b| a.question_id.cmp(&b.question_id));
    }
    Ok(out)
}
