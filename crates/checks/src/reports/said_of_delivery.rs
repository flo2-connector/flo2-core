//! What the design does not say of how much is delivered: the requirements that would read delivered if what satisfies
//! them were all of it, and nobody has said so; the ones covered in part; and the passing checks a delivered
//! requirement rests on that say what they did not show (the owner's word of 2026-12-23; interface 6, section 3;
//! interface 10, section 11, "The reports of what is delivered: the reply field `delivery_standing`"; detailed design
//! 7, "What a link covers").
//!
//! Beside them stand the functions of which it is asked whether they are built: marked `planned`, with nothing of their own to
//! show, while a part they are allocated to is built and checked (the owner's word of 2026-12-28; `gaps/planned.rs`).
//!
//! And beside them the requirements that are handed to a part and to no function: which function of that part meets it?
//! (The owner's accepted requirement of 2026-12-26.)
//!
//! It is no check and raises no finding, and reflow2 0.105.0 has none of it. How a requirement stands is
//! [`Deliveries::standing`](crate::gaps::deliveries::Deliveries::standing)'s alone, so a requirement listed here is one that every report reads as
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
use crate::far;
use crate::gaps::common::{is_parked, priority_bump, text};
use crate::gaps::deliveries::Deliveries;
use crate::gaps::delivery::{Gone, SPLIT_DEPTH, Said, ShowsLess, Standing, Waiting, together_id};
use crate::gaps::planned::{parts_not_counted, still_planned_id, whether_built};
use crate::run::Until;
use crate::shared::is_a_statement;
use crate::shown::name_as_shown;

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

/// A requirement that reads as it does for something an accepted decision has withdrawn, or for a piece marked
/// `dropped`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawn {
    /// The requirement.
    pub requirement: String,
    /// Its name as an item is shown.
    pub name: Option<String>,
    /// Whether the name was cut.
    pub name_cut: bool,
    /// The functions built and checked for it that were withdrawn, in order of id.
    pub functions: Vec<String>,
    /// The passing checks that were withdrawn, of a function that stands.
    pub checks: Vec<String>,
    /// The files that were withdrawn, of a function that stands.
    pub files: Vec<String>,
    /// The components that were withdrawn, by which a function that stands was built or checked.
    pub parts: Vec<String>,
    /// The requirements it was split into that were withdrawn.
    pub pieces: Vec<String>,
    /// The requirements it was split into that are marked `dropped`.
    pub dropped_pieces: Vec<String>,
}

impl Withdrawn {
    fn of(record: &Record, gone: Gone) -> Self {
        let (name, name_cut) = name_as_shown(record);
        Self {
            requirement: record.id.clone(),
            name,
            name_cut,
            functions: gone.functions,
            checks: gone.checks,
            files: gone.files,
            parts: gone.parts,
            pieces: gone.pieces,
            dropped_pieces: gone.dropped_pieces,
        }
    }

    /// Whether the requirement or one of what no longer counts lies in `region`.
    fn touches(&self, region: &BTreeSet<String>) -> bool {
        [
            &self.functions,
            &self.checks,
            &self.files,
            &self.parts,
            &self.pieces,
            &self.dropped_pieces,
        ]
        .into_iter()
        .flatten()
        .chain([&self.requirement])
        .any(|id| region.contains(id))
    }
}

/// A function of which it is asked whether it is built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    /// The function.
    pub function: String,
    /// Its name as an item is shown.
    pub name: Option<String>,
    /// Whether the name was cut.
    pub name_cut: bool,
    /// The parts it is allocated to that are built or checked, in order of id.
    pub parts: BTreeSet<String>,
    /// The requirements it satisfies that are wanted, in order of id.
    pub requirements: Vec<String>,
    /// The id that records "it is still planned".
    pub still_planned_id: String,
}

/// A part a requirement is handed to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct APart {
    /// The component.
    pub id: String,
    /// The functions allocated to it that stand, in order of id: among them may be the one that meets the requirement.
    pub functions: Vec<String>,
}

