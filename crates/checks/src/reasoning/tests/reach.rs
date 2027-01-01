//! That a change reaches every reading that rests on it, on made-up designs drawn by chance.
//!
//! Two ways. Every record that a reading asks for reaches what it was asked for, by the walk alone: a link the evaluator
//! begins to follow and the walk does not is found here, whatever comes of it. And what a write turned refuted is what
//! asking every record of the design before it and after it says.

use std::cell::RefCell;
use std::collections::BTreeSet;

use graph::stand_in::StandInReader;
use graph::{
    ById, CommitNumber, ConsumerId, DerivedState, GraphError, Link, Properties, Reader, Reading,
    Record, Stamps, Stream, Value, props,
};
use schema::names::{link, record};

use super::super::Reasoning;
use super::super::outside::TheDesign;
use super::super::refuted::turned_refuted;
use super::as_walked::{Chance, Draft, Part, drawn};
use super::{Design, changes};

/// A design that keeps the id of every record it was asked for, or for the links of.
#[derive(Debug)]
struct Asked<'a> {
    of: &'a StandInReader,
    ids: RefCell<BTreeSet<String>>,
}

impl Asked<'_> {
    fn for_(&self, id: &str) {
        self.ids.borrow_mut().insert(id.to_string());
    }
}

impl Reader for Asked<'_> {
    fn settings(&self) -> &graph::Settings {
        self.of.settings()
    }
    fn commit_number(&self) -> CommitNumber {
        self.of.commit_number()
    }
    fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError> {
        self.for_(id);
        self.of.record(record_type, id)
    }
    fn record_by_id(&self, id: &str) -> Result<ById, GraphError> {
        self.for_(id);
        self.of.record_by_id(id)
    }
    fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError> {
        self.of.records_of_type(record_type)
    }
    fn count_records(&self, record_type: Option<&str>) -> Result<u64, GraphError> {
        self.of.count_records(record_type)
    }
    fn links_out(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError> {
        self.for_(id);
        self.of.links_out(id, link_type)
    }
    fn links_in(&self, id: &str, link_type: Option<&str>) -> Result<Stream<'_, Link>, GraphError> {
        self.for_(id);
        self.of.links_in(id, link_type)
    }
    fn link(&self, link_type: &str, from: &str, to: &str) -> Result<Option<Link>, GraphError> {
        self.for_(from);
        self.of.link(link_type, from, to)
    }
    fn links_of_type(&self, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
        self.of.links_of_type(link_type)
    }
    fn records_by_property(
        &self,
        record_type: &str,
        property: &str,
        value: &Value,
    ) -> Result<Stream<'_, Record>, GraphError> {
        self.of.records_by_property(record_type, property, value)
    }
    fn stamps(&self, record_type: &str, id: &str) -> Result<Option<Stamps>, GraphError> {
        self.of.stamps(record_type, id)
    }
    fn record_writer(
        &self,
        record_type: &str,
        id: &str,
    ) -> Result<Option<graph::LastWriter>, GraphError> {
        self.of.record_writer(record_type, id)
    }
    fn link_writer(
        &self,
        link_type: &str,
        from: &str,
        to: &str,
    ) -> Result<Option<graph::LastWriter>, GraphError> {
        self.of.link_writer(link_type, from, to)
    }
    fn content_hash(&self, record_type: &str, id: &str) -> Result<Option<String>, GraphError> {
        self.of.content_hash(record_type, id)
    }
    fn fulltext_properties(&self, record_type: &str) -> Result<&'static [String], GraphError> {
        self.of.fulltext_properties(record_type)
    }
    fn fulltext_mark(&self) -> &'static str {
        self.of.fulltext_mark()
    }
    fn derived(&self, consumer: ConsumerId) -> Option<DerivedState> {
        self.of.derived(consumer)
    }
    fn reading(&self, record_type: &str, id: &str) -> Result<Option<Reading>, GraphError> {
        self.for_(id);
        self.of.reading(record_type, id)
    }
}

const TEST: &str = r#"{"test":"t_test","alpha":{"value":"0.05"},"p_value":{"value":"0.01"},"decision":"as computed",
    "reject_h0":true,"n":["12"],"h0":"none"}"#;

