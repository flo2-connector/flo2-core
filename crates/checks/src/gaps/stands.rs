//! What still stands, said once for every report and check (the owner's word of 2026-12-23: what an accepted decision
//! has withdrawn no longer counts, in every report and check alike; interface 10, section 8; detailed design 7, "What a
//! link covers"). Three questions are answered here and nowhere else: whether a check passes and stands, whether a
//! function is built by a file that stands, and which of the requirements one was split into stand. Whether a
//! requirement is wanted at all is [`Stands::is_withdrawn`], and [`super::delivery`] asks it before anything else.
//!
//! reflow2 0.105.0 counts a withdrawn check as passing and a withdrawn file as built in every report but
//! `understated_statuses`, and a requirement split into others waits on a withdrawn piece.
//!
//! What withdraws a record is `kinds`' one definition, an OBSOLETES link from an accepted decision. It is asked of the
//! set `views` keeps where that is handed in, and read from the record's own links where it is not: in a batch, and in a
//! reading held to a few stored items. It is asked last, of what would otherwise count.
//!
//! Drawn from reflow2 0.105.0's `verify.rs` (`has_passing_verification`, `capability_verification`), `detect.rs`
//! (`capability_is_realized`, `realized_via_component`) and `graph.rs` (`decomposed_children`).

use std::sync::LazyLock;

use super::common::{into, out_of, text};
use crate::check::ChecksError;
use graph::{Reader, Record};
use schema::names;
use views::{Kept, Withdrawn};

/// What withdraws a record, `kinds`' definition, made once.
static WITHDRAWN: LazyLock<Withdrawn> =
    LazyLock::new(|| kinds::common::definitions::view_definitions().withdrawn);

/// Records of one kind joined to a record, told apart, each list in order of id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Apart {
    /// Those that stand.
    pub stand: Vec<String>,
    /// Those an accepted decision has withdrawn.
    pub withdrawn: Vec<String>,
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

    /// Whether an accepted decision has withdrawn the record.
    pub(crate) fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(match self.kept {
            Some(kept) => kept.is_withdrawn(id)?,
            None => WITHDRAWN.is_withdrawn_in(self.view, id)?,
        })
    }

    /// The records a link of the type runs from into `id`, told apart.
    pub(crate) fn far_ends(&self, id: &str, link_type: &str) -> Result<Apart, ChecksError> {
        let mut apart = Apart::default();
        for l in into(self.view, id, link_type)? {
            match self.is_withdrawn(&l.from)? {
                true => apart.withdrawn.push(l.from),
                false => apart.stand.push(l.from),
            }
        }
        apart.stand.sort();
        apart.withdrawn.sort();
        Ok(apart)
    }

    /// The requirements this one was split into (reflow2's `decomposed_children`), those that stand and those that do
    /// not: a withdrawn piece is not needed for the whole.
    pub(crate) fn pieces(&self, requirement: &str) -> Result<Apart, ChecksError> {
        self.far_ends(requirement, names::link::DECOMPOSES)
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

    /// The check, when it passes and stands; one that passes and was withdrawn is put in `withdrawn`.
    fn passes(
        &self,
        check: &str,
        withdrawn: &mut Vec<String>,
    ) -> Result<Option<Record>, ChecksError> {
        let record = self.view.record(names::record::VERIFICATION, check)?;
        let Some(record) = record.filter(|v| text(&v.properties, "status") == Some("passing"))
        else {
            return Ok(None);
        };
        if self.is_withdrawn(check)? {
            withdrawn.push(check.to_string());
            return Ok(None);
        }
        Ok(Some(record))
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

    /// Whether a check that passes and stands verifies the capability, or a component it is allocated to (reflow2's
    /// `capability_verification` reading other than `Unchecked`).
    pub(crate) fn is_checked_somewhere(&self, capability: &str) -> Result<bool, ChecksError> {
        self.is_checked_somewhere_but_for(capability, &mut Vec::new())
    }

    /// [`Self::is_checked_somewhere`]; when it is not, the checks that pass and were withdrawn are in `withdrawn`.
    pub(crate) fn is_checked_somewhere_but_for(
        &self,
        capability: &str,
        withdrawn: &mut Vec<String>,
    ) -> Result<bool, ChecksError> {
        if self.is_checked_but_for(capability, withdrawn)? {
            return Ok(true);
        }
        for part in out_of(self.view, capability, names::link::ALLOCATED_TO)? {
            if self.is_checked_but_for(&part.to, withdrawn)? {
                return Ok(true);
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

    /// Whether the capability is built: a file that stands realizes it, or a component it is allocated to (reflow2's
    /// `capability_is_realized`).
    pub(crate) fn is_built(&self, capability: &str) -> Result<bool, ChecksError> {
        self.is_built_but_for(capability, &mut Vec::new())
    }

    /// [`Self::is_built`]; when it is not, the files that were withdrawn are in `withdrawn`.
    pub(crate) fn is_built_but_for(
        &self,
        capability: &str,
        withdrawn: &mut Vec<String>,
    ) -> Result<bool, ChecksError> {
        if self.has_a_file_but_for(capability, withdrawn)? {
            return Ok(true);
        }
        for part in out_of(self.view, capability, names::link::ALLOCATED_TO)? {
            if self.has_a_file_but_for(&part.to, withdrawn)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// What a finding's evidence adds to "none", where something is there and was withdrawn: nothing when nothing was, so a
/// design with nothing withdrawn reads as it did.
pub(crate) fn that_stands(withdrawn: usize) -> String {
    match withdrawn {
        0 => String::new(),
        n => format!(" that stands ({n} that an accepted decision withdrew)"),
    }
}
