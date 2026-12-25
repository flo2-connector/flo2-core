//! A change's spread carried from one design of a hub into the others (interface 8, section 3, "Asked of `hub` by
//! `callpath`"; detailed design 9, "Carrying a change's spread into other members", and choices H2 and H3).
//!
//! `propagate_from` walks one design. Through a hub's address the walk goes on into each other design of the hub that
//! keeps a **reference** to a record it reached: the record `xref:<design>:<record>` a link into another design is
//! drawn to. The walk there starts from those references, and goes on from there; each design is entered once. A pin
//! alone carries nothing on: what it says is in each radius's `continue_in`, as reflow2 has it.
//!
//! `callpath` carries it, since it holds the finder that gives open designs, and the walk of a design needs the
//! results kept for it; the tool's handler is handed what was found ([`Carried`]) and no way to another design. What
//! an open design is, is the finder's own type, so what is asked of one here is a trait, [`Walkable`], which `tools`
//! answers.
//!
//! One design is held at a time (choice H3). Each design's references are read once for a call and kept, so one that
//! refers only to a design the walk comes to later is not lost, and none is opened again to be asked the same
//! (choice H2). The walk has a clock whatever the call was aimed at: a design it did not come to in time is named.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service/far.rs` (`walk_on`, `reached`, `not_walked`,
//! `refusal_words`) and `crates/reflow2-core/src/far.rs` (`references_into`), in its words. The walk in each design
//! compares what its reasoning reads before the change and after, so what that rests on in other designs is read first
//! ([`crate::far`]).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use checks::ChecksError;
use checks::reports::propagate::{BlastRadius, IncrementsReached};
use graph::{Beside, StopSignal, View};
use kinds::common::design_reference::kept_references;
use serde_json::{Value, json};

use crate::clock::Clock;
use crate::far::{AnswersForOthers, FarEnds, Until};
use crate::finder::{Finder, Held, NotFound};
use crate::together::Its;

/// What a walk asks of an open design.
pub trait Walkable: AnswersForOthers {
    /// What a change to `seeds` reaches in it, to `max_depth` links, read through `view`.
    fn walk(&self, view: &View, seeds: &[String], max_depth: usize)
    -> Result<Reached, ChecksError>;
}

/// A walk of one design.
#[derive(Debug, Clone, PartialEq)]
pub struct Reached {
    /// What it reached.
    pub radius: BlastRadius,
    /// The open increments of the design that reaches; `None` when the design holds none.
    pub increments: Option<IncrementsReached>,
}

/// The walk of the design a call runs on, and what carrying it on found: what `propagate_from`'s handler is handed on
/// a hub, so it walks its design no second time however often its reply is made.
#[derive(Debug, Clone, PartialEq)]
pub struct Carried {
    /// The walk of the design itself.
    pub from: Reached,
    /// What it was carried into.
    pub across: Across,
}

impl Carried {
    /// A walk not carried on yet.
    pub fn starting(from: Reached) -> Self {
        Self {
            from,
            across: Across::default(),
        }
    }
}

/// What a change's spread came to in a hub's other designs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Across {
    /// Each design entered, or looked for and not read, in the order the walk came to them.
    pub entries: Vec<Entry>,
    /// The references it went on through, each marked with its design.
    pub crossings: Vec<String>,
    /// Each design the walk did not come to in time, once.
    pub not_reached: Vec<Value>,
    /// The clock, when a design was not reached in time.
    pub time: Option<Value>,
}

/// One design's entry.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// Its row of `across_designs`, every id marked with its design.
    pub row: Value,
    /// The open increments the walk there reached, each id marked; `None` when that design holds none, and when it was
    /// not read.
    pub increments: Option<IncrementsReached>,
}

/// A reference a design keeps: its id there, and the design and the record it stands for.
#[derive(Debug, Clone)]
struct Reference {
    id: String,
    design: String,
    record: String,
}

/// What is known of a design that may be entered.
#[derive(Debug, Clone)]
enum Known {
    /// Its references.
    Keeps(Vec<Reference>),
    /// Why it was not read.
    NotRead(String),
    /// The clock ended first; whether it was being opened or read by then.
    NotInTime { begun: bool },
}

/// The walks of one call through a hub, carried on.
#[derive(Debug)]
pub struct Walks<'a, D> {
    finder: &'a dyn Finder<D>,
    /// The hub, then each member the caller may read: the designs a walk may enter, in the order they are asked.
    among: Vec<String>,
    clock: Clock,
    /// The call's stop signal, raised of itself when the clock ends.
    stop: StopSignal,
    known: BTreeMap<String, Known>,
}