/// What lies around an argument and is read through it: budgets and their parts, functions with their parts, files and
/// checks, checks that keep their record at a place, tests whose criteria were locked, governing decisions, findings,
/// what replaces a statement, and withdrawals of withdrawals. Each of them is made to bear on some claim or step.
fn surroundings(draft: &mut Draft, chance: &mut Chance) {
    let ids: Vec<String> = [draft.claims.clone(), draft.steps.clone()].concat();
    let mut all = ids.clone();
    let one = |chance: &mut Chance| ids[chance.below(ids.len())].clone();
    let bears = |draft: &mut Draft, chance: &mut Chance, from: &str| {
        let to = ids[chance.below(ids.len())].clone();
        if to.starts_with("inf:") && chance.percent(50) {
            draft.link(link::PREMISE_OF, from, &to, Properties::new());
        } else {
            let says = props! { "alignment" => "opposing", "evidence" => "an objection" };
            draft.link(link::CONTRADICTS, from, &to, says);
        }
    };
    for at in 0..1 + chance.below(3) {
        match chance.below(8) {
            0 => {
                let id = format!("con:{at}");
                draft.record(record::CONSTRAINT, &id, props! { "limit" => 10.0 });
                let parts = [format!("comp:{at}a"), format!("comp:{at}b")];
                for part in &parts {
                    draft.record(record::COMPONENT, part, Properties::new());
                    let adds = [3.0, 6.0, 12.0][chance.below(3)];
                    draft.link(
                        link::CONSTRAINS,
                        &id,
                        part,
                        props! { "contribution" => adds },
                    );
                }
                let face = format!("ifc:{at}");
                draft.record(record::INTERFACE, &face, Properties::new());
                draft.link(link::PROVIDES, &parts[0], &face, Properties::new());
                draft.link(link::CONSUMES, &parts[1], &face, Properties::new());
                bears(draft, chance, &id);
                all.extend(parts);
                all.extend([id, face]);
            }
            1 => {
                let id = format!("cap:s{at}");
                let (part, file, check) = (
                    format!("comp:s{at}"),
                    format!("art:s{at}"),
                    format!("ver:s{at}"),
                );
                draft.record(record::CAPABILITY, &id, props! { "status" => "realized" });
                draft.record(record::COMPONENT, &part, Properties::new());
                draft.record(record::ARTIFACT, &file, props! { "checksum" => "sha256:1" });
                let status = chance.one_of(&["passing", "passing", "failing"]);
                draft.record(record::VERIFICATION, &check, props! { "status" => status });
                draft.link(link::ALLOCATED_TO, &id, &part, Properties::new());
                let covers = chance.percent(50);
                let covered = if covers { &part } else { &id };
                draft.link(link::REALIZES, &file, covered, Properties::new());
                draft.link(link::VERIFIES, &check, covered, Properties::new());
                let needs = draft.claims.iter().find(|c| c.starts_with("req:"));
                if let Some(need) = needs.cloned() {
                    let coverage = props! { "coverage" => "full" };
                    draft.link(link::SATISFIES, &id, &need, coverage);
                }
                bears(draft, chance, &id);
                all.extend([id, part, file, check]);
            }
            2 => {
                let (id, file) = (format!("ver:p{at}"), format!("art:p{at}"));
                let place = format!("runs/{at}.calc.json");
                let said = match chance.below(3) {
                    0 => place.clone(),
                    1 => format!("{place} and what it says"),
                    _ => format!("see {file}."),
                };
                let mut says =
                    props! { "status" => "passing", "computed" => true, "location" => said };
                if chance.percent(50) {
                    says.extend(props! { "findings" => "It came out as said." });
                }
                draft.record(record::VERIFICATION, &id, says);
                let says = props! { "location" => place, "checksum" => "sha256:1" };
                draft.record(record::ARTIFACT, &file, says);
                if chance.percent(40) {
                    let moved = format!("drift:{at}");
                    let resolved = chance.percent(50);
                    draft.record(
                        record::DRIFT_EVENT,
                        &moved,
                        props! { "drift_type" => "checksum_change", "resolved" => resolved },
                    );
                    draft.link(link::DEPENDS_ON, &moved, &file, Properties::new());
                    all.push(moved);
                }
                if chance.percent(30) {
                    let outcome = props! { "outcome" => chance.one_of(&["pass", "fail"]) };
                    draft.link(link::PRODUCES, &id, &file, outcome);
                }
                bears(draft, chance, &id);
                all.extend([id, file]);
            }
            3 => {
                let (id, level) = (format!("ver:t{at}"), format!("con:t{at}"));
                let limit = [0.05, 0.01][chance.below(2)];
                draft.record(record::CONSTRAINT, &level, props! { "limit" => limit });
                let lock = format!(
                    r#"{{"attached_at":null,"record":null,"nodes":[{{"id":"{level}","type":"Constraint",
                        "field":"limit","value":"0.05"}}]}}"#
                );
                let says = props! { "status" => "passing", "hypothesis_test" => TEST, "criteria_at_data" => lock };
                draft.record(record::VERIFICATION, &id, says);
                draft.documented(&id, format!("runs/t{at}.calc.json"));
                if chance.percent(50) {
                    let spends = props! { "contribution" => [0.05, 0.02][chance.below(2)] };
                    draft.link(link::CONSTRAINS, &level, &id, spends);
                }
                bears(draft, chance, &id);
                all.extend([id, level]);
            }
            4 => {
                let (id, face) = (format!("dec:g{at}"), format!("ifc:g{at}"));
                let status = chance.one_of(&["accepted", "rejected", "contested", "proposed"]);
                draft.record(record::DECISION, &id, props! { "status" => status });
                draft.record(record::INTERFACE, &face, Properties::new());
                draft.link(link::GOVERNED_BY, &face, &id, Properties::new());
                draft.link(link::GOVERNED_BY, &one(chance), &id, Properties::new());
                bears(draft, chance, &face);
                all.extend([id, face]);
            }
            5 => {
                let (id, later) = (format!("fact:{at}"), format!("fact:{at}n"));
                let basis = props! { "basis" => "measured" };
                draft.record(record::TEMPORAL_FACT, &id, basis.clone());
                draft.record(record::TEMPORAL_FACT, &later, basis);
                if chance.percent(50) {
                    draft.link(link::INVALIDATES, &later, &id, Properties::new());
                }
                let rule = format!("con:v{at}");
                draft.record(
                    record::CONSTRAINT,
                    &rule,
                    props! { "statement" => "Never." },
                );
                draft.link(link::VIOLATES, &later, &rule, Properties::new());
                bears(draft, chance, &id);
                bears(draft, chance, &rule);
                all.extend([id, later, rule]);
            }
            6 => {
                let id = format!("req:r{at}");
                let status = chance.one_of(&["accepted", "dropped"]);
                draft.record(record::REQUIREMENT, &id, props! { "status" => status });
                let replaced = one(chance);
                draft.link(link::OBSOLETES, &id, &replaced, Properties::new());
                all.push(id);
            }
            _ => {
                // A decision that withdraws one of what is there, itself withdrawn now and then.
                let id = format!("dec:w{at}");
                let status = chance.one_of(&["accepted", "accepted", "proposed"]);
                draft.record(record::DECISION, &id, props! { "status" => status });
                let gone = all[chance.below(all.len())].clone();
                draft.link(link::OBSOLETES, &id, &gone, Properties::new());
                if chance.percent(30) {
                    let over = format!("dec:o{at}");
                    draft.record(record::DECISION, &over, props! { "status" => "accepted" });
                    draft.link(link::OBSOLETES, &over, &id, Properties::new());
                    all.push(over);
                }
                all.push(id);
            }
        }
    }
}

