//! Every check with its status and when it last ran, and the digest of them `loop_status` gives: how many of each
//! status, how many never ran or have nothing to run, and the checks that need attention, each with a repair's claim
//! to have answered it.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`VerificationRecency`, `verification_recency`), `verify.rs`
//! (`InvalidationClaim`, `InvalidatedFinding`, `invalidated_verifications`, `invalidated_among`) and
//! `tools/coherence.rs` (`verification_digest`, `NAME_WORDS_IN_ROLLUP`), with their words, the pointer to the full
//! list in `graph_report` included. Every Verification is read, a withdrawn one included, as reflow2's scan reads
//! them.

use schema::names;
use std::collections::BTreeMap;

use graph::Reader;
use serde::Serialize;
use serde_json::Value;
use serde_json::json;

use super::kept_record::{ByLocation, computed_with_a_kept_record};
use crate::ChecksError;
use crate::gaps::common::{into, out_of, text};

/// How many words of a check's name the digest gives.
const NAME_WORDS_IN_ROLLUP: usize = 25;

/// One check, with its status and when it last ran.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VerificationRecency {
    /// The check.
    pub verification_id: String,
    /// Its name, or its id.
    pub name: String,
    /// Its status, `planned` when it has none.
    pub status: String,
    /// When it last ran; none means it never did.
    pub last_run_at: Option<String>,
    /// How many records it verifies.
    pub verifies: usize,
    /// Whether something can be run for it: a file that IMPLEMENTS it, or a computed check's kept record.
    pub has_executable_form: bool,
}

/// Every check, failing first, then blocked, skipped, the rest, passing and superseded, each by id.
pub(crate) fn verification_recency(
    view: &dyn Reader,
) -> Result<Vec<VerificationRecency>, ChecksError> {
    let mut by_location: Option<ByLocation> = None;
    let mut out = Vec::new();
    for v in view.records_of_type(names::record::VERIFICATION)? {
        let v = v?;
        let verifies = out_of(view, &v.id, names::link::VERIFIES)?.len();
        let has_executable_form = !into(view, &v.id, names::link::IMPLEMENTS)?.is_empty()
            || computed_with_a_kept_record(view, &v.id, &v.properties, &mut by_location)?;
        out.push(VerificationRecency {
            name: text(&v.properties, "name").unwrap_or(&v.id).to_string(),
            status: text(&v.properties, "status")
                .unwrap_or("planned")
                .to_string(),
            last_run_at: text(&v.properties, "last_run_at")
                .filter(|t| !t.is_empty())
                .map(str::to_string),
            verification_id: v.id,
            verifies,
            has_executable_form,
        });
    }
    out.sort_by(|a, b| {
        let rank = |s: &str| match s {
            "failing" => 0,
            "blocked" => 1,
            "skipped" => 2,
            "passing" => 3,
            "superseded" => 5,
            _ => 4,
        };
        rank(&a.status)
            .cmp(&rank(&b.status))
            .then_with(|| a.verification_id.cmp(&b.verification_id))
    });
    Ok(out)
}

/// One record's claim that a check's verdict is stale.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InvalidationClaim {
    /// The record that says so.
    pub claimed_by: String,
    /// When the work landed, where the claim says.
    pub at: Option<String>,
    /// Why, where the claim says.
    pub note: Option<String>,
}

/// A check at least one record claims to have answered.
#[derive(Debug, Clone, PartialEq)]
pub struct InvalidatedCheck {
    /// The check.
    pub id: String,
    /// Whether the newest dated claim is later than its last run; none when either has no date.
    pub rerun_owed: Option<bool>,
    /// The claims, by who made them.
    pub claimed_by: Vec<InvalidationClaim>,
}

