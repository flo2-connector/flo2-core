//! What the accepted requirements do not say: who asked for each, why, how it will be checked, and which need it leads up to
//! (interface 10, section 11, "`loop_status`: the reply field `not_said_of_requirements`"; detailed design 7).
//!
//! It is a count with a few named and never a refusal, and a requirement nobody has accepted is not read, so that a thought put
//! down in passing stays cheap (the owner's word, 2026-12-31). What stands beside a requirement counts as said: the decision it
//! came from is its reason, and a piece of another has its reason and its source in that one. A `business` requirement is a need,
//! and where a design states none it is asked once whether it has one. reflow2 0.105.0 has none of this.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Link, Reader, Record};
use kinds::common::owners_word::authored_roles;
use schema::names::{link, record};
use serde::Serialize;
use views::Kept;

use crate::check::ChecksError;
use crate::finding::{is_an_acknowledgement, needs_not_be_said_id, states_no_need_id};
use crate::gaps::common::{is_concluded, is_parked, name_of, text, under_open_deferral};
use crate::gaps::stands::Stands;
use crate::run::{Until, acknowledgement};
use crate::shared::{is_a_statement, live_records};

/// One thing a requirement can leave unsaid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unsaid {
    /// Who or what asked for it.
    Source,
    /// Why it exists.
    Reason,
    /// How anybody will know that it is met.
    Check,
    /// The need it leads up to.
    Need,
    /// What it came from, where it says that it came from something: the whole it is a piece of, or the decision that
    /// brought it about.
    Origin,
}

impl Unsaid {
    /// Each of them.
    pub const ALL: [Self; 5] = [
        Self::Source,
        Self::Reason,
        Self::Check,
        Self::Need,
        Self::Origin,
    ];

    /// Its name, as it is written in a reply.
    pub fn name(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Reason => "reason",
            Self::Check => "check",
            Self::Need => "need",
            Self::Origin => "origin",
        }
    }
}

/// What the design's requirements do not say.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotSaid {
    /// How many requirements were read.
    pub read: usize,
    /// Those that leave something unsaid: the weightier first, then the ones that leave most.
    pub requirements: Vec<Unexplained>,
    /// Where the design states no need: the id a person's answer is given under that it has none of its own.
    pub states_no_need: Option<String>,
}

/// One such requirement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unexplained {
    pub requirement: String,
    pub name: String,
    /// What it does not say, each with the id a person's answer is given under that it needs none.
    pub not_said: BTreeMap<Unsaid, String>,
}

/// What a person's answer was about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answered {
    /// That a requirement needs no more said of this.
    OfRequirement(String, Unsaid),
    /// That the design has no need of its own to state.
    StatesNoNeed,
}

/// What the accepted requirements of the design do not say. Stopped when `until` is past, since a part of the answer would read
/// as the whole.
pub fn not_said_of_requirements(
    view: &dyn Reader,
    kept: &dyn Kept,
    until: Until,
) -> Result<NotSaid, ChecksError> {
    let wanted = live_records(view, kept, record::REQUIREMENT)?;
    let mut read = Read {
        stands: Stands::of(view, Some(kept)),
        needs: wanted
            .iter()
            .filter(|r| is_a_need(r))
            .map(|r| r.id.clone())
            .collect(),
        checked: BTreeMap::new(),
    };
    let mut found = NotSaid::default();
    let mut weighed = Vec::new();
    for requirement in &wanted {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        if text(&requirement.properties, "status") != Some("accepted")
            || is_a_statement(&requirement.properties)
            || is_concluded(view, &requirement.id)?
        {
            continue;
        }
        found.read += 1;
        let not_said = read.not_said(requirement)?;
        if not_said.is_empty()
            || is_parked(view, &requirement.id)?
            || under_open_deferral(view, &requirement.id)?
        {
            continue;
        }
        let weight = match text(&requirement.properties, "priority") {
            Some("critical") => 0,
            Some("high") => 1,
            Some("low") => 3,
            _ => 2,
        };
        weighed.push((
            weight,
            Unexplained {
                requirement: requirement.id.clone(),
                name: name_of(requirement),
                not_said,
            },
        ));
    }
    weighed.sort_by(|(a_weighs, a), (b_weighs, b)| {
        a_weighs
            .cmp(b_weighs)
            .then(b.not_said.len().cmp(&a.not_said.len()))
            .then(a.requirement.cmp(&b.requirement))
    });
    found.requirements = weighed.into_iter().map(|(_, one)| one).collect();
    if found.read > 0
        && read.needs.is_empty()
        && acknowledgement(view, &states_no_need_id())?.is_none()
    {
        found.states_no_need = Some(states_no_need_id());
    }
    Ok(found)
}