fn with_surroundings(seed: u64) -> (Draft, Chance) {
    let (mut draft, _) = drawn(seed);
    let mut chance = Chance(seed ^ 0x5EED);
    surroundings(&mut draft, &mut chance);
    (draft, chance)
}

fn made<'p>(parts: impl IntoIterator<Item = &'p Part>) -> Design {
    let all = parts.into_iter();
    let whole = all.fold(Design::new(), |design, (_, write)| write(design));
    // A link stands only between records that are there, as in a store: one goes with the record it joins.
    let held = ids(&whole);
    let hanging: Vec<Link> = schema::the_schema()
        .link_types()
        .flat_map(|of| whole.0.links_of_type(of).unwrap().map(Result::unwrap))
        .filter(|l| !held.contains(&l.from) || !held.contains(&l.to))
        .collect();
    let kept = hanging.iter().fold(whole.0, |reader, l| {
        reader.without_link(&l.link_type, &l.from, &l.to)
    });
    Design(kept)
}

/// Every id the design holds.
fn ids(design: &Design) -> BTreeSet<String> {
    changes(&Design::new(), design)
        .into_iter()
        .filter_map(|change| match change {
            graph::Change::RecordCreated { id, .. } => Some(id),
            _ => None,
        })
        .collect()
}

/// `WALKED=<first seed>+<how many>` draws others, as in `as_walked.rs`.
fn seeds(many: u64) -> std::ops::Range<u64> {
    match std::env::var("WALKED").ok() {
        Some(said) => {
            let (first, many) = said.split_once('+').unwrap();
            let first: u64 = first.parse().unwrap();
            first..first + many.parse::<u64>().unwrap()
        }
        None => 0..many,
    }
}