/// The checks among `ids` that something INVALIDATES, in order of id.
pub fn invalidated_verifications(
    view: &dyn Reader,
    ids: &[&str],
) -> Result<Vec<InvalidatedCheck>, ChecksError> {
    let mut out = Vec::new();
    for id in ids {
        let Some(n) = view.record(names::record::VERIFICATION, id)? else {
            continue;
        };
        let claims = into(view, id, names::link::INVALIDATES)?;
        if claims.is_empty() {
            continue;
        }
        let last_run_at = text(&n.properties, "last_run_at").map(str::to_string);
        let mut by = Vec::new();
        let mut newest: Option<String> = None;
        for l in &claims {
            let at = text(&l.properties, "at").map(str::to_string);
            if let Some(a) = &at
                && newest.as_deref().is_none_or(|n| a.as_str() > n)
            {
                newest = Some(a.clone());
            }
            by.push(InvalidationClaim {
                claimed_by: l.from.clone(),
                at,
                note: text(&l.properties, "note").map(str::to_string),
            });
        }
        let rerun_owed = match (&newest, &last_run_at) {
            (Some(a), Some(r)) => Some(a.as_str() > r.as_str()),
            _ => None,
        };
        by.sort_by(|a, b| a.claimed_by.cmp(&b.claimed_by));
        out.push(InvalidatedCheck {
            id: n.id.clone(),
            rerun_owed,
            claimed_by: by,
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

/// The checks the digest lists: neither passing nor superseded.
pub fn needing_attention(all: &[VerificationRecency]) -> Vec<&str> {
    all.iter()
        .filter(|v| v.status != "passing" && v.status != "superseded")
        .map(|v| v.verification_id.as_str())
        .collect()
}

/// The digest of every check (reflow2's `verification_digest`).
pub fn digest(
    all: &[VerificationRecency],
    invalidated: &[InvalidatedCheck],
) -> Result<Value, serde_json::Error> {
    let mut by_status: BTreeMap<&str, usize> = BTreeMap::new();
    for v in all {
        *by_status.entry(v.status.as_str()).or_insert(0) += 1;
    }
    let attention: Vec<&VerificationRecency> = all
        .iter()
        .filter(|v| v.status != "passing" && v.status != "superseded")
        .collect();
    let never_run = all.iter().filter(|v| v.last_run_at.is_none()).count();
    let claimed: BTreeMap<&str, &InvalidatedCheck> =
        invalidated.iter().map(|f| (f.id.as_str(), f)).collect();
    let rerun_owed = claimed
        .values()
        .filter(|f| f.rerun_owed == Some(true))
        .count();
    let undated = claimed.values().filter(|f| f.rerun_owed.is_none()).count();
    let no_executable_form = all
        .iter()
        .filter(|v| !v.has_executable_form && v.status != "superseded")
        .count();
    let mut truncated_count = 0usize;
    let attention: Vec<Value> = attention
        .iter()
        .map(|v| {
            let mut item = serde_json::to_value(v)?;
            if let Some(obj) = item.as_object_mut() {
                let words: Vec<&str> = v.name.split_whitespace().collect();
                if words.len() > NAME_WORDS_IN_ROLLUP {
                    truncated_count += 1;
                    obj.insert(
                        "name".into(),
                        json!(format!("{} …", words[..NAME_WORDS_IN_ROLLUP].join(" "))),
                    );
                    obj.insert("name_truncated".into(), json!(true));
                    obj.insert("name_words".into(), json!(words.len()));
                }
                if let Some(f) = claimed.get(v.verification_id.as_str()) {
                    obj.insert(
                        "invalidated_by".into(),
                        serde_json::to_value(&f.claimed_by)?,
                    );
                    obj.insert("rerun_owed".into(), json!(f.rerun_owed));
                    obj.insert(
                        "invalidation_note".into(),
                        json!(match f.rerun_owed {
                            Some(true) =>
                                "A repair claims to have answered this. THE VERDICT \
                                           BELOW PREDATES IT — re-run before quoting it as \
                                           current.",
                            Some(false) =>
                                "A repair claims to have answered this, and the last \
                                            run POSTDATES it, so this verdict already reflects \
                                            the repair.",
                            None =>
                                "A repair claims to have answered this, but one side carries \
                                     no date, so whether the last run already reflects it cannot \
                                     be told. Re-run, or date the claim.",
                        }),
                    );
                }
            }
            Ok(item)
        })
        .collect::<Result<_, serde_json::Error>>()?;
    let mut out = json!({
        "total": all.len(),
        "by_status": by_status,
        "never_run": never_run,
        "no_executable_form": no_executable_form,
        "omitted": all.len() - attention.len(),
        "attention": attention,
        "full_list": "graph_report {\"include_verifications\": true} — every check with its status and last run. \
                      NAME THE FLAG: that report withholds the roll for the same reason this digest exists, so a \
                      bare `graph_report` no longer returns it.",
    });
    let obj = out.as_object_mut().expect("an object");
    if !claimed.is_empty() {
        obj.insert("invalidation_claims".into(), json!(claimed.len()));
        obj.insert(
            "rerun_owed".into(),
            json!(format!(
                "{} check(s) carry a repair claiming to have answered them: {rerun_owed} where the \
                 claim POSTDATES the last run (re-run owed), {undated} where a date is missing on \
                 one side so nobody can say. They are still listed in `attention` and still \
                 counted — a claim says a verdict is STALE, never that it has turned, and only a \
                 run can say what is true now.",
                claimed.len()
            )),
        );
    }
    if truncated_count > 0 {
        obj.insert(
            "names_truncated".into(),
            json!(format!(
                "{truncated_count} name(s) above are CUT SHORT at {NAME_WORDS_IN_ROLLUP} words \
                 and carry `name_truncated: true` with their real `name_words`. Read the whole \
                 one with get_node. A long name usually means a report was written into it \
                 because there was nowhere else — `description` (what the check IS) and \
                 `findings` (what a run FOUND) are where that belongs."
            )),
        );
    }
    Ok(out)
}
