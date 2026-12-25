//! What a claim holds under, line by line: the open assumptions, the unverified citations, the bridges and the
//! evidence each line of its support rests on.
//!
//! A claim with several lines holds under any one of them. Only the minimal lines are kept, the lightest first, and at
//! most [`LINES_CAP`] of them; a reading says when there were more. A step over several premises holds under what the
//! line chosen of each needs together.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`Condition`, `minimal_lines`, `cross_lines`, `k_of_n_lines`,
//! `LineConditions`, `lines_said`, `LINES_CAP`, `K_OF_N_COMBINATIONS_CAP`), with its answers and its words. Nothing
//! differs.

use std::collections::BTreeSet;

/// How many lines a reading keeps.
pub(super) const LINES_CAP: usize = 32;

/// How many combinations of `k` premises are read before every premise that holds is taken together instead.
const COMBINATIONS_CAP: u128 = 256;

/// What one line of support holds under.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Condition {
    /// The assumptions no step on the way discharges.
    pub assumes: BTreeSet<String>,
    /// The results cited from elsewhere that no pinned source documents.
    pub unverified: BTreeSet<String>,
    /// The statements that say a formal statement models a claim of another field.
    pub bridges: BTreeSet<String>,
    /// The statistical tests and the reports.
    pub evidential: BTreeSet<String>,
}

impl Condition {
    /// A line resting on one assumption.
    pub(super) fn assuming(id: &str) -> Self {
        Self {
            assumes: BTreeSet::from([id.to_string()]),
            ..Self::default()
        }
    }

    fn sets(&self) -> [&BTreeSet<String>; 4] {
        [
            &self.assumes,
            &self.unverified,
            &self.bridges,
            &self.evidential,
        ]
    }

    /// Both together.
    pub(super) fn and(mut self, other: &Condition) -> Condition {
        self.assumes.extend(other.assumes.iter().cloned());
        self.unverified.extend(other.unverified.iter().cloned());
        self.bridges.extend(other.bridges.iter().cloned());
        self.evidential.extend(other.evidential.iter().cloned());
        self
    }

    /// Whether it needs nothing at all.
    pub(super) fn is_outright(&self) -> bool {
        self.sets().iter().all(|set| set.is_empty())
    }

    /// Whether this line needs nothing the other does not.
    fn within(&self, other: &Condition) -> bool {
        self.sets()
            .iter()
            .zip(other.sets())
            .all(|(mine, theirs)| mine.is_subset(theirs))
    }

    /// What every line holds under: the scope an objection is judged against.
    pub(super) fn common(lines: &[Condition]) -> Condition {
        let Some((first, rest)) = lines.split_first() else {
            return Condition::default();
        };
        let mut common = first.clone();
        for line in rest {
            common.assumes.retain(|x| line.assumes.contains(x));
            common.unverified.retain(|x| line.unverified.contains(x));
            common.bridges.retain(|x| line.bridges.contains(x));
            common.evidential.retain(|x| line.evidential.contains(x));
        }
        common
    }

    /// Whether it holds under something other than evidence.
    pub(super) fn is_conditional(&self) -> bool {
        !(self.assumes.is_empty() && self.unverified.is_empty() && self.bridges.is_empty())
    }

    fn weight(&self) -> [usize; 4] {
        self.sets().map(BTreeSet::len)
    }
}

/// The minimal lines, lightest first: fewest assumptions, then unverified citations, bridges and evidence. The flag
/// says whether any was left out for the cap.
pub(super) fn minimal(mut lines: Vec<Condition>) -> (Vec<Condition>, bool) {
    lines.sort_by_key(Condition::weight);
    let mut kept: Vec<Condition> = Vec::new();
    for line in lines {
        if !kept.iter().any(|k| k.within(&line)) {
            kept.push(line);
        }
    }
    let capped = kept.len() > LINES_CAP;
    kept.truncate(LINES_CAP);
    if kept.is_empty() {
        kept.push(Condition::default());
    }
    (kept, capped)
}

/// Every way of taking one line of each part together.
pub(super) fn crossed(parts: &[&Vec<Condition>]) -> (Vec<Condition>, bool) {
    let mut so_far = vec![Condition::default()];
    let mut capped = false;
    for part in parts {
        let next = so_far
            .iter()
            .flat_map(|a| part.iter().map(|line| a.clone().and(line)))
            .collect();
        let (kept, more) = minimal(next);
        capped |= more;
        so_far = kept;
    }
    (so_far, capped)
}

/// The lines a `k_of_n` step holds on: those of any `k` of the premises that hold. Past [`COMBINATIONS_CAP`]
/// combinations every one of them is taken together, which is never a lighter line than the step has.
pub(super) fn k_of_n(holding: &[&Vec<Condition>], k: i64) -> (Vec<Condition>, bool) {
    let n = holding.len();
    let k = usize::try_from(k).unwrap_or(0).clamp(1, n.max(1));
    if n < k {
        return crossed(holding);
    }
    let mut count: u128 = 1;
    for i in 0..k {
        count = count * (n - i) as u128 / (i + 1) as u128;
        if count > COMBINATIONS_CAP {
            return (crossed(holding).0, true);
        }
    }
    let mut all = Vec::new();
    let mut capped = false;
    let mut pick: Vec<usize> = (0..k).collect();
    loop {
        let chosen: Vec<&Vec<Condition>> = pick.iter().map(|i| holding[*i]).collect();
        let (lines, more) = crossed(&chosen);
        capped |= more;
        all.extend(lines);
        // The next combination, in order.
        let Some(i) = (0..k).rev().find(|i| pick[*i] != n - k + i) else {
            break;
        };
        pick[i] += 1;
        for j in i + 1..k {
            pick[j] = pick[j - 1] + 1;
        }
    }
    let (lines, more) = minimal(all);
    (lines, capped || more)
}

