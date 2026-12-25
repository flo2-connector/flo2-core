//! What is read of a statistical test: its record, as flo2-calc writes it, and the criteria locked when its data were
//! first attached, with how each reads now. The criteria-changed check asks for the second, the evaluator of a line of
//! reasoning for both.
//!
//! Drawn from reflow2 0.105.0's `hypothesis.rs` (`HypothesisTest`, `criteria_lock`, `criteria_changes`, `changes_to`,
//! `hypothesis_test_of`, `own_criteria`, `shown`), with its words. Not carried: a change's dates and epoch, the
//! criteria not locked, and writing a test.

use schema::names;
use std::collections::BTreeMap;

use graph::{Properties, Reader, Value};
use serde_json::Value as Json;

use super::common::{into, text};
use crate::check::ChecksError;

/// Where a test keeps the lock of its criteria, taken when its data were first attached.
const CRITERIA_AT_DATA: &str = "criteria_at_data";
/// Where a test keeps its record, as flo2-calc writes it.
const HYPOTHESIS_TEST: &str = "hypothesis_test";

/// One criterion that differs from the lock.
pub struct CriterionChange {
    /// The record the criterion lives in: the test itself, or a record its lock names.
    pub criterion: String,
    /// The field.
    pub field: String,
    /// What it said when the data were attached.
    pub at_data: Option<String>,
    /// What it says now.
    pub now: Option<String>,
    /// The sentence saying so.
    pub says: String,
}

fn field<'a>(block: &'a Json, path: &str) -> Option<&'a Json> {
    let mut at = block;
    for part in path.split('.') {
        at = at.get(part)?;
    }
    Some(at)
}

