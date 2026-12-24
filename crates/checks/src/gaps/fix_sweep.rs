//! The changes that may have fixed a defect still read open: those joined to it, and the repairs dated on or after
//! it that changed its subject or a file realizing that subject alone, ranked most likely first, with the ones an
//! acknowledgement already judged not to be its fix marked. The defect-overtaken check asks about them, and the open
//! breaches check leaves the defects it asks about alone.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`changes_that_may_have_fixed`, `fix_candidate`,
//! `recorded_as_fixing_another`, `repairs_judged_for`, `FixLink`, `FixCandidate`, `FixSweep`) and `arrival.rs`
//! (`finding_is_closed`, `asserts_a_link`).

use schema::names;
use std::collections::BTreeSet;

use super::common::{into, name_of, out_of, record_by_id, text};
use super::stands::Stands;
use crate::check::ChecksError;
use graph::{Link, Reader, Record};
use views::Kept;

/// Whether a finding is closed: a `valid_to`, or an INVALIDATES link from anything (reflow2's `finding_is_closed`) that
/// was not itself withdrawn (the owner's word of 2026-12-23).
pub(crate) fn finding_is_closed(stands: Stands<'_>, fact: &Record) -> Result<bool, ChecksError> {
    if text(&fact.properties, "valid_to").is_some_and(|s| !s.is_empty()) {
        return Ok(true);
    }
    let closed_by = stands.far_ends(&fact.id, names::link::INVALIDATES)?;
    Ok(!closed_by.stand.is_empty())
}

/// Whether a link still asserts what it says: not refuted, and not marked spurious (reflow2's `asserts_a_link`).
pub(crate) fn asserts_a_link(l: &Link) -> bool {
    text(&l.properties, "validation_status") != Some("refuted")
        && text(&l.properties, "basis") != Some("spurious")
}

/// The type of the record an id names, as reflow2's index finds it.
pub(super) fn type_of(view: &dyn Reader, id: &str) -> Result<Option<String>, ChecksError> {
    Ok(record_by_id(view, id)?.map(|r| r.record_type))
}

/// How a change came to be offered as a defect's fix.
#[derive(Debug, Clone, PartialEq, Eq)]
enum FixLink {
    CausedByTheDefect,
    NamesTheDefect,
    Mitigates,
    ChangedTheSubject,
    ChangedItsOwnFile(String),
}

impl FixLink {
    fn is_joined(&self) -> bool {
        matches!(
            self,
            FixLink::CausedByTheDefect | FixLink::NamesTheDefect | FixLink::Mitigates
        )
    }

    fn reason(&self, subject_name: &str) -> String {
        match self {
            FixLink::CausedByTheDefect => {
                "the defect CAUSES it (it was made because of this defect)".to_string()
            }
            FixLink::NamesTheDefect => "a repair whose CHANGED set names this defect".to_string(),
            FixLink::Mitigates => "it MITIGATES this defect".to_string(),
            FixLink::ChangedTheSubject => format!("a repair that CHANGED “{subject_name}”"),
            FixLink::ChangedItsOwnFile(file) => {
                format!("a repair that CHANGED {file}, which realizes “{subject_name}” alone")
            }
        }
    }
}

/// A change offered as a defect's fix.
#[derive(Debug, Clone)]
pub(super) struct FixCandidate {
    pub id: String,
    pub name: String,
    link: FixLink,
    detected_at: Option<String>,
    day: Option<i64>,
    is_repair: bool,
    breadth: usize,
    pub judged: bool,
}

impl FixCandidate {
    fn before(&self, recorded_on: Option<i64>) -> bool {
        matches!((self.day, recorded_on), (Some(d), Some(r)) if d < r)
    }

    fn dating(&self, recorded_on: Option<i64>) -> String {
        match (&self.detected_at, self.day, recorded_on) {
            (Some(at), Some(d), Some(r)) if d == r => {
                format!("dated {at}, the day the defect was recorded")
            }
            (Some(at), Some(d), Some(r)) => format!("dated {at}, {} day(s) after it", d - r),
            (Some(at), _, _) => format!("dated {at}"),
            (None, _, _) => "undated — the join places it after the defect".to_string(),
        }
    }

