//! What the design records broken and nothing has closed: an open defect (unless the defect-overtaken check asks
//! about it), a limit its own readings break, a part recorded as violating a constraint, and a rule violation ruled
//! must-fix and not recorded fixed. One finding for each, most recently recorded first.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_open_breaches`, `breaches_not_closed`), with its severity and
//! most of its words; a limit's readings are read as reflow2's `budget_report` reads them (`budget`). reflow2's name
//! "the `invalidates` tool", which flo2-core runs only as a `draw_edges` item, and `set_violation_status`, which it
//! does not keep: a violation is recorded fixed or waived by writing its link again with `create_edge`, which keeps
//! none of the link's properties it is not given (the owner's word of 2026-12-13; interface 10, rule 7 and
//! section 8).

use schema::names;
use std::collections::BTreeSet;

use super::budget::{self, Verdict};
use super::common::{into, is_parked, name_of, record_by_id, text};
use super::defect_overtaken_by_change;
use super::fix_sweep::finding_is_closed;
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use graph::Value;

/// The open-breaches check.
#[derive(Debug)]
pub(crate) struct OpenBreaches;

/// What kind of breach it is (reflow2's `OpenBreach.kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    DefectFinding,
    LimitExceeded,
    Violates,
    RuleViolationMustFix,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::DefectFinding => "defect_finding",
            Kind::LimitExceeded => "limit_exceeded",
            Kind::Violates => "violates",
            Kind::RuleViolationMustFix => "rule_violation_must_fix",
        }
    }
}

/// One record of something broken (reflow2's `OpenBreach`).
struct Breach {
    kind: Kind,
    id: String,
    name: String,
    subject_id: Option<String>,
    recorded_on: Option<String>,
    basis: Option<String>,
    detail: String,
    affected: Vec<String>,
    finding_id: String,
}

impl Breach {
    #[allow(clippy::too_many_arguments)]
    fn new(
        kind: Kind,
        id: String,
        name: String,
        subject_id: Option<String>,
        recorded_on: Option<String>,
        basis: Option<String>,
        detail: String,
        mut affected: Vec<String>,
    ) -> Breach {
        affected.sort();
        affected.dedup();
        let finding_id = crate::finding::finding_id(FindingName::OpenBreach, &affected);
        Breach {
            kind,
            id,
            name,
            subject_id,
            recorded_on,
            basis,
            detail,
            affected,
            finding_id,
        }
    }
}

