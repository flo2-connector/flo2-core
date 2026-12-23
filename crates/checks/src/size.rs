//! Cutting a list of findings to the size a reply may spend (interface 6, rule 9): first no more than 8 affected ids
//! per finding; then the description, evidence and affected ids from every finding; then only the most severe. The
//! whole count and the count by name are never cut.
//!
//! Drawn from reflow2 0.105.0's `detect.rs`: `budget_gaps`, `GapRow`, `GapReport`, `ReplyBudget`, `ReplyDetail`,
//! `json_len`, `AFFECTED_CAP`, `DEFAULT_REPLY_BUDGET_CHARS`, `NARROW_WITH_SCOPE` and `NARROW_THE_SCOPE`, with their
//! words.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::finding::Finding;

/// The size a reply spends when the caller names none, in characters of JSON.
pub const DEFAULT_REPLY_BUDGET_CHARS: usize = 30_000;

/// How many of a finding's affected ids a reply lists; `affected_total` always says how many there are.
pub(crate) const AFFECTED_CAP: usize = 8;

/// What a reader who asked for the whole design should do to see what a cut reply left out. reflow2's sentence also
/// points to `design_regions` for the parts a design has; that tool is not kept, so the pointer is left out
/// (interface 10, rule 7 and section 8).
pub const NARROW_WITH_SCOPE: &str = "To read the reasoning behind one, narrow with `scope` (a \
     Component, Capability or Project id), or raise `budget_chars` if this client has the room.";

/// What a reader who already asked for one part should do.
pub(crate) const NARROW_THE_SCOPE: &str = "This answer is already scoped, so what gets more of it is a \
     smaller `depth`, a seed further down the containment spine, or a higher `budget_chars` if \
     this client has the room.";

/// How much of a reply's own content it had to leave out.
#[derive(Debug, Clone, Serialize)]
pub struct ReplyBudget {
    /// Which tier it settled on.
    pub detail: ReplyDetail,
    /// The size of the reply as built.
    pub chars: usize,
    /// The size it was built to fit.
    pub budget_chars: usize,
    /// How many findings it lists.
    pub listed: usize,
    /// How many there are.
    pub of: usize,
    /// Said in words whenever anything was left out; absent when nothing was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Which tier a cut reply settled on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyDetail {
    /// Nothing left out beyond the standing cap on affected ids.
    Full,
    /// The description, evidence and affected ids left out of every row.
    TitlesOnly,
}

/// One finding as a cut reply gives it: the finding, how many records it touches, and how many of their ids were
/// left out.
#[derive(Debug, Clone, Serialize)]
pub struct Row {
    /// The finding, its fields at the top level of the row.
    #[serde(flatten)]
    pub finding: Finding,
    /// How many records it touches, whether or not the list was cut.
    pub affected_total: usize,
    /// How many of their ids were left out; absent when none were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affected_withheld: Option<usize>,
}

impl Row {
    /// The finding with its affected ids capped, which every tier starts from.
    fn capped(mut finding: Finding) -> Self {
        let affected_total = finding.affected_ids.len();
        let affected_withheld = affected_total.checked_sub(AFFECTED_CAP).filter(|n| *n > 0);
        if affected_withheld.is_some() {
            finding.affected_ids.truncate(AFFECTED_CAP);
        }
        Self {
            finding,
            affected_total,
            affected_withheld,
        }
    }

    /// The same row with everything but its name left out.
    fn titles_only(mut self) -> Self {
        self.finding.description.clear();
        self.finding.evidence.clear();
        self.finding.affected_ids.clear();
        self.affected_withheld = (self.affected_total > 0).then_some(self.affected_total);
        self
    }
}

/// Every open finding, in as much detail as fits.
#[derive(Debug, Clone, Serialize)]
pub struct FindingList {
    /// How many there are, however many are listed.
    pub count: usize,
    /// How many of each name, over all of them.
    pub by_source: BTreeMap<String, usize>,
    /// What the reply left out to fit.
    pub budget: ReplyBudget,
    /// The rows listed.
    pub items: Vec<Row>,
}

/// The size of a part of a reply in characters of JSON; one that cannot be measured reads as too big.
pub fn json_len<T: Serialize + ?Sized>(v: &T) -> usize {
    serde_json::to_string(v)
        .map(|s| s.len())
        .unwrap_or(usize::MAX)
}