    fn rank(&self) -> (bool, bool, bool, bool, i64, usize, String) {
        (
            self.judged,
            !self.link.is_joined(),
            !self.is_repair,
            self.day.is_none(),
            self.day.unwrap_or(i64::MAX),
            self.breadth,
            self.id.clone(),
        )
    }

    /// One line of the list a finding gives: the change, why it is offered, when, and whether it was judged.
    pub(super) fn line(&self, i: usize, subject_name: &str, recorded_on: Option<i64>) -> String {
        format!(
            "({}) {}{} — {}; {}{}",
            i + 1,
            self.id,
            if self.name == self.id {
                String::new()
            } else {
                format!(" “{}”", self.name)
            },
            self.link.reason(subject_name),
            self.dating(recorded_on),
            if self.judged {
                " — ALREADY JUDGED not to have fixed it"
            } else {
                ""
            }
        )
    }

    pub(super) fn is_joined(&self) -> bool {
        self.link.is_joined()
    }
}

/// The changes offered for one defect, and those set aside, by why.
#[derive(Debug, Default)]
pub(super) struct FixSweep {
    pub offered: Vec<FixCandidate>,
    judged_by: BTreeSet<String>,
    undated: BTreeSet<String>,
    attributed: BTreeSet<String>,
    not_repairs: BTreeSet<String>,
    shared_only: BTreeSet<String>,
    shared_files: BTreeSet<String>,
}

impl FixSweep {
    /// The evidence a finding gives.
    pub(super) fn evidence(&self, fact_id: &str, recorded: &str, subject: &str) -> String {
        const NAMED: usize = 5;
        let names = |ids: &BTreeSet<String>| {
            let mut s = ids
                .iter()
                .take(NAMED)
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(", ");
            let more = ids.len().saturating_sub(NAMED);
            if more > 0 {
                s.push_str(&format!(" and {more} more"));
            }
            s
        };
        let joined = self.offered.iter().filter(|c| c.link.is_joined()).count();
        let near = self.offered.len() - joined;
        let recorded = if recorded.is_empty() {
            "no valid_from, so only changes joined to it are offered".to_string()
        } else {
            format!("valid_from={recorded}")
        };
        let mut s = format!(
            "TemporalFact '{fact_id}' (fact_type=defect, {recorded}, no valid_to) has no incoming INVALIDATES. \
             Offered: {joined} change(s) JOINED to it (it CAUSES them, they MITIGATE it, or a repair's CHANGED set \
             names it) and {near} repair(s) dated on or after it that CHANGED its subject '{subject}' or an \
             Artifact realizing that subject alone."
        );
        let judged = self.offered.iter().filter(|c| c.judged).count();
        if judged > 0 {
            s.push_str(&format!(
                " {judged} of them were already judged not to be its fix ({}) and are not the question.",
                names(&self.judged_by)
            ));
        }
        if !self.undated.is_empty() {
            s.push_str(&format!(
                " {} undated repair(s) on the subject could not be ordered against the fact and are not offered: \
                 {}.",
                self.undated.len(),
                names(&self.undated)
            ));
        }
        if !self.attributed.is_empty() {
            s.push_str(&format!(
                " {} repair(s) on the subject are recorded as fixing another finding and are not offered: {}.",
                self.attributed.len(),
                names(&self.attributed)
            ));
        }
        if !self.shared_only.is_empty() {
            s.push_str(&format!(
                " {} repair(s) touched only a file shared with other capabilities ({}) and are not offered — a \
                 change to a shared file counts only where it CHANGED the subject itself: {}.",
                self.shared_only.len(),
                names(&self.shared_files),
                names(&self.shared_only)
            ));
        }
        if !self.not_repairs.is_empty() {
            s.push_str(&format!(
                " {} later change(s) on the same subject were not repairs (a feature, a refactor, a resync) and are \
                 not offered unless joined to it: {}.",
                self.not_repairs.len(),
                names(&self.not_repairs)
            ));
        }
        s
    }
}

