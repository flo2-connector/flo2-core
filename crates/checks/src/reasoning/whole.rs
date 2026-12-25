//! What no link of a record says, so that the whole design is read for it, once for a commit: which steps name a record
//! as their rule, which decisions rule on a result, and which links name a claim that argues for them. What is worked out
//! of every step is kept beside them: the steps, what each conclusion comes to, where
//! the reasoning is not as stated, and the debt.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`inference_walk_full`, its `ruled`), `inference_ruling.rs` (`rulings`)
//! and `reason_to_exist.rs` (`argued_edge_types`, `edges_argued_by`). What differs: reflow2 reads each of them again for
//! every change, and reads what every argued link's claim comes to on the way, which a change does not need. And what an
//! accepted decision has withdrawn names nothing, rules on nothing and is argued for by nothing.

use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

use schema::names::{link, record};

use super::debt::ReasoningDebt;
use super::ground_up::Steps;
use super::links::Reasoning;
use super::not_as_stated::NotAsStated;
use super::objections::concedes;
use super::owed::Conclusions;
use super::says::{trimmed, withdrawn_at_surface};
use crate::check::ChecksError;

/// The property of a link that names the claim that argues for it.
const ARGUED_BY: &str = "argued_by";

/// What has been read of the whole design, each part when it was first asked for.
#[derive(Debug, Default)]
pub(super) struct Whole {
    /// The steps whose rule each record states, in order of id.
    rules: OnceLock<HashMap<String, Vec<String>>>,
    rulings: OnceLock<Vec<(String, String)>>,
    argued: OnceLock<HashMap<String, Vec<ArguedLink>>>,
    /// Every step that stands.
    pub(super) steps: OnceLock<Steps>,
    /// The premises that the design they were copied from has withdrawn.
    withdrawn_at_their_source: OnceLock<BTreeSet<String>>,
    /// Where the reasoning is not as it says it is.
    pub(super) not_as_stated: OnceLock<NotAsStated>,
    /// What was read of each claim that a step concludes.
    pub(super) conclusions: OnceLock<Conclusions>,
    /// What the reasoning owes; none for a design with no step that stands.
    pub(super) debt: OnceLock<Option<ReasoningDebt>>,
}

/// A link that names a claim that argues for it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct ArguedLink {
    pub(super) link_type: String,
    pub(super) from: String,
    pub(super) to: String,
}

impl Reasoning<'_> {
    /// The steps whose rule the record states.
    pub(super) fn steps_ruled_by(&self, id: &str) -> Result<&[String], ChecksError> {
        let rules = match self.known.whole.rules.get() {
            Some(rules) => rules,
            None => {
                let rules = self.read_rules()?;
                self.known.whole.rules.get_or_init(|| rules)
            }
        };
        Ok(rules.get(id).map_or(&[], Vec::as_slice))
    }

    fn read_rules(&self) -> Result<HashMap<String, Vec<String>>, ChecksError> {
        let mut rules: HashMap<String, Vec<String>> = HashMap::new();
        if !self.has_steps {
            return Ok(rules);
        }
        for step in self.view.records_of_type(record::INFERENCE)? {
            let step = step?;
            if let Some(rule) = trimmed(&step.properties, "rule_node")
                && !self.is_withdrawn(&step.id)?
            {
                rules
                    .entry(rule.to_string())
                    .or_default()
                    .push(step.id.clone());
            }
        }
        Ok(rules)
    }

    /// Every decision that concedes a result, in force or not, with the result, in order.
    pub(super) fn rulings(&self) -> Result<&[(String, String)], ChecksError> {
        if let Some(rulings) = self.known.whole.rulings.get() {
            return Ok(rulings);
        }
        let mut rulings = BTreeSet::new();
        for l in self.view.links_of_type(link::CONTRADICTS)? {
            let l = l?;
            if concedes(&l)
                && self.get(record::DECISION, &l.from)?.is_some()
                && self.is_result(&l.to)?
                && !self.is_withdrawn(&l.from)?
                && !self.is_withdrawn(&l.to)?
            {
                rulings.insert((l.from, l.to));
            }
        }
        let rulings = rulings.into_iter().collect();
        Ok(self.known.whole.rulings.get_or_init(|| rulings))
    }

    /// The premises that the design they were copied from has withdrawn and this one still counts.
    pub(super) fn withdrawn_at_their_source(&self) -> Result<&BTreeSet<String>, ChecksError> {
        if let Some(mirrors) = self.known.whole.withdrawn_at_their_source.get() {
            return Ok(mirrors);
        }
        let mut mirrors = BTreeSet::new();
        for premise in self.steps()?.premises() {
            let withdrawn_there = self
                .held(premise)?
                .is_some_and(|r| withdrawn_at_surface(&r.properties).is_some());
            if withdrawn_there && !self.counts_nowhere(premise)? {
                mirrors.insert(premise.clone());
            }
        }
        let kept = &self.known.whole.withdrawn_at_their_source;
        Ok(kept.get_or_init(|| mirrors))
    }

    /// The links the claim argues for, by their type and their ends.
    pub(super) fn links_argued_by(&self, claim: &str) -> Result<&[ArguedLink], ChecksError> {
        let argued = match self.known.whole.argued.get() {
            Some(argued) => argued,
            None => {
                let argued = self.read_argued_links()?;
                self.known.whole.argued.get_or_init(|| argued)
            }
        };
        Ok(argued.get(claim).map_or(&[], Vec::as_slice))
    }

    fn read_argued_links(&self) -> Result<HashMap<String, Vec<ArguedLink>>, ChecksError> {
        let mut argued: HashMap<String, Vec<ArguedLink>> = HashMap::new();
        let schema = schema::the_schema();
        for link_type in schema.link_types() {
            let declares = schema
                .link_type(link_type)
                .is_some_and(|t| t.properties.contains_key(ARGUED_BY));
            if !declares {
                continue;
            }
            for l in self.view.links_of_type(link_type)? {
                let l = l?;
                let Some(claim) = trimmed(&l.properties, ARGUED_BY) else {
                    continue;
                };
                if self.counts_nowhere(&l.from)? || self.counts_nowhere(&l.to)? {
                    continue;
                }
                let links = argued.entry(claim.to_string()).or_default();
                links.push(ArguedLink {
                    link_type: l.link_type,
                    from: l.from,
                    to: l.to,
                });
            }
        }
        argued.values_mut().for_each(|links| links.sort());
        Ok(argued)
    }
}