/// Fit `findings`, already in order, into `budget_chars`, leaving out the cheapest information first. `next_step`
/// ends the note: what this reader should do to see more.
pub fn cut_to_size(findings: Vec<Finding>, budget_chars: usize, next_step: &str) -> FindingList {
    let count = findings.len();
    let mut by_source = BTreeMap::new();
    for f in &findings {
        *by_source
            .entry(f.gap_source.as_str().to_string())
            .or_insert(0usize) += 1;
    }

    let rows: Vec<Row> = findings.into_iter().map(Row::capped).collect();

    let full_chars = json_len(&rows);
    if full_chars <= budget_chars {
        let withheld: usize = rows.iter().filter_map(|r| r.affected_withheld).sum();
        return FindingList {
            count,
            by_source,
            budget: ReplyBudget {
                detail: ReplyDetail::Full,
                chars: full_chars,
                budget_chars,
                listed: rows.len(),
                of: count,
                note: (withheld > 0).then(|| {
                    format!(
                        "Full detail. {withheld} affected-node id(s) across {n} gap(s) were not \
                         listed: a gap carries at most {AFFECTED_CAP} of them, and \
                         `affected_total` on each row says how many it really touches. Pass \
                         `budget_chars` higher to see the rest.",
                        n = rows
                            .iter()
                            .filter(|r| r.affected_withheld.is_some())
                            .count(),
                    )
                }),
            },
            items: rows,
        };
    }

    // The prose goes, from every row.
    let mut titles: Vec<Row> = rows.into_iter().map(Row::titles_only).collect();
    let mut chars = json_len(&titles);
    let mut dropped = 0usize;
    // Even the titles do not fit: the longest run from the most severe that does, found by halving. An empty list
    // still measures `[]`, so it is left alone.
    if chars > budget_chars && !titles.is_empty() {
        let (mut lo, mut hi) = (1usize, titles.len());
        while lo < hi {
            let mid = lo + (hi - lo).div_ceil(2);
            if json_len(&titles[..mid]) <= budget_chars {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        dropped = titles.len() - lo;
        titles.truncate(lo);
        chars = json_len(&titles);
    }

    let listed = titles.len();
    let note = if dropped > 0 {
        format!(
            "WITHHELD TO FIT, AND THE LIST ITSELF IS SHORT: {listed} of {count} open gap(s) are \
             listed here, highest severity first — {dropped} are NOT, and the full answer would \
             have been {full_chars} characters against a budget of {budget_chars}. `count` and \
             `by_source` above still cover every one of the {count}, so nothing is hidden from \
             the totals, only from the list. {next_step}"
        )
    } else {
        format!(
            "WITHHELD TO FIT: every one of the {count} open gap(s) is listed, but `description`, \
             `evidence` and `affected_ids` were withheld from all of them — in full this answer \
             is {full_chars} characters against a budget of {budget_chars}, which is the size at \
             which a client refuses the call and flo2-core never gets to say any of this. What is \
             here is complete as a LIST: every gap's id, kind, severity, title and \
             `affected_total`. {next_step}"
        )
    };

    FindingList {
        count,
        by_source,
        budget: ReplyBudget {
            detail: ReplyDetail::TitlesOnly,
            chars,
            budget_chars,
            listed,
            of: count,
            note: Some(note),
        },
        items: titles,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finding::{Finding, Scope};
    use crate::names::FindingName;

    fn finding(i: usize, affected: usize) -> Finding {
        Finding::new(
            FindingName::UnsatisfiedRequirement,
            Scope::Capability,
            1.0 - i as f64 / 100.0,
            format!("Finding {i}"),
            "Why it matters, at some length.",
            (0..affected).map(|a| format!("req:{i}-{a}")).collect(),
            2,
            "What was read.",
        )
    }

    #[test]
    fn a_finding_lists_eight_ids_at_most_and_says_how_many_it_touches() {
        let list = cut_to_size(
            vec![finding(0, 11)],
            DEFAULT_REPLY_BUDGET_CHARS,
            NARROW_WITH_SCOPE,
        );
        assert_eq!(list.budget.detail, ReplyDetail::Full);
        assert_eq!(list.items[0].finding.affected_ids.len(), 8);
        assert_eq!(list.items[0].affected_total, 11);
        assert_eq!(list.items[0].affected_withheld, Some(3));
        assert!(
            list.budget
                .note
                .unwrap()
                .starts_with("Full detail. 3 affected-node id(s) across 1 gap(s)")
        );
    }

    #[test]
    fn the_prose_goes_from_every_row_before_a_row_goes() {
        let all: Vec<Finding> = (0..10).map(|i| finding(i, 2)).collect();
        let full = json_len(&all.iter().cloned().map(Row::capped).collect::<Vec<_>>());
        let list = cut_to_size(all, full - 1, NARROW_WITH_SCOPE);
        assert_eq!(list.budget.detail, ReplyDetail::TitlesOnly);
        assert_eq!((list.count, list.budget.listed), (10, 10));
        assert!(list.items.iter().all(|r| r.finding.description.is_empty()
            && r.finding.affected_ids.is_empty()
            && r.affected_withheld == Some(2)));
    }

    #[test]
    fn when_even_titles_do_not_fit_the_most_severe_are_listed_and_the_counts_stay_whole() {
        let all: Vec<Finding> = (0..40).map(|i| finding(i, 1)).collect();
        let list = cut_to_size(all, 1_000, NARROW_THE_SCOPE);
        assert!(list.budget.listed < 40 && list.budget.listed > 0);
        assert_eq!(list.count, 40);
        assert_eq!(list.by_source["unsatisfied_requirement"], 40);
        assert!(list.budget.chars <= 1_000);
        assert_eq!(list.items[0].finding.title, "Finding 0");
        assert!(list.budget.note.unwrap().ends_with(NARROW_THE_SCOPE));
    }

    #[test]
    fn a_budget_too_small_for_anything_still_answers() {
        let list = cut_to_size(vec![finding(0, 1)], 0, NARROW_WITH_SCOPE);
        assert_eq!((list.count, list.budget.listed), (1, 1));
        let none = cut_to_size(Vec::new(), 0, NARROW_WITH_SCOPE);
        assert_eq!((none.count, none.budget.listed), (0, 0));
    }
}