/// What an answer given under `answer_under` is about, among the records it names; none when it is about none of this.
pub fn answered(answer_under: &str, named: &[String]) -> Option<Answered> {
    if answer_under == states_no_need_id() {
        return Some(Answered::StatesNoNeed);
    }
    named.iter().find_map(|id| {
        let mut each = Unsaid::ALL.into_iter();
        each.find(|what| needs_not_be_said_id(id, what.name()) == answer_under)
            .map(|what| Answered::OfRequirement(id.clone(), what))
    })
}

/// Whether a requirement is a need: the one it is all for, and not what is asked of the thing.
fn is_a_need(requirement: &Record) -> bool {
    text(&requirement.properties, "kind") == Some("business")
}

/// One reading of the design's requirements, with what more than one of them asks for.
struct Read<'a> {
    stands: Stands<'a>,
    needs: BTreeSet<String>,
    /// Whether a check is planned for what satisfies a requirement, by its id.
    checked: BTreeMap<String, bool>,
}

impl Read<'_> {
    fn not_said(&mut self, r: &Record) -> Result<BTreeMap<Unsaid, String>, ChecksError> {
        let said = |field: &str| text(&r.properties, field).is_some_and(|s| !s.trim().is_empty());
        let lineage = text(&r.properties, "lineage");
        let derived = lineage == Some("derived");
        let need = self.needs.contains(&r.id);
        let from: Vec<Link> = self.links_out(&r.id)?;
        let into: Vec<Link> = self.links_in(&r.id)?;
        let piece = from.iter().any(|l| l.link_type == link::DECOMPOSES);
        let mut decided = false;
        for l in from.iter().filter(|l| l.link_type == link::GOVERNED_BY) {
            // What a person said of a finding is kept as a decision too, and is no reason for the requirement.
            if !is_an_acknowledgement(&l.to)
                && self.stands.decision_reading(&l.to, "accepted")?.is_some()
            {
                decided = true;
                break;
            }
        }

        let mut unsaid = Vec::new();
        if !(said("source")
            || piece
            || (derived && decided)
            || from.iter().any(is_its_author)
            || into
                .iter()
                .any(|l| l.link_type == link::DOCUMENTS || l.link_type == link::YIELDED))
        {
            unsaid.push(Unsaid::Source);
        }
        // A need is what the others are for: nothing here is above it to give its reason.
        if !(need
            || said("rationale")
            || piece
            || decided
            || into.iter().any(|l| l.link_type == link::EVOLVES_INTO))
        {
            unsaid.push(Unsaid::Reason);
        }
        if !self.a_check_is_planned(&r.id, &into, &mut BTreeSet::new())? {
            unsaid.push(Unsaid::Check);
        }
        // A derived one was brought about by a decision and not asked for: that decision is what it leads up to.
        if !self.needs.is_empty() && !derived && !self.leads_up_to_a_need(&r.id)? {
            unsaid.push(Unsaid::Need);
        }
        // One somebody stated came from nothing here. The two others each name what they came from with a link.
        if (lineage == Some("decomposed") && !piece) || (derived && !decided) {
            unsaid.push(Unsaid::Origin);
        }

        let mut not_said = BTreeMap::new();
        for what in unsaid {
            let answer_under = needs_not_be_said_id(&r.id, what.name());
            if acknowledgement(self.stands.view(), &answer_under)?.is_none() {
                not_said.insert(what, answer_under);
            }
        }
        Ok(not_said)
    }

    /// The links out of a record to what stands.
    fn links_out(&self, id: &str) -> Result<Vec<Link>, ChecksError> {
        self.standing(self.stands.view().links_out(id, None)?, |l| &l.to)
    }

    /// The links into a record from what stands.
    fn links_in(&self, id: &str) -> Result<Vec<Link>, ChecksError> {
        self.standing(self.stands.view().links_in(id, None)?, |l| &l.from)
    }

    fn standing(
        &self,
        links: impl Iterator<Item = Result<Link, graph::GraphError>>,
        other: impl Fn(&Link) -> &String,
    ) -> Result<Vec<Link>, ChecksError> {
        let mut standing = Vec::new();
        for l in links {
            let l = l?;
            if self.stands.not_wanted(other(&l))?.is_none() {
                standing.push(l);
            }
        }
        Ok(standing)
    }

    /// Whether anybody has said how it will be known that a requirement is met: a check of it, of something that satisfies it,
    /// or of every piece of it. The check need not have run.
    fn a_check_is_planned(
        &mut self,
        id: &str,
        into: &[Link],
        seen: &mut BTreeSet<String>,
    ) -> Result<bool, ChecksError> {
        if self.has_a_check(into)? {
            return Ok(true);
        }
        for l in into.iter().filter(|l| l.link_type == link::SATISFIES) {
            if self.is_satisfied_by_what_has_a_check(&l.from)? {
                return Ok(true);
            }
        }
        seen.insert(id.to_string());
        let mut pieces = 0;
        for l in into.iter().filter(|l| l.link_type == link::DECOMPOSES) {
            if seen.contains(&l.from) {
                continue;
            }
            let its_own = self.links_in(&l.from)?;
            if !self.is_told_elsewhere(&l.from)?
                && !self.a_check_is_planned(&l.from, &its_own, seen)?
            {
                return Ok(false);
            }
            pieces += 1;
        }
        Ok(pieces > 0)
    }

    fn has_a_check(&self, into: &[Link]) -> Result<bool, ChecksError> {
        for l in into.iter().filter(|l| l.link_type == link::VERIFIES) {
            let check = self.stands.view().record(record::VERIFICATION, &l.from)?;
            if check.is_some_and(|c| text(&c.properties, "status") != Some("superseded")) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether a check is planned of what satisfies a requirement, or of a part it is given to.
    fn is_satisfied_by_what_has_a_check(&mut self, id: &str) -> Result<bool, ChecksError> {
        if let Some(known) = self.checked.get(id) {
            return Ok(*known);
        }
        let mut checked = self.has_a_check(&self.links_in(id)?)? || self.is_told_elsewhere(id)?;
        if !checked {
            for l in self.links_out(id)? {
                if l.link_type == link::ALLOCATED_TO && self.has_a_check(&self.links_in(&l.to)?)? {
                    checked = true;
                    break;
                }
            }
        }
        self.checked.insert(id.to_string(), checked);
        Ok(checked)
    }

    /// Whether a record stands here for one of another design: what is said of it is said there, and cannot be read here.
    fn is_told_elsewhere(&self, id: &str) -> Result<bool, ChecksError> {
        let here = self.stands.view().record(record::RESOURCE, id)?;
        Ok(here.is_some())
    }

    /// Whether the requirement is a need, or a piece of one at any depth.
    fn leads_up_to_a_need(&self, id: &str) -> Result<bool, ChecksError> {
        let mut seen = BTreeSet::new();
        let mut next = vec![id.to_string()];
        while let Some(id) = next.pop() {
            if self.needs.contains(&id) || self.is_told_elsewhere(&id)? {
                return Ok(true);
            }
            if seen.insert(id.clone()) {
                next.extend(self.stands.near_ends(&id, link::DECOMPOSES)?.stand);
            }
        }
        Ok(false)
    }
}

/// Whether a link names who the record is from.
fn is_its_author(l: &Link) -> bool {
    l.link_type == link::AUTHORED_BY
        && authored_roles(&l.properties)
            .iter()
            .any(|role| role == "author")
}