fn text_at(block: &Json, path: &str) -> Option<String> {
    field(block, path)
        .and_then(Json::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn number(s: &str) -> Option<f64> {
    s.split_whitespace().next()?.parse::<f64>().ok()
}

/// What every reading of a test says after it (reflow2's `EVIDENCE_NOT_PROOF`).
pub(crate) const EVIDENCE_NOT_PROOF: &str = "evidence, not proof: a statistical test supports a claim at its \
     significance level and never shows or proves it";

/// A statistical test, read from the record flo2-calc keeps of it: the fields read here. The record itself is kept
/// whole on the check.
#[derive(Debug, Clone)]
pub(crate) struct HypothesisTest {
    /// The named test.
    test: String,
    title: Option<String>,
    h0: Option<String>,
    h1: Option<String>,
    alternative: Option<String>,
    variance: Option<String>,
    /// The significance level as the record writes it.
    pub alpha: String,
    p_value: String,
    /// Each sample's size.
    n: Vec<String>,
    /// Whether it rejected H0 at that level.
    pub reject_h0: bool,
}

/// Whether the check holds the record of a statistical test.
pub(crate) fn is_a_test(properties: &Properties) -> bool {
    properties.contains_key(HYPOTHESIS_TEST)
}

fn needed(block: &Json, path: &str, what: &str) -> Result<String, String> {
    text_at(block, path).ok_or_else(|| {
        format!(
            "`{HYPOTHESIS_TEST}.{path}` is missing or not a string: it is {what}, as flo2-calc's record writes it"
        )
    })
}

impl HypothesisTest {
    /// The test a check holds: none when it holds none, and why when it cannot be read.
    pub(crate) fn of(properties: &Properties) -> Option<Result<Self, String>> {
        let held = text(properties, HYPOTHESIS_TEST)?;
        Some(
            serde_json::from_str::<Json>(held)
                .map_err(|e| format!("its `hypothesis_test` is not JSON ({e})"))
                .and_then(|block| Self::from_block(&block)),
        )
    }

    fn from_block(block: &Json) -> Result<Self, String> {
        const ARG: &str = HYPOTHESIS_TEST;
        if !block.is_object() {
            return Err(format!(
                "`{ARG}` must be the object flo2-calc's record holds under a tested value's `hypothesis_test`"
            ));
        }
        let test = needed(block, "test", "the named test (`t_test_two_sample` ...)")?;
        let alpha = needed(
            block,
            "alpha.value",
            "the significance level fixed in advance",
        )?;
        let p_value = needed(block, "p_value.value", "the test's p-value")?;
        needed(
            block,
            "decision",
            "the decision at α, in the record's words",
        )?;
        let reject_h0 = field(block, "reject_h0")
            .and_then(Json::as_bool)
            .ok_or_else(|| {
                format!(
                    "`{ARG}.reject_h0` is missing or not a boolean: it is whether the test rejected H0 at α"
                )
            })?;
        let n = match field(block, "n") {
            Some(Json::Array(items)) if !items.is_empty() => items
                .iter()
                .enumerate()
                .map(|(i, v)| match v {
                    Json::String(s) if !s.trim().is_empty() => Ok(s.trim().to_string()),
                    Json::Number(x) => Ok(x.to_string()),
                    _ => Err(format!(
                        "`{ARG}.n[{i}]` is not a sample size: each is a count, as the record writes it"
                    )),
                })
                .collect::<Result<_, _>>()?,
            _ => {
                return Err(format!(
                    "`{ARG}.n` is missing or empty: it is each sample's size"
                ));
            }
        };
        match field(block, "assumptions") {
            None => {}
            Some(Json::Array(items)) => {
                let sentence = |v: &Json| v.as_str().is_some_and(|s| !s.trim().is_empty());
                if let Some(i) = items.iter().position(|v| !sentence(v)) {
                    return Err(format!(
                        "`{ARG}.assumptions[{i}]` is not a sentence: each is a premise the result stands on"
                    ));
                }
            }
            Some(_) => return Err(format!("`{ARG}.assumptions` must be a list of sentences")),
        }
        if number(&alpha).is_none_or(|a| !(a > 0.0 && a < 1.0)) {
            return Err(format!(
                "`{ARG}.alpha.value` is `{alpha}`: a significance level is a number strictly between 0 and 1"
            ));
        }
        if number(&p_value).is_none_or(|p| !(0.0..=1.0).contains(&p)) {
            return Err(format!(
                "`{ARG}.p_value.value` is `{p_value}`: a p-value is a number from 0 to 1"
            ));
        }
        Ok(Self {
            test,
            title: text_at(block, "title"),
            h0: text_at(block, "h0"),
            h1: text_at(block, "h1"),
            alternative: text_at(block, "alternative"),
            variance: text_at(block, "variance"),
            alpha,
            p_value,
            n,
            reject_h0,
        })
    }

    /// The significance level as a number.
    pub(crate) fn level(&self) -> Option<f64> {
        number(&self.alpha)
    }

    /// The p-value as a reader is shown it: three significant digits. The record keeps every digit.
    pub(crate) fn p_shown(&self) -> String {
        match number(&self.p_value) {
            Some(0.0) => "0".to_string(),
            Some(p) if p < 1e-4 => format!("{p:.2e}"),
            Some(p) => {
                let decimals = (2 - p.log10().floor() as i32).max(0) as usize;
                format!("{p:.decimals$}")
            }
            None => self.p_value.clone(),
        }
    }

    /// Its name and, when it has one, its title.
    pub(crate) fn named(&self) -> String {
        match &self.title {
            Some(t) => format!("{}: {t}", self.test),
            None => self.test.clone(),
        }
    }

    /// The size of each sample.
    pub(crate) fn n_shown(&self) -> String {
        format!("n = {}", self.n.join(", "))
    }

    /// What one that rejected H0 reads.
    pub(crate) fn supported(&self) -> String {
        format!(
            "supported at α = {} (p = {}, {}, {}): {EVIDENCE_NOT_PROOF}",
            self.alpha,
            self.p_shown(),
            self.named(),
            self.n_shown()
        )
    }

    /// What one that did not reads.
    pub(crate) fn not_rejected(&self) -> String {
        let h0 = self
            .h0
            .as_deref()
            .map(|h| format!(" ({h})"))
            .unwrap_or_default();
        format!(
            "not rejected at α = {} (p = {}, {}, {}): the data do not reject H0{h0}, which never shows H0 true, so \
             it supports nothing here",
            self.alpha,
            self.p_shown(),
            self.named(),
            self.n_shown()
        )
    }
}

/// A test's own criteria, when its record reads as reflow2 reads it: `None` when the record is missing or is
/// refused (reflow2's `hypothesis_test_of` keeps only a record that reads).
fn own_criteria(properties: &Properties) -> Option<BTreeMap<&'static str, Option<String>>> {
    let t = HypothesisTest::of(properties)?.ok()?;
    Some(BTreeMap::from([
        ("test", Some(t.test)),
        ("alternative", t.alternative),
        ("alpha", Some(t.alpha)),
        ("h0", t.h0),
        ("h1", t.h1),
        ("variance", t.variance),
    ]))
}

/// A property as a criterion reads it (reflow2's `shown`).
fn shown(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) => Some(s.clone()),
        Value::Float(f) => Some(Json::from(*f).to_string()),
        Value::Int(i) => Some(i.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        other => serde_json::to_string(other).ok(),
    }
}

