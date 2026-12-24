//! Two components that may be one thing: they share at least two capabilities and at least four in five of all the
//! capabilities either carries, and no DUPLICATES link joins them yet.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_possible_duplicates`), with its words and severities.

use schema::names;
use std::collections::{BTreeMap, BTreeSet};

use super::common::{into, name_of, ordered_pair, out_of};
use super::stands::Stands;
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};

/// The fewest capabilities two components must share.
const MIN_SHARED: usize = 2;
/// The least share of all their capabilities they must have in common.
const MIN_JACCARD: f64 = 0.8;

/// The possible-duplicates check.
#[derive(Debug)]
pub(crate) struct PossibleDuplicates;

impl Check for PossibleDuplicates {
    fn name(&self) -> &'static str {
        "possible_duplicates"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[FindingName::PossibleDuplicate]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        let pop = reading.shared.population(view, views)?;
        if pop.components < 2 {
            return Ok(Ran::Findings(Vec::new()));
        }
        let stands = Stands::of(view, Some(views));
        let mut by_component: BTreeMap<String, (String, BTreeSet<String>)> = BTreeMap::new();
        for cmp in live_records(view, views, names::record::COMPONENT)? {
            let caps: BTreeSet<String> = stands
                .far_ends(&cmp.id, names::link::ALLOCATED_TO)?
                .stand
                .into_iter()
                .collect();
            by_component.insert(cmp.id.clone(), (name_of(&cmp), caps));
        }
        let mut already_known: BTreeSet<(String, String)> = BTreeSet::new();
        for id in by_component.keys() {
            for l in out_of(view, id, names::link::DUPLICATES)?
                .into_iter()
                .chain(into(view, id, names::link::DUPLICATES)?)
            {
                already_known.insert(ordered_pair(&l.from, &l.to));
            }
        }
        let components: Vec<(&String, &(String, BTreeSet<String>))> = by_component.iter().collect();
        let mut found = Vec::new();
        for (i, (a_id, (a_name, a_caps))) in components.iter().enumerate() {
            for (b_id, (b_name, b_caps)) in components.iter().skip(i + 1) {
                let shared = a_caps.intersection(b_caps).count();
                if shared < MIN_SHARED {
                    continue;
                }
                let union = a_caps.union(b_caps).count();
                let jaccard = shared as f64 / union as f64;
                if jaccard < MIN_JACCARD {
                    continue;
                }
                let pair = ordered_pair(a_id, b_id);
                if already_known.contains(&pair) {
                    continue;
                }
                let (keep, other) = pair;
                let identical = a_caps == b_caps;
                found.push(Finding::new(
                    FindingName::PossibleDuplicate,
                    Scope::Component,
                    if identical { 0.70 } else { 0.58 },
                    format!("“{a_name}” and “{b_name}” may be the same thing"),
                    format!(
                        "“{a_name}” and “{b_name}” carry {} the same capabilities — are these two implementations of one thing, or genuinely separate?",
                        if identical { "exactly" } else { "nearly" }
                    ),
                    vec![keep.clone(), other.clone()],
                    2,
                    format!(
                        "Components '{keep}' and '{other}' share {shared} of {union} allocated capabilities (Jaccard {jaccard:.2}); no DUPLICATES edge joins them."
                    ),
                ));
            }
        }
        Ok(Ran::Findings(found))
    }
}