/// Everything recorded broken and not closed, most recently recorded first (reflow2's `breaches_not_closed`).
fn breaches(view: &dyn graph::Reader, views: &dyn views::Kept) -> Result<Vec<Breach>, ChecksError> {
    let stands = Stands::of(view, Some(views));
    let mut out = Vec::new();
    for fact in live_records(view, views, names::record::TEMPORAL_FACT)? {
        let prop = |k: &str| text(&fact.properties, k).map(str::to_string);
        if prop("fact_type").as_deref() != Some("defect") {
            continue;
        }
        if finding_is_closed(stands, &fact)? || is_parked(view, &fact.id)? {
            continue;
        }
        let subject_id = prop("subject_id").filter(|s| !s.is_empty());
        // What is broken in something nobody wants any more is no breach of what the design holds.
        if let Some(subject) = &subject_id
            && stands.not_wanted(subject)?.is_some()
        {
            continue;
        }
        let mut affected = vec![fact.id.clone()];
        if let Some(s) = &subject_id {
            affected.push(s.clone());
        }
        out.push(Breach::new(
            Kind::DefectFinding,
            fact.id.clone(),
            name_of(&fact),
            subject_id,
            prop("valid_from").filter(|s| !s.is_empty()),
            prop("basis"),
            "recorded as a defect: something measured or observed broken".to_string(),
            affected,
        ));
    }
    for c in live_records(view, views, names::record::CONSTRAINT)? {
        if is_parked(view, &c.id)? {
            continue;
        }
        let is_kpp = text(&c.properties, "category") == Some("kpp");
        if !is_kpp && c.properties.get("limit").and_then(Value::as_f64).is_some() {
            let r = budget::report(stands, &c)?;
            if r.verdict == Verdict::Exceeded {
                let mut affected = vec![c.id.clone()];
                affected.extend(r.contributors.iter().map(|p| p.node_id.clone()));
                let worst = r
                    .judged_part
                    .as_deref()
                    .map(|p| format!(", worst part {p}"))
                    .unwrap_or_default();
                let latest = r
                    .contributors
                    .iter()
                    .filter_map(|p| p.measured_at.clone())
                    .max();
                let basis = if r.basis_coverage.contains_key("measured") {
                    Some("measured".to_string())
                } else {
                    r.basis_coverage.keys().next().cloned()
                };
                out.push(Breach::new(
                    Kind::LimitExceeded,
                    c.id.clone(),
                    name_of(&c),
                    r.judged_part.clone(),
                    latest,
                    basis,
                    format!(
                        "its readings break it: {} {} against a {} of {}{worst}",
                        r.judged_on,
                        r.judged_total.unwrap_or(r.total),
                        r.direction,
                        r.limit.map(|l| l.to_string()).unwrap_or_default()
                    ),
                    affected,
                ));
            }
        }
        for l in into(view, &c.id, names::link::VIOLATES)? {
            if stands.not_wanted(&l.from)?.is_some() {
                continue;
            }
            let evidence = text(&l.properties, "evidence")
                .filter(|s| !s.is_empty())
                .map(|s| format!(": {s}"))
                .unwrap_or_default();
            out.push(Breach::new(
                Kind::Violates,
                c.id.clone(),
                name_of(&c),
                Some(l.from.clone()),
                None,
                None,
                format!("{} is recorded as violating it{evidence}", l.from),
                vec![l.from.clone(), c.id.clone()],
            ));
        }
    }
    for rule in live_records(view, views, names::record::ENVIRONMENT_RULE)? {
        for l in into(view, &rule.id, names::link::VIOLATES_RULE)? {
            let p = |k: &str| text(&l.properties, k);
            if p("status") != Some("rejected")
                || p("resolved_at").is_some_and(|s| !s.is_empty())
                || stands.not_wanted(&l.from)?.is_some()
            {
                continue;
            }
            out.push(Breach::new(
                Kind::RuleViolationMustFix,
                rule.id.clone(),
                name_of(&rule),
                Some(l.from.clone()),
                p("detected_at").map(str::to_string),
                None,
                format!(
                    "{} violates it and was ruled must-fix (`rejected`), with no `resolved_at` recorded",
                    l.from
                ),
                vec![rule.id.clone(), l.from.clone()],
            ));
        }
    }
    out.sort_by(|a, b| {
        b.recorded_on
            .cmp(&a.recorded_on)
            .then(a.id.cmp(&b.id))
            .then(a.finding_id.cmp(&b.finding_id))
    });
    Ok(out)
}

/// One open breach, as `loop_status` lists it (reflow2's `OpenBreach`, its fields and the rules for leaving them
/// out).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct OpenBreach {
    /// `defect_finding`, `limit_exceeded`, `violates` or `rule_violation_must_fix`.
    pub kind: String,
    /// The record that says it is broken: the TemporalFact, the Constraint or the EnvironmentRule.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What it is about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_id: Option<String>,
    /// When it was recorded or measured, when the record says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_on: Option<String>,
    /// `measured`, `estimated`, ... when the record says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    /// What is broken, in a clause.
    pub detail: String,
    /// The `open_breach` finding that asks about it.
    pub gap_id: String,
}

