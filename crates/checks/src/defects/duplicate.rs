//! Two records a person said cover the same ground (DUPLICATES with `basis: asserted`), that are not recorded as
//! equivalent. A suspected duplicate is the gap checks' question, not a defect. The pair is given in the order a
//! merge would keep them, the one to keep first, by the first of five signals that separates them; when none does,
//! in id order, which is not a ranking.
//!
//! Drawn from reflow2 0.105.0's `heal.rs` (`all_defects`, its duplicate rule; `rank_merge_survivor`,
//! `survivor_reading`, `provenance_rank`, `is_withdrawn_status`, `settled_rank`, `priority_rank`), with its words.
//! Only the order of the pair is carried: the merge it recommends belongs to the repair, which no kept tool does.

use schema::names;
use std::collections::BTreeMap;

use graph::{Reader, Value};

use super::common::{links_from_held, record_in, status};
use super::{Category, Defect, DefectCheck, Severity};
use crate::check::{ChecksError, Reading};
use crate::gaps::common::{equivalent_pairs, ordered_pair, text};
use crate::gaps::stands::Stands;

/// The duplicate check.
#[derive(Debug)]
pub struct Duplicate;

impl DefectCheck for Duplicate {
    fn name(&self) -> &'static str {
        "duplicate"
    }

    fn category(&self) -> Category {
        Category::Duplicate
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Vec<Defect>, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let index = reading.shared.index(view)?;
        let equivalent = equivalent_pairs(view)?;
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for e in links_from_held(view, index, names::link::DUPLICATES)? {
            if text(&e.properties, "basis") != Some("asserted") {
                continue;
            }
            if equivalent.contains(&ordered_pair(&e.from, &e.to)) {
                continue;
            }
            // One of the two that nobody wants any more covers no ground, and nothing is left to merge.
            if stands.not_wanted(&e.from)?.is_some() || stands.not_wanted(&e.to)?.is_some() {
                continue;
            }
            let (first, second) = merge_order(view, index, &e.from, &e.to)?;
            let because = match e.properties.get("confidence") {
                Some(Value::Float(c)) => format!(" (asserted; name similarity {:.0}%)", c * 100.0),
                Some(Value::Int(c)) => {
                    format!(" (asserted; name similarity {:.0}%)", *c as f64 * 100.0)
                }
                _ => " (asserted)".to_string(),
            };
            found.push(Defect::new(
                Category::Duplicate,
                Severity::Warning,
                format!("'{}' and '{}' cover the same ground{because}", e.from, e.to),
                Some("merge"),
                None,
                vec![first, second],
            ));
        }
        Ok(found)
    }
}

/// What the order of a merge reads of one of the pair.
struct SurvivorReading {
    id: String,
    provenance_rank: u8,
    withdrawn: bool,
    priority_rank: Option<u8>,
    settled_rank: Option<u8>,
    connections: usize,
}

/// The pair in the order a merge would keep them: by provenance, then standing, then priority, then status, then
/// connections, the first that separates them; when none does, in id order (reflow2's `rank_merge_survivor`, its
/// order alone).
fn merge_order(
    view: &dyn Reader,
    index: &BTreeMap<String, String>,
    a: &str,
    b: &str,
) -> Result<(String, String), ChecksError> {
    let read_a = survivor_reading(view, index, a, b)?;
    let read_b = survivor_reading(view, index, b, a)?;
    let rungs: [Option<bool>; 5] = [
        differs(read_a.provenance_rank, read_b.provenance_rank, |x, y| x < y),
        differs(read_a.withdrawn, read_b.withdrawn, |x, y| !*x && *y),
        both(read_a.priority_rank, read_b.priority_rank)
            .and_then(|(x, y)| differs(x, y, |x, y| x > y)),
        both(read_a.settled_rank, read_b.settled_rank)
            .and_then(|(x, y)| differs(x, y, |x, y| x > y)),
        differs(read_a.connections, read_b.connections, |x, y| x > y),
    ];
    let (keep, other) = match rungs.iter().find_map(|v| *v) {
        Some(true) => (read_a, read_b),
        Some(false) => (read_b, read_a),
        None if a <= b => (read_a, read_b),
        None => (read_b, read_a),
    };
    Ok((keep.id, other.id))
}

fn survivor_reading(
    view: &dyn Reader,
    index: &BTreeMap<String, String>,
    id: &str,
    other: &str,
) -> Result<SurvivorReading, ChecksError> {
    let stored = record_in(view, index, id)?;
    let prop = |k: &str| {
        stored
            .as_ref()
            .and_then(|n| text(&n.properties, k))
            .map(str::to_string)
    };
    let mut connections = 0;
    for l in view.links_out(id, None)? {
        let l = l?;
        if l.link_type != names::link::DUPLICATES && l.to != other {
            connections += 1;
        }
    }
    for l in view.links_in(id, None)? {
        let l = l?;
        if l.link_type != names::link::DUPLICATES && l.from != other {
            connections += 1;
        }
    }
    let st = stored.as_ref().and_then(status).map(str::to_string);
    Ok(SurvivorReading {
        id: id.to_string(),
        provenance_rank: provenance_rank(prop("provenance").as_deref()),
        withdrawn: st.as_deref().is_some_and(is_withdrawn_status),
        priority_rank: prop("priority").as_deref().and_then(priority_rank),
        settled_rank: st.as_deref().and_then(settled_rank),
        connections,
    })
}

fn differs<T: PartialEq>(x: T, y: T, a_wins: impl Fn(&T, &T) -> bool) -> Option<bool> {
    (x != y).then(|| a_wins(&x, &y))
}

fn both<T>(x: Option<T>, y: Option<T>) -> Option<(T, T)> {
    x.zip(y)
}

/// Authored first; an unknown word never outranks a known one.
fn provenance_rank(provenance: Option<&str>) -> u8 {
    match provenance {
        Some("authored") => 0,
        None => 1,
        Some("planned") => 2,
        Some("imported") => 3,
        Some("reconciled") => 4,
        Some("inferred") => 5,
        Some("healed") => 6,
        Some(_) => u8::MAX,
    }
}

fn is_withdrawn_status(status: &str) -> bool {
    matches!(
        status,
        "superseded"
            | "rejected"
            | "dropped"
            | "retired"
            | "withdrawn"
            | "rolled_back"
            | "archived"
    )
}

/// Withdrawn 0, open 1, settled 2.
fn settled_rank(status: &str) -> Option<u8> {
    if is_withdrawn_status(status) {
        return Some(0);
    }
    Some(match status {
        "accepted" | "met" | "realized" | "verified" | "built" | "deployed" | "confirmed"
        | "answered" | "integrated" | "passing" | "active" | "arrived" => 2,
        _ => 1,
    })
}

fn priority_rank(priority: &str) -> Option<u8> {
    match priority {
        "low" => Some(0),
        "medium" => Some(1),
        "high" => Some(2),
        "critical" => Some(3),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ranks_order_as_reflow2s_do() {
        assert!(provenance_rank(Some("authored")) < provenance_rank(None));
        assert!(provenance_rank(None) < provenance_rank(Some("inferred")));
        assert_eq!(provenance_rank(Some("made-up")), u8::MAX);
        assert_eq!(settled_rank("superseded"), Some(0));
        assert_eq!(settled_rank("proposed"), Some(1));
        assert_eq!(settled_rank("verified"), Some(2));
        assert_eq!(priority_rank("urgent"), None);
        assert_eq!(differs(1, 1, |x, y| x < y), None);
        assert_eq!(differs(1, 2, |x, y| x < y), Some(true));
    }
}