/// The walks of a call whose finder this is; `None` when the design it came to is no hub, where a walk stays in its own
/// design. `stop` is the call's signal, with the clock's end as its time.
pub fn walks_of_a_call<D>(
    finder: &dyn Finder<D>,
    clock: Clock,
    stop: StopSignal,
) -> Option<Walks<'_, D>> {
    let members = finder.members()?;
    Some(Walks {
        finder,
        among: std::iter::once(members.hub)
            .chain(members.readable)
            .collect(),
        clock,
        stop,
        known: BTreeMap::new(),
    })
}

/// Carry `start` on from its design into every other of the hub that keeps a reference to a record it reached, and on
/// from there. The design it set out from is let go before this is called. `far` reads what each design entered rests on
/// in others.
pub fn carry_on<D: Walkable>(
    walks: &mut Walks<'_, D>,
    far: &mut FarEnds<'_, D>,
    start: &mut Carried,
) {
    walks.carry_on(far, start);
}

impl<D: Walkable> Walks<'_, D> {
    fn carry_on(&mut self, far: &mut FarEnds<'_, D>, start: &mut Carried) {
        // What could not be read is asked again by each walk; a design's references are not.
        self.known
            .retain(|_, known| matches!(known, Known::Keeps(_)));
        let radius = &start.from.radius;
        let max_depth = radius.max_depth;
        let mut across = Across::default();
        let mut entered = BTreeSet::from([radius.design.clone()]);
        let mut queue = VecDeque::from([(radius.design.clone(), stood_on(radius))]);
        while let Some((from, reached)) = queue.pop_front() {
            for at in 0..self.among.len() {
                let design = self.among[at].clone();
                if entered.contains(&design) {
                    continue;
                }
                // Held from here, when it was not read before, until it is walked or passed by.
                let held = self.read_once(&design);
                let into: Vec<String> = match &self.known[&design] {
                    Known::NotRead(why) => {
                        across.entries.push(not_walked(&design, &from, why));
                        continue;
                    }
                    Known::NotInTime { begun } => {
                        self.not_in_time(&mut across, &design, *begun, &[]);
                        continue;
                    }
                    Known::Keeps(references) => references
                        .iter()
                        .filter(|r| r.design == from && reached.contains(&r.record))
                        .map(|r| r.id.clone())
                        .collect(),
                };
                if into.is_empty() {
                    continue;
                }
                entered.insert(design.clone());
                let entered_at: Vec<String> =
                    into.iter().map(|id| format!("{design}:{id}")).collect();
                match self.walk_in(&design, held, far, &radius.design, &into, max_depth) {
                    Ok((there, radius)) => {
                        across.crossings.extend(entered_at.iter().cloned());
                        across.entries.push(Entry {
                            row: json!({
                                "design": design,
                                "from_design": from,
                                "entered_at": entered_at,
                                "why": format!(
                                    "design {design} holds a reference to what the walk reached in {from}, so the \
                                     walk continues there from it"
                                ),
                                "radius": radius,
                            }),
                            increments: there.increments.map(|i| marked(i, &design)),
                        });
                        queue.push_back((design, stood_on(&there.radius)));
                    }
                    Err(Known::NotRead(why)) => {
                        across.entries.push(not_walked(&design, &from, &why));
                    }
                    Err(Known::NotInTime { begun }) => {
                        self.not_in_time(&mut across, &design, begun, &entered_at);
                    }
                    Err(Known::Keeps(_)) => {}
                }
            }
        }
        if !across.not_reached.is_empty() {
            across.time = Some(self.clock.of_a_walk());
        }
        start.across = across;
    }

    /// Read the references `design` keeps, unless this call has them. The design is given back held when it was opened
    /// here, so one that is entered at once is opened once.
    fn read_once(&mut self, design: &str) -> Option<Box<dyn Held<D>>> {
        if self.known.contains_key(design) {
            return None;
        }
        let (known, held) = match self.found(design) {
            Err(why) => (why, None),
            Ok(held) => {
                let view = held.design().view().with_stop(self.stop.clone());
                match kept_references(&view) {
                    Ok(kept) => {
                        let kept = kept.into_iter().map(|(id, design, record)| Reference {
                            id,
                            design,
                            record,
                        });
                        (Known::Keeps(kept.collect()), Some(held))
                    }
                    Err(e) => (self.failed(&e), None),
                }
            }
        };
        self.known.insert(design.to_string(), known);
        held
    }

    /// `design`, open; or what is known of it instead. The hub's own design may be missing from the list of those the
    /// caller may read, and is then passed by without a word, as in reflow2.
    fn found(&self, design: &str) -> Result<Box<dyn Held<D>>, Known> {
        if self.clock.spent() {
            return Err(Known::NotInTime { begun: false });
        }
        self.finder
            .find(design, Some(self.clock.ends()))
            .map_err(|why| self.instead(design, why))
    }

    fn instead(&self, design: &str, why: NotFound) -> Known {
        match why {
            NotFound::NotHere(_) if self.finder.is_here(design) => Known::Keeps(Vec::new()),
            NotFound::NotHere(_) => Known::NotRead(format!("no design {design} is served here")),
            NotFound::NotNow(why) | NotFound::NotRead { why, .. } => Known::NotRead(why),
            NotFound::NotInTime(_) => Known::NotInTime { begun: true },
        }
    }

    /// The walk in `design` from its references `into`, and its summary with every id marked. What its reasoning rests on
    /// in others is read first, with what the design the walk set out `from` rests on.
    fn walk_in(
        &self,
        design: &str,
        held: Option<Box<dyn Held<D>>>,
        far: &mut FarEnds<'_, D>,
        from: &str,
        into: &[String],
        max_depth: usize,
    ) -> Result<(Reached, Value), Known> {
        let held = match held {
            Some(held) => held,
            None => self.found(design)?,
        };
        let until = Until {
            by: Some(self.clock.ends()),
            stop: self.stop.clone(),
        };
        let held = far
            .for_one_within(design, held, Some(from), &until)
            .map_err(|why| self.instead(design, why))?;
        let view = reads_with(
            held.design().view().with_stop(until.stop),
            far.known_within(design, Some(from)),
        );
        let there = held
            .design()
            .walk(&view, into, max_depth)
            .map_err(|e| self.failed(&e))?;
        let mut summary = json!(there.radius.summarize());
        Its::new(design, &view, &BTreeSet::new()).mark(&mut summary);
        Ok((there, summary))
    }

    /// What a reading that failed says: the clock ended it, or its own words.
    fn failed(&self, why: &dyn std::fmt::Display) -> Known {
        if self.stop.time_stopped_it() {
            Known::NotInTime { begun: true }
        } else {
            Known::NotRead(why.to_string())
        }
    }

    /// Name `design` as not reached in time, once. `entered_at` is where the walk goes on in it, when that is known.
    fn not_in_time(&self, across: &mut Across, design: &str, begun: bool, entered_at: &[String]) {
        if across.not_reached.iter().any(|n| n["design"] == *design) {
            return;
        }
        let mut named = json!({
            "design": design,
            "why": "budget",
            "started": begun,
            "call": "the same call again: an open already begun goes on, so it may be reached then",
        });
        if !entered_at.is_empty() {
            named["entered_at"] = json!(entered_at);
            named["call"] = json!(
                "propagate_from with `seed_ids` as `entered_at` gives them, through this hub's address"
            );
        }
        across.not_reached.push(named);
    }
}

/// The view, with what was read of other designs beside it where anything was.
fn reads_with(view: View, beside: Option<Beside>) -> View {
    match beside {
        Some(beside) => view.with_beside(beside),
        None => view,
    }
}

/// Every record a walk stood on or reached: its seeds, the ones no record holds too, and what it lists (reflow2's
/// `reached`). A line of reasoning is followed to its end however deep it is, so the steps the change breaks and what
/// they conclude are among them past the walk's depth.
fn stood_on(radius: &BlastRadius) -> BTreeSet<String> {
    let reached = radius.impacted.iter().map(|n| n.node_id.as_str());
    let seeds = radius.seeds.iter().map(String::as_str);
    seeds
        .chain(reached)
        .chain(radius.reasoning.steps_and_conclusions())
        .map(str::to_string)
        .collect()
}

/// The row of a design the walk could not look into, or not walk.
fn not_walked(design: &str, from: &str, why: &str) -> Entry {
    Entry {
        row: json!({ "design": design, "from_design": from, "not_walked": why }),
        increments: None,
    }
}

fn marked(mut increments: IncrementsReached, design: &str) -> IncrementsReached {
    for increment in &mut increments.reached {
        increment.epoch_id = format!("{design}:{}", increment.epoch_id);
    }
    increments
}
