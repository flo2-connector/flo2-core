//! A finding (interface 6, section 2): what reflow2 calls a gap, with the same fields, because the tools' replies
//! carry them; its id, fixed by what it is about (rule 4); the ids of the records that acknowledge it and that record
//! it was put to someone; and the order findings are given in.
//!
//! Drawn from reflow2 0.105.0's `detect.rs`: `GapCandidate`, `GapScope`, `gap_id`, `ack_decision_id`,
//! `asked_question_id`, `default_suggested_depth`, the sort at the end of `all_gaps`, and `group_shared_causes`; and
//! `nodes::fnv1a`, the hash.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::names::FindingName;

/// How wide a finding is: reflow2's `GapScope`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// The whole design.
    Project,
    /// A stage of its life (concept, design, build, check, run).
    Phase,
    /// Centred on a component.
    Component,
    /// Centred on a capability, or on one requirement or file.
    Capability,
}

/// One finding, with reflow2's field names and the same rules for leaving a field out of a reply: an empty
/// description or evidence is left out, so a reply cut for size can be told from a finding with nothing to say, and a
/// row handed back (to `gap_to_prompt`) reads back without them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    /// `gap:` and 16 hex digits ([`finding_id`]).
    pub id: String,
    /// What was found.
    pub gap_source: FindingName,
    /// How wide it is.
    pub scope: Scope,
    /// From 0 to 1; the more severe first.
    pub severity: f64,
    /// A short summary.
    pub title: String,
    /// Why it matters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The records it is about.
    #[serde(default)]
    pub affected_ids: Vec<String>,
    /// How far around those records to look, 1 to 5; 2 when a row handed back left it out.
    #[serde(default = "default_suggested_depth")]
    pub suggested_depth: u8,
    /// What was read that shows it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub evidence: String,
}

/// The depth every check but one asks for, and so the one a row that lost it is read with.
fn default_suggested_depth() -> u8 {
    2
}

impl Finding {
    /// A finding of `name` about `affected`, its id worked out from both.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: FindingName,
        scope: Scope,
        severity: f64,
        title: impl Into<String>,
        description: impl Into<String>,
        affected_ids: Vec<String>,
        suggested_depth: u8,
        evidence: impl Into<String>,
    ) -> Self {
        Self {
            id: finding_id(name, &affected_ids),
            gap_source: name,
            scope,
            severity,
            title: title.into(),
            description: description.into(),
            affected_ids,
            suggested_depth,
            evidence: evidence.into(),
        }
    }
}

