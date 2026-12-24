//! The follow-ups captured and never revisited: TemporalFacts of `fact_type` `follow_up`, bare or tagged
//! (`follow_up:issue`, `follow_up:idea`), with no `valid_to` and nothing INVALIDATING them, oldest first, each with
//! where settling it goes by its tag.
//!
//! Drawn from reflow2 0.105.0's `report.rs` (`FollowUp`, `FOLLOW_UP_FACT_TYPE`, `follow_up_tag`, `settle_toward`,
//! `open_follow_ups`), with its words. Every TemporalFact is read, as reflow2's scan reads them, a withdrawn one
//! included.

use schema::names;
use serde::Serialize;

use crate::ChecksError;
use crate::gaps::common::text;
use crate::gaps::fix_sweep::finding_is_closed;
use crate::gaps::stands::Stands;

/// The `fact_type` every follow-up carries, bare or tagged.
pub(crate) const FOLLOW_UP_FACT_TYPE: &str = "follow_up";

/// One follow-up captured and not yet settled.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FollowUp {
    /// The fact.
    pub fact_id: String,
    /// The record it was captured against.
    pub subject_id: String,
    /// The person's own sentence, as captured.
    pub statement: String,
    /// When it was captured, when the capture said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captured_on: Option<String>,
    /// The tag the person's word gave it (`issue`, `idea`); absent when nobody said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Where settling it goes, by its tag.
    pub settle_toward: String,
}

/// Whether a `fact_type` is a follow-up, and with which tag: `follow_up` is untagged, `follow_up:issue` is tagged
/// `issue`, `follow_up:` is untagged, and anything else is not a follow-up (reflow2's `follow_up_tag`).
pub(crate) fn follow_up_tag(fact_type: &str) -> Option<Option<&str>> {
    let rest = fact_type.strip_prefix(FOLLOW_UP_FACT_TYPE)?;
    if rest.is_empty() {
        return Some(None);
    }
    let tag = rest.strip_prefix(':')?.trim();
    Some((!tag.is_empty()).then_some(tag))
}

fn settle_toward(tag: Option<&str>) -> String {
    match tag {
        Some("issue") => {
            "an issue: root-cause it, then close it with the finding that has a cause, \
                          a planned check, or a word saying why it is dropped"
                .to_string()
        }
        Some("idea") => {
            "an idea: brainstorm it or capture it as intent (capture-intent), or close \
                         it with a word saying why it is dropped"
                .to_string()
        }
        None => "untagged: ask the person whether it is an issue, an idea or done, then settle it \
                 that way"
            .to_string(),
        Some(other) => format!(
            "tagged `{other}`: settle it with the person — a finding, a check, an idea, intent, \
             or closed with a word"
        ),
    }
}

/// The open follow-ups, oldest first, then by id: none that an accepted decision has withdrawn (the owner's word of
/// 2026-12-23). One recorded against a record that was withdrawn stays: it is a person's own sentence, and what becomes
/// of it is theirs to say.
pub(crate) fn open_follow_ups(stands: Stands<'_>) -> Result<Vec<FollowUp>, ChecksError> {
    let mut out = Vec::new();
    for n in stands
        .view()
        .records_of_type(names::record::TEMPORAL_FACT)?
    {
        let n = n?;
        let prop = |k: &str| text(&n.properties, k).map(str::to_string);
        let fact_type = prop("fact_type").unwrap_or_default();
        let Some(tag) = follow_up_tag(&fact_type) else {
            continue;
        };
        if finding_is_closed(stands, &n)? || stands.is_withdrawn(&n.id)? {
            continue;
        }
        out.push(FollowUp {
            fact_id: n.id.clone(),
            subject_id: prop("subject_id").unwrap_or_default(),
            statement: prop("statement")
                .or_else(|| prop("name"))
                .unwrap_or_default(),
            captured_on: prop("valid_from"),
            tag: tag.map(str::to_string),
            settle_toward: settle_toward(tag),
        });
    }
    out.sort_by(|a, b| {
        a.captured_on
            .cmp(&b.captured_on)
            .then(a.fact_id.cmp(&b.fact_id))
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::follow_up_tag;

    #[test]
    fn a_follow_up_tag_is_read_off_its_fact_type() {
        assert_eq!(follow_up_tag("follow_up"), Some(None));
        assert_eq!(follow_up_tag("follow_up:issue"), Some(Some("issue")));
        assert_eq!(follow_up_tag("follow_up:"), Some(None));
        assert_eq!(follow_up_tag("follow_up: idea "), Some(Some("idea")));
        assert_eq!(follow_up_tag("follow_upx"), None);
        assert_eq!(follow_up_tag("defect"), None);
    }
}
