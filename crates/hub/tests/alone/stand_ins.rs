//! What stands in for the modules round `hub`: `host`'s finder, the open designs `tools` puts together, the export files,
//! and `exchange`'s fingerprint.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use checks::ChecksError;
use checks::far::{FarReading, Reference};
use checks::plans::IncrementsReached;
use checks::reports::drawn::Drawn;
use checks::reports::open_now::OpenNow;
use checks::reports::propagate::{BlastRadius, Hop, ImpactDirection, ImpactedNode};
use exchange::{ExchangeError, Fingerprint};
use graph::stand_in::StandInReader;
use graph::{Beside, GraphError, Properties, Reader, StopSignal, Value, props};
use hub::far::AnswersForOthers;
use hub::finder::{Exported, Exports, Finder, Held, Members, NotFound, Unread};
use hub::pins::Pins;
use hub::place::{Says, SaysOfOthers, Stands};
use hub::twice::HoldsAlike;
use hub::walk::{Reached, Walkable};
use kinds::common::held_elsewhere::{HeldAlike, Written};
use kinds::common::pin::Pin;

/// What happened, in order: each stand-in writes what it was asked.
pub type Log = Arc<Mutex<Vec<String>>>;

pub fn note(log: &Log, what: impl Into<String>) {
    log.lock().unwrap().push(what.into());
}

pub fn taken(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.lock().unwrap())
}

/// The finder: the designs a call may find, each by its id, and why another is not found.
#[derive(Debug)]
pub struct Finds<D> {
    pub designs: BTreeMap<String, Arc<D>>,
    /// Why a design is not found, asked before `designs`.
    pub not_found: BTreeMap<String, NotFound>,
    pub members: Option<Members>,
    /// The designs the caller may read; `None` with no gateway.
    pub may_read: Option<BTreeSet<String>>,
    /// What a closed design said of the others, where that is known.
    pub said_when_closed: BTreeMap<String, Says>,
    pub files: Option<Files>,
    /// What the design the call came to pins, on a person's own machine.
    pub pins: Option<Pins>,
    /// When the last design asked for was to be open.
    pub by: Mutex<Option<Instant>>,
    pub log: Log,
    pub held: Arc<Mutex<usize>>,
}

impl<D> Default for Finds<D> {
    fn default() -> Self {
        Self {
            designs: BTreeMap::new(),
            not_found: BTreeMap::new(),
            members: None,
            may_read: None,
            said_when_closed: BTreeMap::new(),
            files: None,
            pins: None,
            by: Mutex::default(),
            log: Log::default(),
            held: Arc::default(),
        }
    }
}

impl<D> Finds<D> {
    pub fn with(designs: impl IntoIterator<Item = (&'static str, D)>) -> Self {
        let designs = designs.into_iter();
        Self {
            designs: designs
                .map(|(id, design)| (id.to_string(), Arc::new(design)))
                .collect(),
            ..Self::default()
        }
    }
}

/// A found design. No second one is held while it is: letting it go is noted.
#[derive(Debug)]
struct Holding<D> {
    id: String,
    design: Arc<D>,
    held: Arc<Mutex<usize>>,
    log: Log,
}

impl<D: std::fmt::Debug> Held<D> for Holding<D> {
    fn design(&self) -> &D {
        &self.design
    }
}

impl<D> Drop for Holding<D> {
    fn drop(&mut self) {
        *self.held.lock().unwrap() -= 1;
        note(&self.log, format!("let go {}", self.id));
    }
}

impl<D: std::fmt::Debug + Send + Sync + 'static> Finder<D> for Finds<D> {
    fn members(&self) -> Option<Members> {
        self.members.clone()
    }

    fn find(&self, id: &str, by: Option<Instant>) -> Result<Box<dyn Held<D>>, NotFound> {
        note(&self.log, format!("find {id}"));
        *self.by.lock().unwrap() = by;
        if let Some(why) = self.not_found.get(id) {
            return Err(why.clone());
        }
        let Some(design) = self.designs.get(id) else {
            return Err(NotFound::NotHere(format!("{id} is not here")));
        };
        let mut held = self.held.lock().unwrap();
        *held += 1;
        assert_eq!(*held, 1, "{id} is asked for while another is held");
        Ok(Box::new(Holding {
            id: id.to_string(),
            design: Arc::clone(design),
            held: Arc::clone(&self.held),
            log: Arc::clone(&self.log),
        }))
    }

