//! What still stands, said once for every report and check (the owner's word of 2026-12-23: what an accepted decision
//! has withdrawn no longer counts, in every report and check alike; interface 10, section 8; detailed design 7, "What a
//! link covers"). Four questions are answered here and nowhere else: whether a check passes and stands, whether a
//! function is built by a file that stands, which of the requirements one was split into stand, and whether a
//! requirement is wanted at all ([`Stands::not_wanted`]), which [`super::delivery`] asks before anything else.
//!
//! A requirement is wanted by nobody when an accepted decision has withdrawn it, and when its status reads
//! `dropped`: since the same day, on the owner's word too, the second reads as the first in every report and check.
//! Only where one says why are the two told apart, each by its own word ([`NotWanted`]). Only a requirement has
//! that status, and marking it back to another brings it back.
//!
//! reflow2 0.105.0 counts a withdrawn check as passing and a withdrawn file as built in every report but
//! `understated_statuses`, and a requirement split into others waits on a withdrawn piece.
//!
//! What withdraws a record is `kinds`' one definition, an OBSOLETES link from an accepted decision. It is asked of
//! the set `views` keeps where that is handed in, and read from the record's own links where it is not: in a batch,
//! and in a reading held to a few stored items. It is asked last, of what would otherwise count. Which requirements
//! are dropped is asked of the index once and kept beside that set, and asked of the one requirement where nothing
//! is kept.
//!
//! A function marked `planned` with no file and no passing check of its own is not built or checked by what hangs on
//! the parts it is allocated to (the owner's word of 2026-12-28; [`Stands::says_planned_and_shows_nothing`]). reflow2 counts
//! it. The readings that also say what was withdrawn (`..._but_for`) leave that to their caller.
//!
//! Drawn from reflow2 0.105.0's `verify.rs` (`has_passing_verification`, `capability_verification`), `detect.rs`
//! (`capability_is_realized`, `realized_via_component`) and `graph.rs` (`decomposed_children`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, LazyLock};

use super::common::{into, out_of, text};
use super::understated_statuses::still_planned;
use crate::check::ChecksError;
use crate::reads;
use graph::{ById, Properties, Reader, Record, Value};
use kinds::verification::reconciled::failed_when_it_last_ran;
use schema::names;
use views::{Kept, Withdrawn};

/// What withdraws a record, `kinds`' definition, made once.
static WITHDRAWN: LazyLock<Withdrawn> =
    LazyLock::new(kinds::common::definitions::withdrawn_definition);

/// The status of a requirement that is wanted by nobody.
const DROPPED: &str = "dropped";

/// The name the ids of the dropped requirements are kept under with their view.
const KEPT: &str = "checks: the requirements marked dropped";

/// Whether a requirement that holds these properties is marked `dropped`.
pub(crate) fn is_dropped(requirement: &Properties) -> bool {
    text(requirement, "status") == Some(DROPPED)
}

/// Why a requirement is wanted by nobody. One that is both reads as withdrawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotWanted {
    /// An accepted decision has withdrawn it.
    Withdrawn,
    /// Its status reads `dropped`.
    Dropped,
}

/// Records of one kind joined to a record, told apart, each list in order of id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Apart {
    /// Those that stand.
    pub stand: Vec<String>,
    /// Those an accepted decision has withdrawn.
    pub withdrawn: Vec<String>,
    /// Those marked `dropped` and not withdrawn: requirements only.
    pub dropped: Vec<String>,
}

impl Apart {
    /// Put one where it belongs.
    fn put(&mut self, id: String, not_wanted: Option<NotWanted>) {
        match not_wanted {
            None => self.stand.push(id),
            Some(NotWanted::Withdrawn) => self.withdrawn.push(id),
            Some(NotWanted::Dropped) => self.dropped.push(id),
        }
    }

    fn sorted(mut self) -> Self {
        for list in [&mut self.stand, &mut self.withdrawn, &mut self.dropped] {
            list.sort();
        }
        self
    }
}

/// The one reading of what stands.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Stands<'a> {
    view: &'a dyn Reader,
    kept: Option<&'a dyn Kept>,
}

impl<'a> Stands<'a> {
    /// The reading of `view`, with the results kept with it where the caller has them.
    pub(crate) fn of(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Self {
        Self { view, kept }
    }

    /// The view it reads.
    pub(crate) fn view(&self) -> &'a dyn Reader {
        self.view
    }

