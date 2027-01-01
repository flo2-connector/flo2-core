//! Whether each check looked (interface 6, rule 3): how many were asked and how many looked, and the ones that did not
//! look or cannot know, named under the reason they share. A report gives it beside its findings, so a short list is
//! never read as a quieter design where a check passed over what it would have judged.

use std::collections::BTreeMap;

use serde::Serialize;

/// Of the checks asked, which looked.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct WhetherLooked {
    /// How many were asked.
    pub checks: usize,
    /// How many looked, whatever they found.
    pub looked: usize,
    /// The ones that did not look, by name, under what they need that is not in the design.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub did_not_look: BTreeMap<String, Vec<String>>,
    /// The ones that cannot know, by name, under what the design does not say.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub cannot_know: BTreeMap<String, Vec<String>>,
}

impl WhetherLooked {
    /// How many neither looked nor say why here: the ones stopped, out of time or failed, which a report names in what
    /// was not computed.
    pub fn not_finished(&self) -> usize {
        let named = |of: &BTreeMap<String, Vec<String>>| of.values().map(Vec::len).sum::<usize>();
        self.checks
            .saturating_sub(self.looked + named(&self.did_not_look) + named(&self.cannot_know))
    }

    pub(crate) fn did_not_look(&mut self, check: &str, because: &str) {
        under(&mut self.did_not_look, check, because);
    }

    pub(crate) fn cannot_know(&mut self, check: &str, because: &str) {
        under(&mut self.cannot_know, check, because);
    }
}

fn under(reasons: &mut BTreeMap<String, Vec<String>>, check: &str, because: &str) {
    reasons
        .entry(because.to_string())
        .or_default()
        .push(check.to_string());
}