/// A requirement that is handed to a part, or to several, and to no function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandedToAPart {
    /// The requirement.
    pub requirement: String,
    /// Its name as an item is shown.
    pub name: Option<String>,
    /// Whether the name was cut.
    pub name_cut: bool,
    /// The parts, in order of id.
    pub parts: Vec<APart>,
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
    /// The requirements, not delivered, deferred nor parked, that rested on something withdrawn: a built and
    /// checked function, the check, the file or the part that made a function so, or every requirement it was split
    /// into, withdrawn or dropped. In the same order.
    pub withdrawn: Vec<Withdrawn>,
    /// The requirements that read delivered by the pieces that stand, and would not if the withdrawn and the
    /// dropped ones were still needed. In the same order.
    pub delivered_without: Vec<Withdrawn>,
    /// The functions of which it is asked whether they are built, in order of id.
    pub whether_built: Vec<Planned>,
    /// The requirements handed to a part and to no function, of which it is asked which function meets them: not one that
    /// is met, deferred, parked or split, nor one a part is said to cover in full. In the same order as `not_said`.
    pub which_function: Vec<HandedToAPart>,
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
        let gone = |rows: &[Withdrawn]| -> Vec<Withdrawn> {
            rows.iter()
                .filter(|row| row.touches(region))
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
            withdrawn: gone(&self.withdrawn),
            delivered_without: gone(&self.delivered_without),
            whether_built: self
                .whether_built
                .iter()
                .filter(|row| {
                    region.contains(&row.function)
                        || !row.parts.is_disjoint(region)
                        || row.requirements.iter().any(|r| region.contains(r))
                })
                .cloned()
                .collect(),
            which_function: self
                .which_function
                .iter()
                .filter(|row| {
                    region.contains(&row.requirement)
                        || row.parts.iter().any(|part| {
                            region.contains(&part.id)
                                || part.functions.iter().any(|f| region.contains(f))
                        })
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
    deliveries: Deliveries<'a>,
    seen: BTreeSet<String>,
    /// The requirements of which what was withdrawn was looked for.
    looked_at: BTreeSet<String>,
    withdrawn: BTreeMap<Order, Withdrawn>,
    delivered_without: BTreeMap<Order, Withdrawn>,
    not_said: BTreeMap<Order, Asked>,
    in_part: BTreeMap<Order, Asked>,
    less: BTreeMap<ShowsLess, BTreeSet<String>>,
    /// By the function.
    whether_built: BTreeMap<String, Planned>,
    which_function: BTreeMap<Order, HandedToAPart>,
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
        let standing = self.deliveries.standing(id)?;
        // One that was withdrawn or dropped is not to be delivered, and nothing is asked or counted of it.
        if matches!(standing, Standing::NotWanted(_)) {
            return Ok(());
        }
        let said = self.deliveries.said_by_its_links(id)?;
        self.found.links_saying_nothing += said.nothing.len();
        for function in &said.nothing {
            if !self.deliveries.built_and_checked(function)? {
                self.found.links_from_functions_not_done += 1;
            }
        }
        if !matches!(standing, Standing::Delivered(_)) {
            self.which_function(record, &said)?;
        }
        match standing {
            Standing::Delivered(by) => {
                let gone = self.deliveries.delivered_without(id, &by)?;
                if !gone.is_empty() {
                    self.delivered_without
                        .insert(order_of(record), Withdrawn::of(record, gone));
                }
                for less in self.deliveries.rests_on(id, &by)? {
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
            Standing::Not => self.withdrawn(record, SPLIT_DEPTH)?,
            Standing::NotWanted(_) => {}
        }
        Ok(())
    }

    /// Where all that stands behind a requirement is a part, or several: which function of it does the work. A part that
    /// is said to cover it in full is the answer that no function is to be named, as for a weight or a size.
    fn which_function(&mut self, record: &Record, said: &Said) -> Result<(), ChecksError> {
        let id = record.id.as_str();
        let status = text(&record.properties, "status");
        if !said.all.is_empty()
            || said.by_any().next().is_none()
            || matches!(status, Some("met" | "deferred"))
            || is_a_statement(&record.properties)
        {
            return Ok(());
        }
        let stands = self.deliveries.stands();
        let mut ids: Vec<&String> = said.by_any().collect();
        ids.sort();
        let mut parts = Vec::with_capacity(ids.len());
        for part in ids {
            if self.view.record(names::record::COMPONENT, part)?.is_none() {
                return Ok(());
            }
            parts.push(part);
        }
        if is_parked(self.view, id)?
            || self.deliveries.is_concluded(id)?
            || !self.deliveries.pieces(id)?.stand.is_empty()
        {
            return Ok(());
        }
        let parts = parts
            .into_iter()
            .map(|part| {
                let functions = stands.far_ends(part, names::link::ALLOCATED_TO)?.stand;
                Ok(APart {
                    id: part.clone(),
                    functions,
                })
            })
            .collect::<Result<_, ChecksError>>()?;
        let (name, name_cut) = name_as_shown(record);
        let row = HandedToAPart {
            requirement: record.id.clone(),
            name,
            name_cut,
            parts,
        };
        self.which_function.insert(order_of(record), row);
        Ok(())
    }

    /// Where a requirement does not read delivered, what it, or what it was split into, rested on and a decision
    /// withdrew, or the pieces that were dropped. One that is deferred or parked by a ruling waits for nothing now, and
    /// nothing is said of it; one that is withdrawn or dropped itself has been left out by how it stands, which is read
    /// before this is asked.
    fn withdrawn(&mut self, record: &Record, depth: usize) -> Result<(), ChecksError> {
        if depth == 0
            || self.looked_at.contains(&record.id)
            || text(&record.properties, "status") == Some("deferred")
            || is_parked(self.view, &record.id)?
        {
            return Ok(());
        }
        self.looked_at.insert(record.id.clone());
        let gone = self.deliveries.gone_from(&record.id)?;
        if !gone.is_empty() {
            self.withdrawn
                .insert(order_of(record), Withdrawn::of(record, gone));
        }
        for piece in self.deliveries.pieces_it_rests_on(&record.id)?.stand {
            if let Some(piece) = self.view.record(names::record::REQUIREMENT, &piece)?
                && self.deliveries.standing(&piece.id)? == Standing::Not
            {
                self.withdrawn(&piece, depth - 1)?;
            }
        }
        Ok(())
    }

    /// Read one function: whether it is to be asked if it is built.
    fn function(&mut self, record: &Record) -> Result<(), ChecksError> {
        let stands = self.deliveries.stands();
        let Some((parts, still_planned_id)) = whether_built(stands, &record.id)? else {
            return Ok(());
        };
        let (name, name_cut) = name_as_shown(record);
        let satisfies = stands.near_ends(&record.id, names::link::SATISFIES)?;
        self.whether_built.insert(
            record.id.clone(),
            Planned {
                function: record.id.clone(),
                name,
                name_cut,
                parts,
                requirements: satisfies.stand,
                still_planned_id,
            },
        );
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
                built_and_checked: self.deliveries.built_and_checked(id)?,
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
        found.withdrawn = self.withdrawn.into_values().collect();
        found.delivered_without = self.delivered_without.into_values().collect();
        found.whether_built = self.whether_built.into_values().collect();
        found.which_function = self.which_function.into_values().collect();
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

/// What is not said of the delivery of the whole design: every requirement, read as `graph_report`'s delivery line
/// reads it. Stopped when `until` is past, since a part of the answer would read as the whole. A whole answer is
/// kept with the view, so the reports asked of one commit work it out once between them.
pub fn in_the_design(
    view: &dyn Reader,
    kept: &dyn Kept,
    until: Until,
) -> Result<Arc<SaidOfDelivery>, ChecksError> {
    if let Some(found) = far::kept::<SaidOfDelivery>(view, kept, KEPT) {
        return Ok(found);
    }
    let mut gathering = gathering(view, kept);
    for record in view.records_of_type(names::record::REQUIREMENT)? {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        gathering.read(&record?)?;
    }
    for record in view.records_of_type(names::record::CAPABILITY)? {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        gathering.function(&record?)?;
    }
    let found = Arc::new(gathering.done());
    far::keep(view, kept, KEPT, Arc::clone(&found));
    Ok(found)
}

/// What is not said of the delivery of these records, those of them that are requirements or functions, read as
/// `arrival_delta` reads what is scheduled. With a requirement, the functions behind it are asked about.
pub fn of_these<'a>(
    view: &dyn Reader,
    kept: &dyn Kept,
    ids: impl IntoIterator<Item = &'a str>,
) -> Result<SaidOfDelivery, ChecksError> {
    let mut gathering = gathering(view, kept);
    for id in ids {
        if let Some(record) = view.record(names::record::REQUIREMENT, id)? {
            gathering.read(&record)?;
            if gathering.deliveries.not_wanted(id)?.is_some() {
                continue;
            }
            for function in gathering.deliveries.to_ask_whether_built(id)? {
                if let Some(function) = view.record(names::record::CAPABILITY, &function)? {
                    gathering.function(&function)?;
                }
            }
        } else if let Some(record) = view.record(names::record::CAPABILITY, id)? {
            gathering.function(&record)?;
        }
    }
    Ok(gathering.done())
}

fn gathering<'a>(view: &'a dyn Reader, kept: &'a dyn Kept) -> Gathering<'a> {
    Gathering {
        view,
        deliveries: Deliveries::of(view, Some(kept)),
        seen: BTreeSet::new(),
        looked_at: BTreeSet::new(),
        withdrawn: BTreeMap::new(),
        delivered_without: BTreeMap::new(),
        not_said: BTreeMap::new(),
        in_part: BTreeMap::new(),
        less: BTreeMap::new(),
        whether_built: BTreeMap::new(),
        which_function: BTreeMap::new(),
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
    let deliveries = Deliveries::of(view, None);
    let given = crate::finding::acknowledgement_id(gap_id);
    for id in affected {
        if view.record(names::record::REQUIREMENT, id)?.is_none() {
            continue;
        }
        let said = deliveries.said_by_its_links(id)?;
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

/// Whether an acknowledgement under `gap_id`, about the records `affected`, is the answer "it is still planned", and of which
/// function: one of `affected` whose parts make that id as the design now stands.
pub fn still_planned_answer(
    view: &dyn Reader,
    gap_id: &str,
    affected: &[String],
) -> Result<Option<String>, ChecksError> {
    let stands = crate::gaps::stands::Stands::of(view, None);
    let given = crate::finding::acknowledgement_id(gap_id);
    for id in affected {
        let parts = parts_not_counted(stands, id)?;
        if !parts.is_empty()
            && crate::finding::acknowledgement_id(&still_planned_id(id, &parts)) == given
        {
            return Ok(Some(id.clone()));
        }
    }
    Ok(None)
}