/// One line of support as a reading serves it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub(crate) struct LineConditions {
    /// The open assumptions it rests on.
    pub assumes: Vec<String>,
    /// The unverified citations it rests on.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_unverified: Vec<String>,
    /// The bridges it rests on.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_bridges: Vec<String>,
    /// The evidence it rests on.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on_tests: Vec<String>,
}

impl LineConditions {
    pub(super) fn of(line: &Condition) -> Self {
        let [
            assumes,
            rests_on_unverified,
            rests_on_bridges,
            rests_on_tests,
        ] = line.sets().map(|set| set.iter().cloned().collect());
        Self {
            assumes,
            rests_on_unverified,
            rests_on_bridges,
            rests_on_tests,
        }
    }

    fn said(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.assumes.is_empty() {
            parts.push(format!("under {}", self.assumes.join(" and ")));
        }
        if !self.rests_on_unverified.is_empty() {
            parts.push(format!(
                "if the unverified citation(s) {} say what they are recalled to say",
                self.rests_on_unverified.join(", ")
            ));
        }
        if !self.rests_on_bridges.is_empty() {
            parts.push(format!(
                "if the bridge(s) {} model what they are taken to model",
                self.rests_on_bridges.join(", ")
            ));
        }
        if !self.rests_on_tests.is_empty() {
            parts.push(format!(
                "through the evidence {} (a statistical test or a report)",
                self.rests_on_tests.join(", ")
            ));
        }
        if parts.is_empty() {
            "outright".to_string()
        } else {
            parts.join(", ")
        }
    }
}

/// Several lines in words: "under con:a; or under con:b".
pub(super) fn lines_said(lines: &[Condition]) -> String {
    lines
        .iter()
        .map(|line| LineConditions::of(line).said())
        .collect::<Vec<_>>()
        .join("; or ")
}

/// The ids of a set in one list, as the texts name them.
pub(super) fn joined(ids: &BTreeSet<String>) -> String {
    ids.iter().cloned().collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn under(ids: &[&str]) -> Condition {
        Condition {
            assumes: ids.iter().map(|i| (*i).to_string()).collect(),
            ..Condition::default()
        }
    }

    #[test]
    fn a_line_that_needs_all_another_needs_and_more_goes_and_the_lightest_is_first() {
        let (lines, capped) = minimal(vec![under(&["a", "b"]), under(&["c", "d"]), under(&["a"])]);
        assert_eq!(lines, [under(&["a"]), under(&["c", "d"])]);
        assert!(!capped);
        assert_eq!(minimal(Vec::new()).0, [Condition::default()]);
    }

    #[test]
    fn more_lines_than_the_cap_are_said_to_be_capped() {
        let ids: Vec<String> = (0..LINES_CAP + 1).map(|i| format!("a{i}")).collect();
        let lines = ids.iter().map(|i| under(&[i])).collect();
        let (kept, capped) = minimal(lines);
        assert_eq!((kept.len(), capped), (LINES_CAP, true));
    }

    #[test]
    fn a_step_over_two_claims_holds_under_one_line_of_each() {
        let (a, b) = (vec![under(&["a"]), under(&["b"])], vec![under(&["a"])]);
        let (lines, _) = crossed(&[&a, &b]);
        assert_eq!(lines, [under(&["a"])], "the line that costs least");
    }

    #[test]
    fn k_of_n_takes_each_k_and_past_the_cap_takes_all_and_says_so() {
        let parts: Vec<Vec<Condition>> = ["a", "b", "c"].map(|i| vec![under(&[i])]).to_vec();
        let parts: Vec<&Vec<Condition>> = parts.iter().collect();
        let (lines, capped) = k_of_n(&parts, 2);
        assert_eq!(
            lines,
            [under(&["a", "b"]), under(&["a", "c"]), under(&["b", "c"])]
        );
        assert!(!capped);
        // 12 of which 6: 924 combinations.
        let many: Vec<Vec<Condition>> = (0..12)
            .map(|i| vec![under(&[&format!("a{i:02}")])])
            .collect();
        let many: Vec<&Vec<Condition>> = many.iter().collect();
        let (lines, capped) = k_of_n(&many, 6);
        assert_eq!((lines.len(), lines[0].assumes.len(), capped), (1, 12, true));
    }

    #[test]
    fn the_scope_is_what_every_line_holds_under() {
        assert_eq!(
            Condition::common(&[under(&["a", "b"]), under(&["b", "c"])]),
            under(&["b"])
        );
    }

    #[test]
    fn a_line_in_words() {
        let line = Condition {
            unverified: BTreeSet::from(["cit:x".to_string()]),
            ..under(&["a", "b"])
        };
        assert_eq!(
            lines_said(&[line, Condition::default()]),
            "under a and b, if the unverified citation(s) cit:x say what they are recalled to say; or outright"
        );
    }
}
