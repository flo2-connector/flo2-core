//! What the design does not say of how much is delivered: the requirements that would read delivered if what satisfies
//! them were all of it, and nobody has said so; the ones covered in part; and the passing checks a delivered
//! requirement rests on that say what they did not show (the owner's word of 2026-12-23; interface 6, section 3;
//! interface 10, section 11, "The reports of what is delivered: the reply field `delivery_standing`"; detailed design
//! 7, "What a link covers").
//!
//! It is no check and raises no finding, and reflow2 0.105.0 has none of it. How a requirement stands is
//! [`standing`](crate::gaps::delivery::standing)'s alone, so a requirement listed here is one that every report reads as
//! not delivered, and a check listed here is one behind a requirement that every report reads as delivered.
//!
//! A requirement is a row once, however many functions satisfy it, since the question is asked once for each. One that
//! waits only on a requirement it was split into is no row: the question is about the piece, which is one, and the whole
//! is counted and named beside it. The same check behind many requirements is a row once, with the requirements.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use graph::{Reader, Record};
use schema::names;
use views::Kept;

use crate::ChecksError;
use crate::gaps::common::{priority_bump, text};
use crate::gaps::delivery::{
    ShowsLess, Standing, Waiting, built_and_checked, rests_on, said_by_its_links, standing,
    standing_but_for_withdrawn, together_id,
};
use crate::reports::increment::name_as_shown;
use crate::run::Until;

/// The name the whole design's reading is kept under with its view.
const KEPT: &str = "checks: what is not said of how much is delivered";

/// A function a requirement's question is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AFunction {
    /// The record that satisfies it.
    pub id: String,
    /// Its link says `partial`; otherwise it says nothing.
    pub says_partial: bool,
    /// It is built and a passing check covers it.
    pub built_and_checked: bool,
}

/// One requirement the question is asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// The requirement.
    pub requirement: String,
    /// Its name as an item is shown, and whether it was cut.
    pub name: Option<String>,
    /// Whether the name was cut.
    pub name_cut: bool,
    /// The functions whose link says nothing, or a part, in order of id.
    pub functions: Vec<AFunction>,
    /// The id that records "together they are all of it" ([`together_id`]).
    pub together_id: String,
}

/// A check that says what it did not show, and the delivered requirements that rest on it, in order of id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Less {
    /// The check.
    pub verification: String,
    /// What it did not show, whole.
    pub does_not_show: String,
    /// The requirements that read delivered on it.
    pub requirements: Vec<String>,
}

/// What is not said of how much is delivered, every count whole.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaidOfDelivery {
    /// The requirements that would read delivered if what says nothing were all of it: the ones not yet `met` first, then
    /// by priority, then by id.
    pub not_said: Vec<Asked>,
    /// The requirements that wait only on such a piece, in order of id.
    pub not_said_through_pieces: BTreeSet<String>,
    /// The requirements covered in part by what is built, in the same order.
    pub in_part: Vec<Asked>,
    /// The requirements that wait only on such a piece, in order of id.
    pub in_part_through_pieces: BTreeSet<String>,
    /// The checks behind delivered requirements that say what they did not show, in order of id.
    pub shows_less: Vec<Less>,
    /// How many SATISFIES links into the requirements read say nothing of how much they cover.
    pub links_saying_nothing: usize,
    /// How many of those come from a function that is not built and checked yet, so that the answer changes nothing now.
    pub links_from_functions_not_done: usize,
}

impl SaidOfDelivery {
    /// Whether everything read says how much it covers, nothing is covered in part, and no check behind what is
    /// delivered says it did not show something.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// What of it lies in `region`: a requirement is kept when it or one of the functions its question is about does,
    /// and a check when it or a requirement that rests on it does. The counts of links are the whole design's and are
    /// left out, being about no part of it.
    #[must_use]
    pub fn within(&self, region: &BTreeSet<String>) -> Self {
        let asked = |rows: &[Asked]| -> Vec<Asked> {
            rows.iter()
                .filter(|row| {
                    region.contains(&row.requirement)
                        || row.functions.iter().any(|f| region.contains(&f.id))
                })
                .cloned()
                .collect()
        };
        Self {
            not_said: asked(&self.not_said),
            not_said_through_pieces: &self.not_said_through_pieces & region,
            in_part: asked(&self.in_part),
            in_part_through_pieces: &self.in_part_through_pieces & region,
            shows_less: self
                .shows_less
                .iter()
                .filter(|less| {
                    region.contains(&less.verification)
                        || less.requirements.iter().any(|r| region.contains(r))
                })
                .cloned()
                .collect(),
            links_saying_nothing: 0,
            links_from_functions_not_done: 0,
        }
    }
}

/// How a requirement stands and what it is called, while they are gathered.
struct Gathering<'a> {
    view: &'a dyn Reader,
    kept: Option<&'a dyn Kept>,
    seen: BTreeSet<String>,
    not_said: BTreeMap<Order, Asked>,
    in_part: BTreeMap<Order, Asked>,
    less: BTreeMap<ShowsLess, BTreeSet<String>>,
    found: SaidOfDelivery,
}

/// Where a requirement comes among the rows: not yet `met`, then the higher priority, then its id.
type Order = (bool, i64, String);

fn order_of(record: &Record) -> Order {
    let priority = text(&record.properties, "priority").unwrap_or("medium");
    (
        text(&record.properties, "status") == Some("met"),
        // The bump is one of four numbers of hundredths, so nothing is lost.
        #[allow(clippy::cast_possible_truncation)]
        {
            -(priority_bump(priority) * 100.0).round() as i64
        },
        record.id.clone(),
    )
}