/// A value of the lock as text: null is nothing.
fn as_text(v: Option<&Json>) -> Option<String> {
    match v? {
        Json::Null => None,
        Json::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}

fn quoted(v: &Option<String>) -> String {
    match v {
        Some(s) => format!("“{s}”"),
        None => "nothing".to_string(),
    }
}

/// The recorded changes to a record, each with its date when it has one, in order of their ids.
fn changes_to(view: &dyn Reader, id: &str) -> Result<Vec<(String, Option<String>)>, ChecksError> {
    let mut out = Vec::new();
    for l in into(view, id, names::link::CHANGED)? {
        let Some(ce) = view.record(names::record::CHANGE_EVENT, &l.from)? else {
            continue;
        };
        let detected_at = text(&ce.properties, "detected_at")
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        out.push((l.from, detected_at));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/// Each criterion of test `id` that differs from its lock (reflow2's `criteria_changes`, without the criteria not
/// locked). A test with no lock, or one that does not read as JSON, has none.
pub fn criteria_changes(
    view: &dyn Reader,
    id: &str,
    properties: &Properties,
) -> Result<Vec<CriterionChange>, ChecksError> {
    let Some(lock) =
        text(properties, CRITERIA_AT_DATA).and_then(|s| serde_json::from_str::<Json>(s).ok())
    else {
        return Ok(Vec::new());
    };
    let attached_at = lock
        .get("attached_at")
        .and_then(Json::as_str)
        .map(str::to_string);
    let when = match &attached_at {
        Some(a) => format!("when its data were attached ({a})"),
        None => "when its data were attached (the attaching write gave no date)".to_string(),
    };
    let mut changes = Vec::new();
    if let Some(now) = own_criteria(properties)
        && let Some(locked) = lock.get("record").and_then(Json::as_object)
    {
        for (k, v_now) in &now {
            let v_then = as_text(locked.get(*k));
            if &v_then != v_now {
                changes.push(CriterionChange {
                    criterion: id.to_string(),
                    field: format!("hypothesis_test.{k}"),
                    says: format!(
                        "the test's {k} in its kept record was {} {when}, and the record attached now says {}: the \
                         test was run again under a changed criterion",
                        quoted(&v_then),
                        quoted(v_now)
                    ),
                    at_data: v_then,
                    now: v_now.clone(),
                });
            }
        }
    }
    if let Some(nodes) = lock.get("nodes").and_then(Json::as_array) {
        for n in nodes {
            let (Some(cid), Some(ctype), Some(f)) = (
                n.get("id").and_then(Json::as_str),
                n.get("type").and_then(Json::as_str),
                n.get("field").and_then(Json::as_str),
            ) else {
                continue;
            };
            let then = as_text(n.get("value"));
            // reflow2 reads a record of a type it does not know as absent; this view refuses the type.
            let current = match view.record(ctype, cid) {
                Ok(r) => r,
                Err(graph::GraphError::RecordTypeNotKnown(_) | graph::GraphError::BadId { .. }) => {
                    None
                }
                Err(e) => return Err(e.into()),
            };
            let now = current.as_ref().and_then(|c| shown(c.properties.get(f)));
            if then == now && current.is_some() {
                continue;
            }
            let changed_when = changes_to(view, cid)?;
            let dated = if changed_when.is_empty() {
                " No ChangeEvent records when it changed: the design shows only that it differs from the lock."
                    .to_string()
            } else {
                format!(
                    " Changed by {}.",
                    changed_when
                        .iter()
                        .map(|(c, d)| match d {
                            Some(d) => format!("{c} ({d})"),
                            None => format!("{c} (undated)"),
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            let says = if current.is_none() {
                format!(
                    "{cid}, a criterion of this test, said {} in `{f}` {when} and is gone now.{dated}",
                    quoted(&then)
                )
            } else {
                format!(
                    "{cid}'s `{f}` was {} {when} and is {} now: changed after the data.{dated}",
                    quoted(&then),
                    quoted(&now)
                )
            };
            changes.push(CriterionChange {
                criterion: cid.to_string(),
                field: f.to_string(),
                at_data: then,
                now,
                says,
            });
        }
    }
    Ok(changes)
}