/// Every breach not closed and not ruled on, its `open_breach` finding unacknowledged, most recently recorded first
/// (reflow2's `open_breaches`).
pub fn open_breaches(
    view: &dyn graph::Reader,
    views: &dyn views::Kept,
) -> Result<Vec<OpenBreach>, ChecksError> {
    let mut out = Vec::new();
    for b in breaches(view, views)? {
        if crate::run::acknowledgement(view, &b.finding_id)?.is_some() {
            continue;
        }
        out.push(OpenBreach {
            kind: b.kind.as_str().to_string(),
            id: b.id,
            name: b.name,
            subject_id: b.subject_id,
            recorded_on: b.recorded_on,
            basis: b.basis,
            detail: b.detail,
            gap_id: b.finding_id,
        });
    }
    Ok(out)
}

impl Check for OpenBreaches {
    fn name(&self) -> &'static str {
        "open_breaches"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::OpenBreach]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        // The defects the defect-overtaken check asks about are its question, not this one's.
        let asked: BTreeSet<String> = defect_overtaken_by_change::findings(view, views)?
            .into_iter()
            .flat_map(|f| f.affected_ids)
            .collect();
        let name_of_id = |id: &str| {
            record_by_id(view, id)
                .ok()
                .flatten()
                .map(|n| name_of(&n))
                .unwrap_or_else(|| id.to_string())
        };
        let mut found = Vec::new();
        for b in breaches(view, views)? {
            if b.kind == Kind::DefectFinding && asked.contains(&b.id) {
                continue;
            }
            let subject = || b.subject_id.as_deref().map(name_of_id).unwrap_or_default();
            let (title, close) = match b.kind {
                Kind::DefectFinding => (
                    format!("“{}” is recorded broken and nothing has closed it", b.name),
                    "If it was fixed, draw INVALIDATES (a `draw_edges` item `invalidates`) from the change or the \
                     decision that fixed it: a decision that only rests on it, or a change that answered it, does \
                     not close it. If it lapsed, set valid_to on the fact.",
                ),
                Kind::LimitExceeded => (
                    format!("“{}” is broken by its own readings", b.name),
                    "It closes by itself when the design changes and the readings fit (re-state the contribution on \
                     its CONSTRAINS edge with the new measurement), or when the limit itself was wrong and is \
                     corrected.",
                ),
                Kind::Violates => (
                    format!("“{}” is recorded as violating “{}”", subject(), b.name),
                    "When the part no longer breaks it, delete the VIOLATES edge (the record of the change that \
                     fixed it says what happened).",
                ),
                Kind::RuleViolationMustFix => (
                    format!(
                        "“{}” was ruled must-fix against “{}” and is not recorded fixed",
                        subject(),
                        b.name
                    ),
                    "When it is fixed, write the VIOLATES_RULE link again with `create_edge`, its `props` carrying \
                     `status` `rejected` and `resolved_at` (the date it was fixed) beside every property it already \
                     has, since a link written again keeps none it is not given: the violation is kept for audit, \
                     never deleted. If an authority grants a variance instead, `status` `confirmed` written the \
                     same way records the waiver.",
                ),
            };
            let recorded = b
                .recorded_on
                .as_deref()
                .map(|d| format!(" (as of {d})"))
                .unwrap_or_default();
            let basis = b
                .basis
                .as_deref()
                .map(|x| format!(" Basis: {x}."))
                .unwrap_or_default();
            let mut finding = Finding::new(
                FindingName::OpenBreach,
                Scope::Project,
                0.75,
                title,
                format!(
                    "“{}”{recorded} is {}.{basis} The design still records it broken. {close} If it stands on \
                     purpose (a waiver, a known limit accepted), acknowledge this gap with the reason: that ruling \
                     is kept and takes it out of the loop.",
                    b.name, b.detail
                ),
                b.affected.clone(),
                1,
                format!(
                    "open breach of kind `{}` on '{}': {}.",
                    b.kind.as_str(),
                    b.id,
                    b.detail
                ),
            );
            finding.id = b.finding_id.clone();
            found.push(finding);
        }
        Ok(Ran::Findings(found))
    }
}