impl Gathering<'_> {
    /// Read one requirement, and what it was split into where it waits on that. A requirement is read once.
    fn read(&mut self, record: &Record) -> Result<(), ChecksError> {
        if !self.seen.insert(record.id.clone()) {
            return Ok(());
        }
        let id = record.id.as_str();
        let said = said_by_its_links(self.view, self.kept, id)?;
        self.found.links_saying_nothing += said.nothing.len();
        for function in &said.nothing {
            if !built_and_checked(self.view, function)? {
                self.found.links_from_functions_not_done += 1;
            }
        }
        let how = match self.kept {
            Some(kept) => standing_but_for_withdrawn(self.view, kept, id)?,
            None => standing(self.view, id)?,
        };
        match how {
            Standing::Delivered(by) => {
                for less in rests_on(self.view, &by)? {
                    self.less.entry(less).or_default().insert(id.to_string());
                }
            }
            Standing::NotSaid(waiting) if waiting.pieces.is_empty() => {
                let asked = self.asked(record, &waiting, &said.part)?;
                self.not_said.insert(order_of(record), asked);
            }
            Standing::NotSaid(waiting) => {
                self.found.not_said_through_pieces.insert(id.to_string());
                self.pieces(&waiting)?;
            }
            Standing::InPart(waiting) if waiting.pieces.is_empty() => {
                let asked = self.asked(record, &waiting, &said.part)?;
                self.in_part.insert(order_of(record), asked);
            }
            Standing::InPart(waiting) => {
                self.found.in_part_through_pieces.insert(id.to_string());
                self.pieces(&waiting)?;
            }
            Standing::Not => {}
        }
        Ok(())
    }

    fn pieces(&mut self, waiting: &Waiting) -> Result<(), ChecksError> {
        for piece in &waiting.pieces {
            if let Some(record) = self.view.record(names::record::REQUIREMENT, piece)? {
                self.read(&record)?;
            }
        }
        Ok(())
    }

    fn asked(
        &self,
        record: &Record,
        waiting: &Waiting,
        part: &[String],
    ) -> Result<Asked, ChecksError> {
        let mut functions = Vec::with_capacity(waiting.functions.len());
        for id in &waiting.functions {
            functions.push(AFunction {
                id: id.clone(),
                says_partial: part.contains(id),
                built_and_checked: built_and_checked(self.view, id)?,
            });
        }
        let (name, name_cut) = name_as_shown(record);
        Ok(Asked {
            requirement: record.id.clone(),
            name,
            name_cut,
            functions,
            together_id: together_id(&record.id, &waiting.functions),
        })
    }

    fn done(self) -> SaidOfDelivery {
        let mut found = self.found;
        found.not_said = self.not_said.into_values().collect();
        found.in_part = self.in_part.into_values().collect();
        found.shows_less = self
            .less
            .into_iter()
            .map(|(less, requirements)| Less {
                verification: less.verification,
                does_not_show: less.does_not_show,
                requirements: requirements.into_iter().collect(),
            })
            .collect();
        found
    }
}

/// What is not said of the delivery of the whole design: every requirement that is not dropped, read as `graph_report`'s
/// delivery line reads it. Stopped when `until` is past, since a part of the answer would read as the whole. A whole
/// answer is kept with the view, so the reports asked of one commit work it out once between them.
pub fn in_the_design(
    view: &dyn Reader,
    kept: &dyn Kept,
    until: Until,
) -> Result<Arc<SaidOfDelivery>, ChecksError> {
    if let Some(found) = views::kept::<SaidOfDelivery>(kept, KEPT) {
        return Ok(found);
    }
    let mut gathering = gathering(view, Some(kept));
    for record in view.records_of_type(names::record::REQUIREMENT)? {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        let record = record?;
        if text(&record.properties, "status") != Some("dropped") {
            gathering.read(&record)?;
        }
    }
    let found = Arc::new(gathering.done());
    views::keep(kept, KEPT, Arc::clone(&found));
    Ok(found)
}

/// What is not said of the delivery of these records, those of them that are requirements, read as `arrival_delta` reads
/// what is scheduled.
pub fn of_these<'a>(
    view: &dyn Reader,
    ids: impl IntoIterator<Item = &'a str>,
) -> Result<SaidOfDelivery, ChecksError> {
    let mut gathering = gathering(view, None);
    for id in ids {
        if let Some(record) = view.record(names::record::REQUIREMENT, id)? {
            gathering.read(&record)?;
        }
    }
    Ok(gathering.done())
}

fn gathering<'a>(view: &'a dyn Reader, kept: Option<&'a dyn Kept>) -> Gathering<'a> {
    Gathering {
        view,
        kept,
        seen: BTreeSet::new(),
        not_said: BTreeMap::new(),
        in_part: BTreeMap::new(),
        less: BTreeMap::new(),
        found: SaidOfDelivery::default(),
    }
}

/// Whether an acknowledgement under `gap_id`, about the records `affected`, is the answer "together they are all of
/// it", and of which requirement: one of `affected` whose functions that say nothing or a part make that id as the
/// design now stands. It reads the links into each requirement among `affected`.
pub fn together_answer(
    view: &dyn Reader,
    gap_id: &str,
    affected: &[String],
) -> Result<Option<(String, Vec<String>)>, ChecksError> {
    let given = crate::finding::acknowledgement_id(gap_id);
    for id in affected {
        if view.record(names::record::REQUIREMENT, id)?.is_none() {
            continue;
        }
        let said = said_by_its_links(view, None, id)?;
        let mut functions = said.part;
        functions.extend(said.nothing);
        functions.sort();
        functions.dedup();
        if !functions.is_empty()
            && crate::finding::acknowledgement_id(&together_id(id, &functions)) == given
        {
            return Ok(Some((id.clone(), functions)));
        }
    }
    Ok(None)
}