    /// Whether an accepted decision has withdrawn the record.
    pub(crate) fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(match self.kept {
            Some(kept) => kept.is_withdrawn(id)?,
            None => reads::is_withdrawn(self.view, &WITHDRAWN, id)?,
        })
    }

    /// Whether the requirement `id` is marked `dropped`; an id no requirement holds is not.
    pub(crate) fn is_dropped(&self, id: &str) -> Result<bool, ChecksError> {
        if self.kept.is_some() {
            return Ok(self.dropped()?.contains(id));
        }
        let dropped = Value::String(DROPPED.to_string());
        Ok(self
            .view
            .holds_value(names::record::REQUIREMENT, id, "status", &dropped)?)
    }

    /// Why the requirement `id` is wanted by nobody; none while it is wanted. Of a record of another type it says
    /// whether that was withdrawn.
    pub(crate) fn not_wanted(&self, id: &str) -> Result<Option<NotWanted>, ChecksError> {
        Ok(if self.is_withdrawn(id)? {
            Some(NotWanted::Withdrawn)
        } else if self.is_dropped(id)? {
            Some(NotWanted::Dropped)
        } else {
            None
        })
    }

    /// The decision `id`, when its status reads `status` and no accepted decision has withdrawn it: what governs,
    /// parks, answers or settles anything is a decision that stands.
    pub(crate) fn decision_reading(
        &self,
        id: &str,
        status: &str,
    ) -> Result<Option<Record>, ChecksError> {
        let decision = self.view.record(names::record::DECISION, id)?;
        let Some(decision) = decision.filter(|d| text(&d.properties, "status") == Some(status))
        else {
            return Ok(None);
        };
        Ok((!self.is_withdrawn(id)?).then_some(decision))
    }

    /// Of the records a link of the type runs to from `id`, those that are wanted and those that are not.
    pub(crate) fn near_ends(&self, id: &str, link_type: &str) -> Result<Apart, ChecksError> {
        let mut apart = Apart::default();
        for l in out_of(self.view, id, link_type)? {
            let not_wanted = self.not_wanted(&l.to)?;
            apart.put(l.to, not_wanted);
        }
        Ok(apart.sorted())
    }

    /// How many records of each of the types are wanted by nobody: those an accepted decision has withdrawn and the
    /// requirements marked `dropped`. It reads the withdrawing links and never a type through.
    pub(crate) fn how_many_not_wanted(
        &self,
        types: &[&'static str],
    ) -> Result<BTreeMap<&'static str, u64>, ChecksError> {
        let mut ids = BTreeSet::new();
        for l in self.view.links_of_type(&WITHDRAWN.link_type)? {
            ids.insert(l?.to);
        }
        let mut n = BTreeMap::new();
        for id in &ids {
            if !self.is_withdrawn(id)? {
                continue;
            }
            let held = match self.view.record_by_id(id)? {
                ById::Absent => continue,
                ById::One(record) => vec![record.record_type],
                ById::Several(types) => types,
            };
            for t in types.iter().filter(|t| held.iter().any(|h| h == *t)) {
                *n.entry(*t).or_default() += 1;
            }
        }
        if types.contains(&names::record::REQUIREMENT) {
            for id in self.dropped()?.iter() {
                if !self.is_withdrawn(id)? {
                    *n.entry(names::record::REQUIREMENT).or_default() += 1;
                }
            }
        }
        Ok(n)
    }

    /// The ids of the requirements marked `dropped`, asked of the index, and once where a view keeps results.
    fn dropped(&self) -> Result<Arc<BTreeSet<String>>, ChecksError> {
        if let Some(all) = self
            .kept
            .and_then(|kept| views::kept::<BTreeSet<String>>(kept, KEPT))
        {
            return Ok(all);
        }
        let dropped = Value::String(DROPPED.to_string());
        let mut all = BTreeSet::new();
        for requirement in
            self.view
                .records_by_property(names::record::REQUIREMENT, "status", &dropped)?
        {
            all.insert(requirement?.id);
        }
        let all = Arc::new(all);
        Ok(match self.kept {
            Some(kept) => views::keep(kept, KEPT, all),
            None => all,
        })
    }

    /// The records a link of the type runs from into `id`, told apart.
    pub(crate) fn far_ends(&self, id: &str, link_type: &str) -> Result<Apart, ChecksError> {
        let mut apart = Apart::default();
        for l in into(self.view, id, link_type)? {
            let withdrawn = self.is_withdrawn(&l.from)?;
            apart.put(l.from, withdrawn.then_some(NotWanted::Withdrawn));
        }
        Ok(apart.sorted())
    }

    /// The requirements this one was split into (reflow2's `decomposed_children`), those that stand and those that do
    /// not: a piece that is withdrawn or dropped is not needed for the whole.
    pub(crate) fn pieces(&self, requirement: &str) -> Result<Apart, ChecksError> {
        self.pieces_by(requirement, |piece| self.not_wanted(piece))
    }

    /// [`Self::pieces`], by a caller that keeps what [`Self::not_wanted`] has answered it.
    pub(crate) fn pieces_by(
        &self,
        requirement: &str,
        not_wanted: impl Fn(&str) -> Result<Option<NotWanted>, ChecksError>,
    ) -> Result<Apart, ChecksError> {
        let mut apart = Apart::default();
        for l in into(self.view, requirement, names::link::DECOMPOSES)? {
            let not_wanted = not_wanted(&l.from)?;
            apart.put(l.from, not_wanted);
        }
        Ok(apart.sorted())
    }

    /// Every check that verifies the record, passes and stands, in the order of their links; the ones that pass and were
    /// withdrawn are put in `withdrawn`.
    pub(crate) fn passing_checks(
        &self,
        id: &str,
        withdrawn: &mut Vec<String>,
    ) -> Result<Vec<Record>, ChecksError> {
        let mut passing = Vec::new();
        for l in into(self.view, id, names::link::VERIFIES)? {
            if let Some(check) = self.passes(&l.from, withdrawn)? {
                passing.push(check);
            }
        }
        Ok(passing)
    }

    /// The check, when it passes and stands; one that passes and was withdrawn is put in `withdrawn`. One whose last run failed
    /// passes for nothing, whatever its status says, until a run passes (the owner's word of 2026-12-31).
    fn passes(
        &self,
        check: &str,
        withdrawn: &mut Vec<String>,
    ) -> Result<Option<Record>, ChecksError> {
        let record = self.view.record(names::record::VERIFICATION, check)?;
        let Some(record) = record.filter(|v| says_it_passes(&v.properties)) else {
            return Ok(None);
        };
        if self.is_withdrawn(check)? {
            withdrawn.push(check.to_string());
            return Ok(None);
        }
        Ok(Some(record))
    }

    /// In words, the checks of the record, or of a part it is allocated to, that say they pass and failed when they last ran;
    /// empty when there is none. It is put after the words of a finding that says no passing check verifies the record.
    pub(crate) fn failed_since(&self, id: &str) -> Result<String, ChecksError> {
        let mut of = vec![id.to_string()];
        of.extend(self.near_ends(id, names::link::ALLOCATED_TO)?.stand);
        let mut said = BTreeSet::new();
        for id in of {
            for l in into(self.view, &id, names::link::VERIFIES)? {
                let Some(check) = self.view.record(names::record::VERIFICATION, &l.from)? else {
                    continue;
                };
                if text(&check.properties, "status") == Some("passing")
                    && failed_when_it_last_ran(&check.properties)
                    && !self.is_withdrawn(&check.id)?
                {
                    let on = text(&check.properties, "last_failed_run_at")
                        .map_or(String::new(), |day| format!(", on {day}"));
                    said.insert(format!(
                        " '{}' says passing and failed when it last ran{on}.",
                        check.id
                    ));
                }
            }
        }
        Ok(said.into_iter().collect())
    }

    /// Whether a check that passes and stands verifies the record itself (reflow2's `has_passing_verification`).
    pub(crate) fn is_checked(&self, id: &str) -> Result<bool, ChecksError> {
        self.is_checked_but_for(id, &mut Vec::new())
    }

    /// [`Self::is_checked`]; when it is not, the checks that pass and were withdrawn are in `withdrawn`.
    pub(crate) fn is_checked_but_for(
        &self,
        id: &str,
        withdrawn: &mut Vec<String>,
    ) -> Result<bool, ChecksError> {
        for l in into(self.view, id, names::link::VERIFIES)? {
            if self.passes(&l.from, withdrawn)?.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether a check that passes and stands verifies the capability, or a component that stands and it is allocated
    /// to (reflow2's `capability_verification` reading other than `Unchecked`). The component's check does not count for
    /// one that says it is planned and shows nothing of its own.
    pub(crate) fn is_checked_somewhere(&self, capability: &str) -> Result<bool, ChecksError> {
        Ok(
            self.is_checked_somewhere_but_for(capability, &mut Vec::new(), &mut Vec::new())?
                && !self.says_planned_and_shows_nothing(capability)?,
        )
    }

    /// Whether the record is a function marked `planned`, or with no status, which reads so, and neither a file nor a
    /// passing check of its own stands. Whether it is built is then not known: what its parts show is not of it, and
    /// `planned` is also what a function says when nobody has said. So it is not counted, and it is asked about
    /// ([`super::planned::whether_built`]).
    pub(crate) fn says_planned_and_shows_nothing(&self, id: &str) -> Result<bool, ChecksError> {
        let function = self.view.record(names::record::CAPABILITY, id)?;
        Ok(function.as_ref().is_some_and(still_planned)
            && !self.has_a_file_but_for(id, &mut Vec::new())?
            && !self.is_checked(id)?)
    }

    /// The parts that stand, the capability is allocated to and a file that stands realizes, and those a passing check
    /// covers, each in order of id.
    pub(crate) fn built_and_checked_parts(
        &self,
        capability: &str,
    ) -> Result<(BTreeSet<String>, BTreeSet<String>), ChecksError> {
        let (mut built, mut checked) = (BTreeSet::new(), BTreeSet::new());
        for part in self.near_ends(capability, names::link::ALLOCATED_TO)?.stand {
            if self.has_a_file_but_for(&part, &mut Vec::new())? {
                built.insert(part.clone());
            }
            if self.is_checked(&part)? {
                checked.insert(part);
            }
        }
        Ok((built, checked))
    }

    /// [`Self::is_checked_somewhere`]; when it is not, the checks that pass and were withdrawn are in `withdrawn`, and
    /// the components that such a check covers and that were withdrawn themselves are in `parts`.
    pub(crate) fn is_checked_somewhere_but_for(
        &self,
        capability: &str,
        withdrawn: &mut Vec<String>,
        parts: &mut Vec<String>,
    ) -> Result<bool, ChecksError> {
        if self.is_checked_but_for(capability, withdrawn)? {
            return Ok(true);
        }
        for part in out_of(self.view, capability, names::link::ALLOCATED_TO)? {
            if self.is_checked_but_for(&part.to, withdrawn)? {
                if !self.is_withdrawn(&part.to)? {
                    return Ok(true);
                }
                parts.push(part.to);
            }
        }
        Ok(false)
    }

    /// Whether a file that stands realizes the record itself.
    fn has_a_file_but_for(
        &self,
        id: &str,
        withdrawn: &mut Vec<String>,
    ) -> Result<bool, ChecksError> {
        for l in into(self.view, id, names::link::REALIZES)? {
            if !self.is_withdrawn(&l.from)? {
                return Ok(true);
            }
            withdrawn.push(l.from);
        }
        Ok(false)
    }

    /// Whether the capability is built: a file that stands realizes it, or a component that stands and it is allocated
    /// to (reflow2's `capability_is_realized`). The component's file does not count for one that says it is planned and
    /// shows nothing of its own.
    pub(crate) fn is_built(&self, capability: &str) -> Result<bool, ChecksError> {
        Ok(
            self.is_built_but_for(capability, &mut Vec::new(), &mut Vec::new())?
                && !self.says_planned_and_shows_nothing(capability)?,
        )
    }

    /// [`Self::is_built`]; when it is not, the files that were withdrawn are in `withdrawn`, and the components that a
    /// file realizes and that were withdrawn themselves are in `parts`.
    pub(crate) fn is_built_but_for(
        &self,
        capability: &str,
        withdrawn: &mut Vec<String>,
        parts: &mut Vec<String>,
    ) -> Result<bool, ChecksError> {
        if self.has_a_file_but_for(capability, withdrawn)? {
            return Ok(true);
        }
        for part in out_of(self.view, capability, names::link::ALLOCATED_TO)? {
            if self.has_a_file_but_for(&part.to, withdrawn)? {
                if !self.is_withdrawn(&part.to)? {
                    return Ok(true);
                }
                parts.push(part.to);
            }
        }
        Ok(false)
    }
}

/// Whether a check's record says it passes: its status does, and its last run did not fail since.
pub(crate) fn says_it_passes(check: &Properties) -> bool {
    text(check, "status") == Some("passing") && !failed_when_it_last_ran(check)
}

/// What a finding's evidence adds to "none", where something is there and was withdrawn: nothing when nothing was, so a
/// design with nothing withdrawn reads as it did.
pub(crate) fn that_stands(withdrawn: usize) -> String {
    match withdrawn {
        0 => String::new(),
        n => format!(" that stands ({n} that an accepted decision withdrew)"),
    }
}

/// [`that_stands`], where what is not wanted may be a requirement marked `dropped`, each said by its own word.
pub(crate) fn that_stands_of(ends: &Apart) -> String {
    match (ends.withdrawn.len(), ends.dropped.len()) {
        (withdrawn, 0) => that_stands(withdrawn),
        (0, dropped) => format!(" that stands ({dropped} marked dropped)"),
        (withdrawn, dropped) => format!(
            " that stands ({withdrawn} that an accepted decision withdrew, {dropped} marked dropped)"
        ),
    }
}