/// The 64-bit FNV-1a hash reflow2 makes a finding's id with (`nodes::fnv1a`).
pub fn fnv1a(input: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in input.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// A finding's id (interface 6, rule 4): the name and the sorted affected ids, joined as reflow2 joins them; or, for
/// a name that counts a whole population, the name and `|aggregate`, so the id holds as the population grows.
pub fn finding_id(name: FindingName, affected: &[String]) -> String {
    if name.is_aggregate() {
        return format!(
            "gap:{:016x}",
            fnv1a(&format!("{}|aggregate", name.as_str()))
        );
    }
    let mut ids = affected.to_vec();
    ids.sort();
    format!(
        "gap:{:016x}",
        fnv1a(&format!("{}|{}", name.as_str(), ids.join(",")))
    )
}

/// The id of the accepted decision that acknowledges the finding `id`: `decision:ack:` and the id without `gap:`.
pub fn acknowledgement_id(id: &str) -> String {
    format!("decision:ack:{}", id.strip_prefix("gap:").unwrap_or(id))
}

/// The id of the question that records the finding `id` was put to someone: `question:` and the id without `gap:`.
pub fn asked_question_id(id: &str) -> String {
    format!("question:{}", id.strip_prefix("gap:").unwrap_or(id))
}

/// Put findings in reflow2's order: those about records first, then the more severe, then by id.
pub fn sort(findings: &mut [Finding]) {
    findings.sort_by(|a, b| {
        a.affected_ids
            .is_empty()
            .cmp(&b.affected_ids.is_empty())
            .then(
                b.severity
                    .partial_cmp(&a.severity)
                    .unwrap_or(Ordering::Equal),
            )
            .then(a.id.cmp(&b.id))
    });
}

/// reflow2's post-pass after the gap checks (`group_shared_causes`): where one capability has both an unallocated and
/// an unrealized finding, each of them names the others and the one call that clears them together.
///
/// reflow2's note says one `allocate` call clears them; `allocate` is run here only as a `draw_edges` item, so the
/// note says so (interface 10, rule 7 and section 8).
///
/// reflow2 walks the capabilities in a hash map's order; a finding about one capability gets one note either way,
/// and a capability is walked here in id order, so a finding about two such capabilities gets its notes in id order.
pub fn group_shared_causes(findings: &mut [Finding]) {
    let mut by_capability: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, f) in findings.iter().enumerate() {
        if matches!(
            f.gap_source,
            FindingName::UnallocatedCapability | FindingName::UnrealizedCapability
        ) {
            for id in &f.affected_ids {
                by_capability.entry(id.clone()).or_default().push(i);
            }
        }
    }
    let mut notes: Vec<(usize, String)> = Vec::new();
    for (capability, at) in by_capability {
        let has = |name| at.iter().any(|&i| findings[i].gap_source == name);
        if !(has(FindingName::UnallocatedCapability) && has(FindingName::UnrealizedCapability)) {
            continue;
        }
        for &i in &at {
            let others: Vec<&str> = at
                .iter()
                .filter(|&&j| j != i)
                .map(|&j| findings[j].id.as_str())
                .collect();
            notes.push((
                i,
                format!(
                    " SHARES A CAUSE with {} on '{capability}': these are one missing edge seen from more than one \
                     angle. One `draw_edges` item `allocate` (this capability -> its component) clears them together; \
                     the artifacts already realize the component, which is why the unrealized finding fires.",
                    others.join(", ")
                ),
            ));
        }
    }
    for (i, note) in notes {
        findings[i].description.push_str(&note);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_is_the_64_bit_fnv_1a() {
        // The published test values of FNV-1a 64.
        assert_eq!(fnv1a(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a("a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a("foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn an_id_is_the_same_whatever_the_order_of_the_ids_it_is_about() {
        let a = finding_id(
            FindingName::UnsatisfiedRequirement,
            &["req:b".into(), "req:a".into()],
        );
        let b = finding_id(
            FindingName::UnsatisfiedRequirement,
            &["req:a".into(), "req:b".into()],
        );
        assert_eq!(a, b);
        assert_eq!(
            a,
            format!("gap:{:016x}", fnv1a("unsatisfied_requirement|req:a,req:b"))
        );
    }

    #[test]
    fn a_finding_that_counts_a_whole_population_keeps_its_id_as_it_grows() {
        let one = finding_id(FindingName::UnlinkedIntent, &["req:a".into()]);
        let two = finding_id(
            FindingName::UnlinkedIntent,
            &["req:a".into(), "req:b".into()],
        );
        assert_eq!(one, two);
        assert_eq!(
            one,
            format!("gap:{:016x}", fnv1a("unlinked_intent|aggregate"))
        );
    }

    #[test]
    fn eighteen_names_count_a_whole_population() {
        assert_eq!(
            FindingName::ALL.iter().filter(|n| n.is_aggregate()).count(),
            18
        );
        for name in FindingName::ALL {
            assert_eq!(FindingName::from_name(name.as_str()), Some(name));
            assert_eq!(
                serde_json::to_value(name).unwrap(),
                serde_json::Value::from(name.as_str())
            );
        }
    }

    #[test]
    fn the_records_an_acknowledgement_and_a_question_are_kept_in_are_named_from_the_finding() {
        assert_eq!(
            acknowledgement_id("gap:0a77650b58242054"),
            "decision:ack:0a77650b58242054"
        );
        assert_eq!(
            asked_question_id("gap:0a77650b58242054"),
            "question:0a77650b58242054"
        );
    }

    #[test]
    fn findings_about_records_come_first_then_the_more_severe_then_by_id() {
        let f = |name, severity, about: &[&str]| {
            Finding::new(
                name,
                Scope::Capability,
                severity,
                "t",
                "",
                about.iter().map(|s| s.to_string()).collect(),
                2,
                "",
            )
        };
        let mut all = vec![
            f(FindingName::DesignWithoutBuild, 0.9, &[]),
            f(FindingName::UnrealizedCapability, 0.3, &["cap:a"]),
            f(FindingName::UnverifiedCapability, 0.5, &["cap:a"]),
        ];
        sort(&mut all);
        let order: Vec<FindingName> = all.iter().map(|f| f.gap_source).collect();
        assert_eq!(
            order,
            [
                FindingName::UnverifiedCapability,
                FindingName::UnrealizedCapability,
                FindingName::DesignWithoutBuild
            ]
        );
    }

    #[test]
    fn a_row_handed_back_without_its_prose_or_depth_reads_back() {
        let row = serde_json::json!({
            "id": "gap:0000000000000001",
            "gap_source": "unsatisfied_requirement",
            "scope": "capability",
            "severity": 0.5,
            "title": "t",
        });
        let f: Finding = serde_json::from_value(row).unwrap();
        assert_eq!(f.suggested_depth, 2);
        assert!(f.affected_ids.is_empty());
        let back = serde_json::to_value(&f).unwrap();
        assert!(back.get("description").is_none() && back.get("evidence").is_none());
    }

    #[test]
    fn findings_with_a_shared_cause_name_each_other() {
        let a = Finding::new(
            FindingName::UnallocatedCapability,
            Scope::Capability,
            0.5,
            "t",
            "A.",
            vec!["cap:x".into()],
            2,
            "",
        );
        let b = Finding::new(
            FindingName::UnrealizedCapability,
            Scope::Capability,
            0.5,
            "t",
            "B.",
            vec!["cap:x".into()],
            2,
            "",
        );
        let (ida, idb) = (a.id.clone(), b.id.clone());
        let mut all = vec![a, b];
        group_shared_causes(&mut all);
        assert!(
            all[0]
                .description
                .starts_with(&format!("A. SHARES A CAUSE with {idb} on 'cap:x'"))
        );
        assert!(
            all[1]
                .description
                .starts_with(&format!("B. SHARES A CAUSE with {ida} on 'cap:x'"))
        );
    }
}