    fn is_here(&self, id: &str) -> bool {
        self.members.as_ref().is_some_and(|m| m.hub == id)
    }

    fn may_read(&self, id: &str) -> Option<bool> {
        Some(self.may_read.as_ref()?.contains(id))
    }

    fn said_when_closed(&self, id: &str) -> Option<Says> {
        self.said_when_closed.get(id).cloned()
    }

    fn readable(&self) -> Option<Vec<String>> {
        Some(self.may_read.as_ref()?.iter().cloned().collect())
    }

    fn pins(&self) -> Option<Result<Pins, String>> {
        self.pins.clone().map(Ok)
    }

    fn exports(&self) -> Option<&dyn Exports> {
        self.files.as_ref().map(|files| files as &dyn Exports)
    }
}

/// The export files of a person's own machine, by their paths; at any other there is nothing.
#[derive(Debug, Default)]
pub struct Files(pub BTreeMap<&'static str, Result<Exported, Unread>>);

impl Exports for Files {
    fn read(&self, path: &str) -> Result<Arc<Exported>, Unread> {
        match self.0.get(path) {
            Some(Ok(exported)) => Ok(Arc::new(exported.clone())),
            Some(Err(why)) => Err(why.clone()),
            None => Err(Unread::Missing),
        }
    }

    /// Every end of the path, whether there is a file of that name or not: who asks looks.
    fn in_its_own_folder(&self, path: &str) -> Vec<String> {
        let ends = path.match_indices('/').map(|(n, _)| path[n + 1..].into());
        ends.collect()
    }
}

/// An export of the design `id` as it stands at `state`, holding these records.
pub fn exported(id: &str, state: &str, records: &[&str]) -> Exported {
    Exported {
        graph_id: id.into(),
        content_hash: format!("hash of {state}"),
        ids: records.iter().map(ToString::to_string).collect(),
        ..Exported::default()
    }
}

/// A pinned design as it stands at `state`, holding these records.
pub fn at(state: &str, records: &[&str]) -> StandInReader {
    let mut holds = StandInReader::new().with_record("State", "state", props! {"is" => state});
    for id in records {
        holds = holds.with_record("Requirement", id, Properties::new());
    }
    holds
}

/// What stands in for `exchange`'s fingerprint of a design made by [`at`].
pub fn fingerprint(design: &StandInReader, id: &str) -> Result<Fingerprint, ExchangeError> {
    assert!(!id.is_empty(), "the design is named");
    let state = design.record("State", "state")?.unwrap();
    let is = state.properties.get("is").and_then(Value::as_str);
    let mut records = 0;
    for record in design.records_of_type("Requirement")? {
        record?;
        records += 1;
    }
    Ok(Fingerprint {
        content_hash: format!("hash of {}", is.unwrap()),
        records,
    })
}

/// An open design, for what is read of one design for another and for a walk carried into it.
#[derive(Debug, Default)]
pub struct Open {
    pub id: String,
    pub holds: StandInReader,
    /// The references it keeps, each as (its id, the other design, the record there).
    pub keeps: Vec<(&'static str, &'static str, &'static str)>,
    /// Those of them its reasoning rests on.
    pub rests_on: Vec<&'static str>,
    /// What a change to a record reaches here.
    pub reaches: BTreeMap<&'static str, Vec<&'static str>>,
    pub increments: Option<IncrementsReached>,
    /// The designs it pins, each with what it says that design is to it.
    pub pins: Vec<(&'static str, &'static [&'static str])>,
    /// The findings a person accepted in it.
    pub accepted: Vec<String>,
    /// What its own project calls it.
    pub names_itself: Option<&'static str>,
    /// Whether it is served by nobody, and goes by its id.
    pub goes_by_its_id: bool,
    /// What is open in it.
    pub open: OpenNow,
    /// What it holds that says the same as a record written in another design: the record written, the one held, and how
    /// close they are.
    pub alike: Vec<(&'static str, &'static str, f32)>,
    /// What reading it fails with, whatever is asked.
    pub fails: Option<&'static str>,
    /// Whether it reads to its end without asking if it was stopped, as a short reading may.
    pub never_asks: bool,
    pub log: Log,
}

/// What a test puts beside a view, to see it again.
#[derive(Debug)]
pub struct Marked(pub &'static str);

impl Open {
    fn kept(&self) -> impl Iterator<Item = Reference> {
        self.keeps.iter().map(|(id, design, record)| Reference {
            id: id.to_string(),
            design: design.to_string(),
            record: record.to_string(),
        })
    }

    fn read(&self, view: &StandInReader) -> Result<(), ChecksError> {
        if self.never_asks {
            return Ok(());
        }
        // One pull asks the signal, as any reading does.
        for record in view.records_of_type("Requirement").unwrap() {
            if let Err(GraphError::Stopped) = record {
                return Err(ChecksError::Stopped);
            }
        }
        match self.fails {
            Some(why) => Err(ChecksError::Storage(why.into())),
            None => Ok(()),
        }
    }
}

/// Whether readings of other designs stand beside the view.
fn beside(view: &StandInReader) -> &'static str {
    match view.beside() {
        Some(_) => " with readings beside",
        None => "",
    }
}

impl AnswersForOthers for Open {
    type View = StandInReader;

    fn view(&self, stop: StopSignal, beside: Option<Beside>) -> StandInReader {
        // Put beside it first: the stand-in reader's copy with something beside it has a signal of its own.
        match beside {
            Some(beside) => self.holds.with_beside(beside).with_stop(stop),
            None => self.holds.with_stop(stop),
        }
    }

    fn references(&self, view: &StandInReader) -> Result<Arc<Vec<Reference>>, ChecksError> {
        self.read(view)?;
        let rests_on = |r: &Reference| self.rests_on.contains(&r.id.as_str());
        Ok(Arc::new(self.kept().filter(rests_on).collect()))
    }

    fn stands_for(
        &self,
        _view: &StandInReader,
        id: &str,
    ) -> Result<Option<(String, String)>, GraphError> {
        let one = self.kept().find(|r| r.id == id);
        Ok(one.map(|r| (r.design, r.record)))
    }

    fn read_for_another(
        &self,
        view: &StandInReader,
        records: &[String],
    ) -> Result<Vec<FarReading>, ChecksError> {
        note(
            &self.log,
            format!("{} reads {}{}", self.id, records.join(", "), beside(view)),
        );
        self.read(view)?;
        let read = records
            .iter()
            .map(|r| FarReading::unreachable(&self.id, r, "as its own design reads it".into()));
        Ok(read.collect())
    }
}

/// The types of the records the tests give a design, as far as `records` is asked for them.
pub const HELD: [&str; 5] = [
    "Requirement",
    "TemporalFact",
    "Decision",
    "Contributor",
    "Resource",
];

impl SaysOfOthers for Open {
    fn called(&self) -> String {
        if self.goes_by_its_id {
            return self.id.clone();
        }
        format!("the {}", self.id)
    }

    fn pins_of(&self, view: &StandInReader) -> Result<Vec<Pin>, GraphError> {
        match self.read(view) {
            Ok(()) => {}
            Err(ChecksError::Stopped) => return Err(GraphError::Stopped),
            Err(e) => return Err(GraphError::Storage(e.to_string())),
        }
        let pins = self.pins.iter().map(|(design, relation)| Pin {
            id: format!("dep:{design}"),
            source: format!("https://example.org/valley/{design}"),
            graph_id: Some(design.to_string()),
            relation: relation.iter().map(ToString::to_string).collect(),
            ..Pin::default()
        });
        Ok(pins.collect())
    }

    fn records(&self, view: &StandInReader) -> Result<BTreeMap<String, String>, ChecksError> {
        self.read(view)?;
        let mut all = BTreeMap::new();
        for of in HELD {
            for record in view.records_of_type(of)? {
                all.insert(record?.id, of.to_string());
            }
        }
        Ok(all)
    }

    fn accepted(&self, _view: &StandInReader, id: &str) -> Result<bool, ChecksError> {
        Ok(self.accepted.iter().any(|a| a == id))
    }

    fn open_now(&self, view: &StandInReader) -> Result<OpenNow, ChecksError> {
        note(&self.log, format!("{} says what is open", self.id));
        self.read(view)?;
        Ok(self.open.clone())
    }

    fn stands(&self, view: &StandInReader, until: checks::Until) -> Result<Stands, ChecksError> {
        note(&self.log, format!("{} says how it stands", self.id));
        self.read(view)?;
        if until.0.is_some_and(|by| std::time::Instant::now() >= by) {
            return Err(ChecksError::Stopped);
        }
        Ok(Stands {
            open: self.open.clone(),
            unproven_capabilities: self.pins.len(),
            ..Stands::default()
        })
    }

    fn drawn(&self, view: &StandInReader) -> Result<Drawn, ChecksError> {
        self.read(view)?;
        Ok(Drawn {
            name: self.names_itself.map(str::to_string),
            about: Some(format!("about the {}", self.id)),
            ..Drawn::default()
        })
    }
}

impl HoldsAlike for Open {
    fn held_alike(
        &self,
        view: &StandInReader,
        from: &str,
        written: &[Written],
    ) -> Result<Vec<HeldAlike>, String> {
        let ids: Vec<&str> = written.iter().map(|w| w.id.as_str()).collect();
        note(
            &self.log,
            format!("{} is asked for {} of {from}", self.id, ids.join(", ")),
        );
        self.read(view).map_err(|e| e.to_string())?;
        let held = self.alike.iter().filter(|(new, ..)| ids.contains(new));
        Ok(held
            .map(|(new, id, close)| HeldAlike {
                written: new.to_string(),
                node_id: id.to_string(),
                node_type: "Requirement".into(),
                name: format!("the {id}"),
                status: None,
                close: *close,
            })
            .collect())
    }
}

impl Walkable for Open {
    fn kept_references(&self, view: &StandInReader) -> Result<Vec<Reference>, GraphError> {
        note(&self.log, format!("{} gives its references", self.id));
        match self.read(view) {
            Ok(()) => Ok(self.kept().collect()),
            Err(ChecksError::Stopped) => Err(GraphError::Stopped),
            Err(e) => Err(GraphError::Storage(e.to_string())),
        }
    }

    fn walk(
        &self,
        view: &StandInReader,
        seeds: &[String],
        max_depth: usize,
    ) -> Result<Reached, ChecksError> {
        note(
            &self.log,
            format!(
                "{} is walked from {}{}",
                self.id,
                seeds.join(", "),
                beside(view)
            ),
        );
        self.read(view)?;
        let of = |seed: &String| self.reaches.get(seed.as_str()).cloned().unwrap_or_default();
        let reached: Vec<&str> = seeds.iter().flat_map(of).collect();
        Ok(Reached {
            radius: radius(&self.id, seeds, &reached, max_depth),
            increments: self.increments.clone(),
        })
    }
}

/// A walk of `design` from `seeds` that reached these records, one link away each.
pub fn radius(design: &str, seeds: &[String], reached: &[&str], max_depth: usize) -> BlastRadius {
    let impacted = reached.iter().map(|id| ImpactedNode {
        node_id: id.to_string(),
        node_type: "Requirement".into(),
        distance: 1,
        direction: ImpactDirection::Downstream,
        via: vec![Hop {
            edge_type: "SATISFIES".into(),
            direction: ImpactDirection::Downstream,
            from_id: "cap:between".into(),
            to_id: id.to_string(),
            is_risk: false,
        }],
        crosses_risk_edge: false,
        crosses_published_boundary: false,
        centrality: 0.0,
        design: None,
    });
    BlastRadius {
        seeds: seeds.to_vec(),
        unknown_seeds: Vec::new(),
        unlinked_seeds: Vec::new(),
        impacted: impacted.collect(),
        max_depth,
        truncated_beyond_depth: 0,
        boundary_crossings: Vec::new(),
        design: design.into(),
        interfaces_reached: Vec::new(),
        continue_in: Vec::new(),
        reasoning: Default::default(),
        redo_list: None,
    }
}
