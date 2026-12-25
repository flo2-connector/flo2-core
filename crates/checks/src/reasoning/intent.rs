//! What a requirement, a capability or an interface says as its owner's intent: whether it is wanted, whatever is built.
//!
//! - a requirement by its status: accepted or met holds, proposed or deferred is unknown, dropped fails;
//! - a capability, whose status says only how far it is built, by the needs it serves: it holds when one is accepted,
//!   fails when every one is dropped, and is unknown otherwise;
//! - an interface, which has no status, by the decisions that govern it: it holds when one is accepted, fails when
//!   every one was rejected or superseded, and is unknown otherwise.
//!
//! The decision the step concludes lends nothing: what exists because of it is no reason for it.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`intent_truth`, `intent_applies_to`), with its words, the long runs of
//! spaces that stand inside some of them too. What differs: a decision that was itself withdrawn governs nothing, as
//! everywhere else in this module ([`crate::gaps::stands`]).

use graph::Record;
use schema::names::{link, record};

use super::links::Reasoning;
use super::rules::Truth;
use super::says::{self, text};
use crate::check::ChecksError;

const AS_INTENT: &str = "read as its owner's intent";

impl Reasoning<'_> {
    /// Whether the record says both that it is wanted and that it is there: a requirement that is a need and no
    /// statement of an argument, a capability, an interface.
    pub(super) fn says_what_is_wanted(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self
            .held(id)?
            .is_some_and(|r| match r.record_type.as_str() {
                record::REQUIREMENT => {
                    says::kind(&r.properties).is_none_or(|k| k.trim().is_empty())
                        && !says::is_taken_as_given(&r.properties)
                }
                record::CAPABILITY | record::INTERFACE => true,
                _ => false,
            }))
    }

    /// How the record reads by its owner's acceptance; `conclusion` is what the step taking it up concludes.
    pub(super) fn accepted(
        &self,
        of: &Record,
        conclusion: Option<&str>,
    ) -> Result<(Truth, String), ChecksError> {
        match of.record_type.as_str() {
            record::REQUIREMENT => self.requirement_accepted(of, conclusion),
            record::CAPABILITY => self.capability_accepted(of),
            record::INTERFACE => self.interface_accepted(of, conclusion),
            other => Ok((Truth::Unknown, format!("a {other} is not read as intent"))),
        }
    }

    fn status_of(&self, record_type: &str, id: &str) -> Result<String, ChecksError> {
        Ok(self
            .get(record_type, id)?
            .and_then(|r| text(&r.properties, "status").map(str::to_string))
            .unwrap_or_else(|| "proposed".to_string()))
    }

    fn requirement_accepted(
        &self,
        of: &Record,
        conclusion: Option<&str>,
    ) -> Result<(Truth, String), ChecksError> {
        if let Some(conclusion) = conclusion
            && self
                .out_of(&of.id, link::GOVERNED_BY)?
                .iter()
                .any(|l| l.to == conclusion)
        {
            return Ok((
                Truth::Unknown,
                format!(
                    "{AS_INTENT}, but it exists because of {}, the decision this step                              concludes, so it cannot be a reason for that decision: the                              support would be circular",
                    conclusion
                ),
            ));
        }
        Ok(match text(&of.properties, "status").unwrap_or("proposed") {
            "accepted" => (
                Truth::Holds,
                format!(
                    "{AS_INTENT}: accepted by its owner, so it is required (whether it is                              delivered is read apart)"
                ),
            ),
            "met" => (
                Truth::Holds,
                format!("{AS_INTENT}: accepted by its owner, and met"),
            ),
            "dropped" => (
                Truth::Fails,
                format!("{AS_INTENT}: dropped by its owner, so it is no longer required"),
            ),
            "deferred" => (
                Truth::Unknown,
                format!(
                    "{AS_INTENT}: deferred by its owner, so it is set aside, not                              required now"
                ),
            ),
            other => (
                Truth::Unknown,
                format!("{AS_INTENT}: its status is {other}, so its owner has not accepted it"),
            ),
        })
    }

    fn capability_accepted(&self, of: &Record) -> Result<(Truth, String), ChecksError> {
        let mut needs = Vec::new();
        for l in self.out_of(&of.id, link::SATISFIES)? {
            if self.type_of(&l.to)?.as_deref() != Some(record::REQUIREMENT) {
                continue;
            }
            let status = if self.is_withdrawn(&l.to)? {
                "dropped".to_string()
            } else {
                self.status_of(record::REQUIREMENT, &l.to)?
            };
            needs.push((l.to, status));
        }
        needs.sort();
        needs.dedup();
        if let Some((need, status)) = needs
            .iter()
            .find(|(_, s)| matches!(s.as_str(), "accepted" | "met"))
        {
            return Ok((
                Truth::Holds,
                format!(
                    "{AS_INTENT}: it serves {need}, a need its owner accepted ({status});                              whether it is built is read apart"
                ),
            ));
        }
        if needs.is_empty() {
            return Ok((
                Truth::Unknown,
                format!(
                    "{AS_INTENT}: it satisfies no requirement, so no owner has accepted a                              need for it"
                ),
            ));
        }
        let said = each_with_its_status(&needs);
        Ok(if needs.iter().all(|(_, s)| s == "dropped") {
            (
                Truth::Fails,
                format!("{AS_INTENT}: every need it serves was dropped: {said}"),
            )
        } else {
            (
                Truth::Unknown,
                format!("{AS_INTENT}: no need it serves is accepted by its owner: {said}"),
            )
        })
    }

    fn interface_accepted(
        &self,
        of: &Record,
        conclusion: Option<&str>,
    ) -> Result<(Truth, String), ChecksError> {
        let mut governors = Vec::new();
        let mut by_the_conclusion = None;
        for l in self.out_of(&of.id, link::GOVERNED_BY)? {
            if self.type_of(&l.to)?.as_deref() != Some(record::DECISION)
                || self.is_withdrawn(&l.to)?
            {
                continue;
            }
            if Some(l.to.as_str()) == conclusion {
                by_the_conclusion = conclusion;
                continue;
            }
            let status = self.status_of(record::DECISION, &l.to)?;
            governors.push((l.to, status));
        }
        governors.sort();
        governors.dedup();
        if let Some((d, _)) = governors.iter().find(|(_, s)| s == "accepted") {
            return Ok((
                Truth::Holds,
                format!("{AS_INTENT}: governed by {d}, a decision its owner accepted"),
            ));
        }
        if governors.is_empty() {
            let why = match by_the_conclusion {
                Some(decision) => format!(
                    "{AS_INTENT}, but it is governed only by {}, the decision this                                  step concludes, so it cannot be a reason for that decision: the                                  support would be circular",
                    decision
                ),
                None => format!(
                    "{AS_INTENT}: no decision governs it, so its owner has not                                  accepted it"
                ),
            };
            return Ok((Truth::Unknown, why));
        }
        let said = each_with_its_status(&governors);
        Ok(
            if governors
                .iter()
                .all(|(_, s)| matches!(s.as_str(), "rejected" | "superseded"))
            {
                (
                    Truth::Fails,
                    format!("{AS_INTENT}: every decision governing it was let go: {said}"),
                )
            } else {
                (
                    Truth::Unknown,
                    format!("{AS_INTENT}: no decision governing it is accepted: {said}"),
                )
            },
        )
    }
}

/// Records with their statuses, as the texts name them.
fn each_with_its_status(records: &[(String, String)]) -> String {
    records
        .iter()
        .map(|(id, status)| format!("{id} ({status})"))
        .collect::<Vec<_>>()
        .join(", ")
}
