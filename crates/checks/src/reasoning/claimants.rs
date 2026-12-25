//! The named parties who claim something nobody here has established.
//!
//! A party claims a record by the record's own word (`claimed_by`), or by a statement or a step beneath it: the
//! claimant's argument. One carried only by what is lost claims it no more, and nor does the record's own party when
//! its argument is lost and nothing of it is left. An assumed premise is supposed and never relied on, so a claim on
//! one carries nothing.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`claimants_of`), with its answers. What differs is the second named
//! difference of this unit: a withdrawn statement carries no claim.

use std::collections::BTreeSet;

use schema::names::record;

use super::links::Reasoning;
use super::says;
use crate::check::ChecksError;

/// The records already known to have no party's word in them or beneath them, so that a chain nobody claims is walked
/// once and not once for each claim of it.
#[derive(Debug, Default)]
pub(super) struct Unclaimed(BTreeSet<String>);

/// Who was found beneath a record.
#[derive(Default)]
struct Found {
    /// On a line that nothing lost cuts.
    live: BTreeSet<String>,
    /// On a line something lost cuts.
    dropped: BTreeSet<String>,
}

impl Reasoning<'_> {
    fn party_of(&self, id: &str) -> Result<Option<String>, ChecksError> {
        Ok(self
            .held(id)?
            .and_then(|r| says::claimed_by(&r.properties).map(str::to_string)))
    }

    /// Who claims the record with these counted as lost, in order.
    pub(super) fn claimants(
        &self,
        id: &str,
        lost: &BTreeSet<String>,
        unclaimed: &mut Unclaimed,
    ) -> Result<Vec<String>, ChecksError> {
        let Found { mut live, dropped } = self.parties_beneath(id, lost, unclaimed)?;
        if !lost.contains(id)
            && let Some(own) = self.party_of(id)?
            && !dropped.contains(&own)
        {
            live.insert(own);
        }
        Ok(live.into_iter().collect())
    }

    fn parties_beneath(
        &self,
        id: &str,
        lost: &BTreeSet<String>,
        unclaimed: &mut Unclaimed,
    ) -> Result<Found, ChecksError> {
        let mut found = Found::default();
        let mut seen: BTreeSet<(String, bool)> = BTreeSet::new();
        let steps = self.concluding(id)?;
        let mut to_read: Vec<(String, bool)> = steps.into_iter().map(|s| (s, false)).collect();
        while let Some((id, cut)) = to_read.pop() {
            let cut = cut || lost.contains(&id);
            if unclaimed.0.contains(&id) || !seen.insert((id.clone(), cut)) {
                continue;
            }
            self.goes_on()?;
            if self.is_withdrawn(&id)? {
                continue;
            }
            if let Some(party) = self.party_of(&id)? {
                let parties = if cut {
                    &mut found.dropped
                } else {
                    &mut found.live
                };
                parties.insert(party);
            }
            if self.get(record::INFERENCE, &id)?.is_some() {
                let relied_on = self.premises(&id)?.into_iter().filter(|p| !p.assumed);
                to_read.extend(relied_on.map(|p| (p.id, cut)));
            } else {
                let steps = self.concluding(&id)?;
                to_read.extend(steps.into_iter().map(|s| (s, cut)));
            }
        }
        if found.live.is_empty() && found.dropped.is_empty() {
            unclaimed.0.extend(seen.into_iter().map(|(id, _)| id));
        }
        Ok(found)
    }
}