/// What is wrong at one seed, for each of them, the first few.
fn wrong(seeds: std::ops::Range<u64>, at: impl Fn(u64) -> Option<String> + Sync) -> Vec<String> {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering};
    let (next, found) = (AtomicU64::new(seeds.start), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(|| {
                while let seed = next.fetch_add(1, Ordering::Relaxed)
                    && seed < seeds.end
                    && found.lock().unwrap().len() < 6
                {
                    if let Some(said) = at(seed) {
                        found.lock().unwrap().push(said);
                    }
                }
            });
        }
    });
    found.into_inner().unwrap()
}

/// What is read for an assumption to find the rulings that refute it, every claim derived under it, and the decisions
/// found. The walk goes the other way, from a decision that rules to the hypotheses beneath what it rules on, so a record
/// on the way to no ruling need not reach the assumption.
fn searched(design: &Design, id: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let asked = Asked {
        of: &design.0,
        ids: RefCell::default(),
    };
    let outside = TheDesign::of(&asked, None);
    let reasoning = Reasoning::of(&asked, None, &outside).unwrap();
    let found = reasoning.rulings_bearing_on(id).unwrap();
    let found = found.into_iter().map(|(decision, _)| decision).collect();
    (asked.ids.take(), found)
}

#[test]
fn every_record_a_reading_asks_for_reaches_it() {
    let missed = wrong(seeds(300), |seed| {
        let (draft, _) = with_surroundings(seed);
        let design = made(&draft.parts);
        let reached = |from: &str| design.ask(|r| r.reached_from([from.to_string()], &[]).unwrap());
        let searches: Vec<_> = ids(&design)
            .into_iter()
            .map(|h| (reached(&h), searched(&design, &h)))
            .collect();
        let only_searched = |from: &str, id: &str, leads_to: &BTreeSet<String>| {
            searches.iter().any(|(of, (read, found))| {
                of.contains(id) && read.contains(from) && found.is_disjoint(leads_to)
            })
        };
        let mut missed = BTreeSet::new();
        for id in ids(&design) {
            let asked = Asked {
                of: &design.0,
                ids: RefCell::default(),
            };
            let outside = TheDesign::of(&asked, None);
            let reasoning = Reasoning::of(&asked, None, &outside).unwrap();
            // What is read of every step at once, to know which name a record, is read for all of them and not for this.
            reasoning.discharging(&id).unwrap();
            reasoning.steps_ruled_by(&id).unwrap();
            asked.ids.take();
            reasoning.refutation_of(&id).unwrap();
            for from in asked.ids.take() {
                let leads_to = reached(&from);
                if !leads_to.contains(&id) && !only_searched(&from, &id, &leads_to) {
                    missed.insert(format!("{from} is read for {id}"));
                }
            }
        }
        let written: Vec<&str> = draft.parts.iter().map(|(said, _)| said.as_str()).collect();
        (!missed.is_empty())
            .then(|| format!("seed {seed}: {missed:?}\n    {}", written.join("\n    ")))
    });
    assert!(missed.is_empty(), "{}", missed.join("\n"));
}

#[test]
fn what_a_write_turned_refuted_is_what_asking_everything_says() {
    let missed = wrong(seeds(1000), |seed| {
        let (draft, mut chance) = with_surroundings(seed);
        // The write adds some of the design, takes it away, or puts other words in its place.
        let written: BTreeSet<usize> = (0..1 + chance.below(3))
            .map(|_| chance.below(draft.parts.len()))
            .collect();
        let there = draft.parts.iter().enumerate();
        let fewer = made(
            there
                .filter(|(at, _)| !written.contains(at))
                .map(|(_, part)| part),
        );
        let whole = made(&draft.parts);
        for (before, after) in [(&fewer, &whole), (&whole, &fewer)] {
            let all: BTreeSet<String> = ids(before).union(&ids(after)).cloned().collect();
            let reads = |design: &Design, id: &String| {
                design.ask(|r| r.refutation_of(id).unwrap().map(|how| how.reads))
            };
            let turned = all.iter().filter_map(|id| {
                let now = reads(after, id)?;
                (reads(before, id) != Some(now)).then(|| (id.clone(), now))
            });
            let turned: Vec<_> = turned.collect();
            let said = turned_refuted(&before.0, &after.0, &changes(before, after)).unwrap();
            let said: Vec<_> = said.into_iter().map(|n| (n.id, n.reads)).collect();
            if said != turned {
                let part = |at: usize| {
                    let mark = if written.contains(&at) { "*" } else { " " };
                    format!("  {mark} {}", draft.parts[at].0)
                };
                let parts: Vec<String> = (0..draft.parts.len()).map(part).collect();
                return Some(format!(
                    "seed {seed}: said {said:?}, is {turned:?}\n{}",
                    parts.join("\n")
                ));
            }
        }
        None
    });
    assert!(missed.is_empty(), "{}", missed.join("\n"));
}