/// A ChangeEvent as a candidate fix, or nothing when the id names none (reflow2's `fix_candidate`).
fn fix_candidate(
    view: &dyn Reader,
    id: &str,
    link: FixLink,
) -> Result<Option<FixCandidate>, ChecksError> {
    let Some(ev) = view.record(names::record::CHANGE_EVENT, id)? else {
        return Ok(None);
    };
    let change_type = text(&ev.properties, "change_type").unwrap_or("");
    let detected_at = text(&ev.properties, "detected_at")
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Ok(Some(FixCandidate {
        id: id.to_string(),
        name: name_of(&ev),
        day: detected_at.as_deref().and_then(schema::dates::parse_day),
        detected_at,
        is_repair: change_type == "defect_fix" || change_type == "test_failure_fix",
        breadth: 0,
        link,
        judged: false,
    }))
}

/// Whether the change is recorded as fixing a finding other than this one (reflow2's `recorded_as_fixing_another`).
fn recorded_as_fixing_another(
    view: &dyn Reader,
    change_id: &str,
    fact_id: &str,
) -> Result<bool, ChecksError> {
    let is_finding = |id: &str| -> Result<bool, ChecksError> {
        Ok(type_of(view, id)?.as_deref() == Some(names::record::TEMPORAL_FACT))
    };
    for t in [names::link::INVALIDATES, names::link::MITIGATES] {
        for l in out_of(view, change_id, t)? {
            if l.to != fact_id && is_finding(&l.to)? {
                return Ok(true);
            }
        }
    }
    for l in into(view, change_id, names::link::CAUSES)? {
        if l.from != fact_id && is_finding(&l.from)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The changes an accepted acknowledgement of this defect's finding judged not to be its fix, and those
/// acknowledgements (reflow2's `repairs_judged_for`).
fn repairs_judged_for(
    view: &dyn Reader,
    fact_id: &str,
) -> Result<(BTreeSet<String>, BTreeSet<String>), ChecksError> {
    let mut judged = BTreeSet::new();
    let mut decisions = BTreeSet::new();
    for l in out_of(view, fact_id, names::link::GOVERNED_BY)? {
        let Some(hash) = l.to.strip_prefix("decision:ack:") else {
            continue;
        };
        if hash.starts_with("heal:")
            || crate::run::acknowledgement(view, &format!("gap:{hash}"))?.is_none()
        {
            continue;
        }
        let mut any = false;
        for g in into(view, &l.to, names::link::GOVERNED_BY)? {
            if type_of(view, &g.from)?.as_deref() == Some(names::record::CHANGE_EVENT) {
                judged.insert(g.from);
                any = true;
            }
        }
        if any {
            decisions.insert(l.to);
        }
    }
    Ok((judged, decisions))
}

/// The changes that may have fixed the defect `fact_id`, recorded against `subject` on `recorded_on` (reflow2's
/// `changes_that_may_have_fixed`).
pub(super) fn changes_that_may_have_fixed(
    view: &dyn Reader,
    views: &dyn Kept,
    fact_id: &str,
    subject: &str,
    recorded_on: Option<i64>,
) -> Result<FixSweep, ChecksError> {
    let is_change = |id: &str| -> Result<bool, ChecksError> {
        Ok(type_of(view, id)?.as_deref() == Some(names::record::CHANGE_EVENT))
    };
    let mut introduced: BTreeSet<String> = BTreeSet::new();
    for l in into(view, fact_id, names::link::CAUSES)? {
        if is_change(&l.from)? && asserts_a_link(&l) {
            introduced.insert(l.from);
        }
    }
    let mut sweep = FixSweep::default();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut joins: Vec<(String, FixLink)> = Vec::new();
    for l in out_of(view, fact_id, names::link::CAUSES)? {
        if is_change(&l.to)? && asserts_a_link(&l) {
            joins.push((l.to, FixLink::CausedByTheDefect));
        }
    }
    for l in into(view, fact_id, names::link::MITIGATES)? {
        if is_change(&l.from)? {
            joins.push((l.from, FixLink::Mitigates));
        }
    }
    for l in into(view, fact_id, names::link::CHANGED)? {
        joins.push((l.from, FixLink::NamesTheDefect));
    }
    for (id, link) in joins {
        if seen.contains(&id) || introduced.contains(&id) || views.is_withdrawn(&id)? {
            continue;
        }
        let Some(c) = fix_candidate(view, &id, link)? else {
            continue;
        };
        if matches!(c.link, FixLink::NamesTheDefect) && !c.is_repair {
            continue;
        }
        if c.before(recorded_on) {
            continue;
        }
        seen.insert(id);
        sweep.offered.push(c);
    }
    if recorded_on.is_some() {
        let mut watched: Vec<(String, FixLink)> =
            vec![(subject.to_string(), FixLink::ChangedTheSubject)];
        let mut shared: Vec<String> = Vec::new();
        for l in into(view, subject, names::link::REALIZES)? {
            let realizes: BTreeSet<String> = out_of(view, &l.from, names::link::REALIZES)?
                .into_iter()
                .map(|r| r.to)
                .collect();
            if realizes.len() == 1 {
                watched.push((l.from.clone(), FixLink::ChangedItsOwnFile(l.from)));
            } else {
                shared.push(l.from);
            }
        }
        for (w, link) in watched {
            for l in into(view, &w, names::link::CHANGED)? {
                let id = l.from;
                if seen.contains(&id)
                    || introduced.contains(&id)
                    || !is_change(&id)?
                    || views.is_withdrawn(&id)?
                {
                    continue;
                }
                let Some(c) = fix_candidate(view, &id, link.clone())? else {
                    continue;
                };
                if c.before(recorded_on) {
                    continue;
                }
                if !c.is_repair {
                    if c.day.is_some() {
                        sweep.not_repairs.insert(id);
                    }
                    continue;
                }
                if recorded_as_fixing_another(view, &id, fact_id)? {
                    sweep.attributed.insert(id);
                    continue;
                }
                if c.day.is_none() {
                    sweep.undated.insert(id);
                    continue;
                }
                seen.insert(id);
                sweep.offered.push(c);
            }
        }
        for file in shared {
            for l in into(view, &file, names::link::CHANGED)? {
                let id = l.from;
                if seen.contains(&id)
                    || introduced.contains(&id)
                    || !is_change(&id)?
                    || views.is_withdrawn(&id)?
                {
                    continue;
                }
                let Some(c) = fix_candidate(view, &id, FixLink::ChangedTheSubject)? else {
                    continue;
                };
                if c.is_repair && c.day.is_some() && !c.before(recorded_on) {
                    sweep.shared_only.insert(id);
                    sweep.shared_files.insert(file.clone());
                }
            }
        }
    }
    for id in &seen {
        sweep.undated.remove(id);
        sweep.attributed.remove(id);
        sweep.not_repairs.remove(id);
        sweep.shared_only.remove(id);
    }
    let named: BTreeSet<String> = sweep
        .attributed
        .iter()
        .chain(sweep.not_repairs.iter())
        .chain(sweep.undated.iter())
        .cloned()
        .collect();
    sweep.shared_only.retain(|id| !named.contains(id));
    let (judged, decisions) = repairs_judged_for(view, fact_id)?;
    for c in &mut sweep.offered {
        c.judged = judged.contains(&c.id);
        c.breadth = out_of(view, &c.id, names::link::CHANGED)?.len();
    }
    sweep.judged_by = decisions;
    sweep.offered.sort_by_key(FixCandidate::rank);
    Ok(sweep)
}
