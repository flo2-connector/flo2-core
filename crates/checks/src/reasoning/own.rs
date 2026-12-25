//! What a record's own type, status and kind of statement say of it, before anything that stands against it is
//! counted.
//!
//! A record that a step concludes is whatever its steps yield, but for an accepted decision, which holds on its
//! owner's word with its chain read beside it, and a requirement something built and checked delivers. A contradiction
//! is false, always, and says what its derivation shows. A type no truth is worked out for reads unknown and says so.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`own_truth`, `falsum_truth`, `falsum_derivation`, `finding_truth`,
//! `constraint_truth`) and `failed_route.rs` (`failed_route_claim`, `failed_route_truth`), with their words, but for the
//! program's name. A record that stands for one in another design is read by [`super::far`]. What differs:
//!
//! - a requirement reads delivered by flo2-core's own rule, and one that is delivered in part, or is not said to be,
//!   says which ([`crate::gaps::delivery`]);
//! - what an accepted decision has withdrawn invalidates no finding and violates no constraint, as in every other
//!   reading of this module ([`crate::gaps::stands`]).

use graph::{Properties, Record, Value};
use schema::names::{link, record};

use super::lines::{Condition, joined};
use super::links::Reasoning;
use super::memo::Stack;
use super::reading::Read;
use super::rules::Truth;
use super::says::{self, text, trimmed};
use super::truth::Evaluation;
use crate::check::ChecksError;
use crate::gaps::budget::Verdict;
use crate::gaps::delivery::{Standing, Waiting};

/// Whether the record is of a type a statement of an argument is written as.
fn is_a_claim_type(record: &Record) -> bool {
    matches!(
        record.record_type.as_str(),
        record::REQUIREMENT | record::CONSTRAINT
    )
}

impl Evaluation<'_, '_> {
    /// The record's own reading.
    pub(super) fn own(&mut self, of: &Record, depth: usize) -> Result<Read, ChecksError> {
        let id = of.id.as_str();
        let properties = &of.properties;
        let kind = says::kind(properties);
        if let Some(read) = self.of.elsewhere(of)? {
            return Ok(read);
        }
        // Outside its argument, a hypothesis is refuted by the owner's ruling on what it predicted. Inside it is held
        // whatever its truth.
        if kind == Some("hypothesis")
            && let Some(ruling) = self.ruling_that_refutes(id, depth)?
        {
            return Ok(Read::plain(
                Truth::Fails,
                format!(
                    "a hypothesis {}",
                    ruling.why.replacen(
                        "refuted by",
                        "refuted, through the prediction it was discharged into, by",
                        1
                    )
                ),
            ));
        }
        if of.record_type == record::REQUIREMENT {
            // Before anything that could lend it a truth: it records a route that fails, and supports nothing.
            if kind == Some("failed_route") {
                return self.of.failed_route(properties);
            }
            if text(properties, "status") == Some("dropped") {
                return Ok(Read::plain(Truth::Fails, "the requirement is dropped"));
            }
        }
        if says::is_falsum(properties) {
            let read = self.falsum(of, depth);
            self.is_so_whatever_is_beneath();
            return read;
        }
        if let Some(chain) = self.concluded(id, &of.record_type, depth)? {
            if self.of.is_accepted(of) {
                self.is_so_whatever_is_beneath();
            }
            return Ok(match kind {
                _ if self.of.is_accepted(of) => Read::plain(
                    Truth::Holds,
                    format!(
                        "the decision is accepted (its owner's word); beside it, its chain {}: {}",
                        chain.truth.as_str(),
                        chain.why
                    ),
                ),
                // One argued for is still a bridge: what rests on it carries it.
                Some("bridge") => chain.through_bridge(id),
                _ => chain,
            });
        }
        if is_a_claim_type(of)
            && let Some(read) = self.of.as_a_statement(of)?
        {
            return Ok(read);
        }
        match of.record_type.as_str() {
            record::REQUIREMENT => self.need(of, depth),
            record::VERIFICATION => self.check(of, depth),
            _ => self.of.by_its_type(of),
        }
    }

    /// A requirement no step concludes: a stated foundation, or a need read by whether it is delivered.
    fn need(&mut self, of: &Record, depth: usize) -> Result<Read, ChecksError> {
        if says::is_taken_as_given(&of.properties) {
            return Ok(Read::plain(
                Truth::Holds,
                "taken as given: a stated foundation the reasoning starts from",
            ));
        }
        let standing = self.delivery(&of.id, depth)?;
        if matches!(standing, Standing::Delivered(_)) {
            return Ok(Read::plain(Truth::Holds, "delivered by the roll-up"));
        }
        let status = text(&of.properties, "status");
        if status == Some("met") {
            return Ok(Read::plain(Truth::Holds, "its status is met"));
        }
        let waiting = |on: &Waiting| {
            let ids = on.functions.iter().chain(&on.pieces);
            ids.cloned().collect::<Vec<_>>().join(", ")
        };
        let how = match &standing {
            Standing::InPart(on) => format!("delivered in part, by {}", waiting(on)),
            Standing::NotSaid(on) => format!(
                "not said to be delivered: {} do(es) not say how much of it is covered",
                waiting(on)
            ),
            _ => "not delivered".to_string(),
        };
        Ok(Read::unknown(format!(
            "{how}, and its status ({}) says neither met nor dropped",
            status.unwrap_or("proposed")
        )))
    }

    /// A contradiction's own reading: false, with what its derivation shows.
    fn falsum(&mut self, of: &Record, depth: usize) -> Result<Read, ChecksError> {
        let Some(derived) = self.concluded(&of.id, &of.record_type, depth)? else {
            return Ok(Read::plain(
                Truth::Fails,
                "a falsum (⊥): false. Nothing derives it yet, so it shows nothing",
            ));
        };
        if derived.truth != Truth::Holds {
            return Ok(Read::plain(
                Truth::Fails,
                format!(
                    "a falsum (⊥): false, and not derived: {}; a reductio resting on it does not hold until it is",
                    derived.why
                ),
            ));
        }
        let under = &derived.lightest().assumes;
        let why = if under.is_empty() {
            format!(
                "a falsum (⊥): false, and derived under NO open assumption ({}): the foundations it rests on are \
                 INCONSISTENT",
                derived.why
            )
        } else {
            format!(
                "a falsum (⊥): false. It is derived under the assumption(s) {} ({}), which shows they cannot all \
                 hold with what else it rests on: a reductio that discharges one of them concludes its negation",
                joined(under),
                derived.why
            )
        };
        Ok(Read::with_lines(
            Truth::Fails,
            why,
            derived.lines,
            derived.lines_capped,
        ))
    }

    /// A contradiction read as a premise: by whether it is derived. A reductio rests on its following from the
    /// supposition, never on its being true, so it holds when a step that derives it does, under the same assumptions,
    /// and is unknown while nothing derives it. Kept as a claim's reading is, which reflow2 does not.
    pub(super) fn derivation(&mut self, id: &str, depth: usize) -> Result<Read, ChecksError> {
        if self.round.is_some() {
            let node = self.key(id, Stack::Derivation);
            return match self.answer_in_a_round(node, id, depth) {
                Some(read) => Ok(read),
                None => self.ask_outside(node, depth, |e| e.derivation(id, depth), Read::clone),
            };
        }
        let key = self.key(id, Stack::Claim);
        if self.track.is_on(key) {
            return Ok(Read::unknown(
                "it comes back to itself through its support, and a circle has no verdict",
            ));
        }
        if let Some(read) = self.track.recall(key, depth, |t| &t.derivations) {
            return Ok(read);
        }
        if self.of.held(id)?.is_none() {
            return Ok(Read::unknown("no single node of the design holds this id"));
        }
        self.track.open(key, depth);
        let read = self.derived(id, depth)?;
        self.track.close(key, depth, &read, |t| &t.derivations);
        Ok(read)
    }

    pub(super) fn derived(&mut self, id: &str, depth: usize) -> Result<Read, ChecksError> {
        let Some(record) = self.of.held(id)? else {
            return Ok(Read::unknown("no single node of the design holds this id"));
        };
        Ok(match self.concluded(id, &record.record_type, depth)? {
            Some(d) if d.truth == Truth::Holds => Read::with_lines(
                Truth::Holds,
                format!("a falsum (⊥), derived: {}", d.why),
                d.lines,
                d.lines_capped,
            ),
            // One held up only by a dispute is carried as such, so that what rests on it reads contested too.
            Some(d) => Read::unknown(format!("a falsum (⊥) not derived: {}", d.why))
                .contested(d.contested_by)
                .under_refuted(d.refuted_under),
            None => Read::unknown(
                "a falsum (⊥) nothing derives: there is no contradiction to rest on yet",
            ),
        })
    }
}

impl Reasoning<'_> {
    /// Whether the record is a decision its owner accepted.
    fn is_accepted(&self, of: &Record) -> bool {
        of.record_type == record::DECISION && text(&of.properties, "status") == Some("accepted")
    }

    /// Whether the decision holds on its owner's word, whatever its chain says.
    pub(crate) fn is_accepted_decision(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self
            .get(record::DECISION, id)?
            .is_some_and(|r| self.is_accepted(&r)))
    }

    /// The claim the record of a failed route is read under: what it was a route to, or what that step concludes. None
    /// when it names none, or one the design does not hold.
    pub(super) fn route_claim(
        &self,
        properties: &Properties,
    ) -> Result<Option<String>, ChecksError> {
        Ok(match trimmed(properties, "route_to") {
            Some(to) if self.get(record::INFERENCE, to)?.is_some() => self.conclusion(to)?,
            Some(to) => {
                let there = !matches!(self.view.record_by_id(to)?, graph::ById::Absent);
                there.then(|| to.to_string())
            }
            None => None,
        })
    }

    /// What the record of a route that fails reads: never that it holds.
    fn failed_route(&self, properties: &Properties) -> Result<Read, ChecksError> {
        let to = self.route_claim(properties)?;
        let toward = to.map(|c| format!(" toward {c}")).unwrap_or_default();
        Ok(Read::unknown(format!(
            "a failed route{toward}: a record of a route tried that fails, so it supports nothing and refutes \
             nothing; what it rules out is read under the claim it was a route to"
        )))
    }

    /// What a requirement or a constraint that nothing concludes reads by its kind of statement: a cited result, a
    /// piece of evidence, a bridge, a hypothesis. None for any other.
    fn as_a_statement(&self, of: &Record) -> Result<Option<Read>, ChecksError> {
        let id = of.id.as_str();
        let (cited, evidence) = (
            says::is_cited_result(&of.properties),
            says::is_evidence(&of.properties),
        );
        if cited || evidence {
            if of.record_type == record::CONSTRAINT {
                let (truth, why) = self.constraint(of)?;
                if truth != Truth::Holds {
                    return Ok(Some(Read::plain(truth, why)));
                }
            }
            return Ok(Some(if cited {
                self.as_cited(id)?
            } else {
                self.as_evidence(of)?
            }));
        }
        Ok(match says::kind(&of.properties) {
            // It holds, but only as itself: what rests on it is conditional on it, and an objection reaches it.
            Some("bridge") => Some(
                Read::plain(
                    Truth::Holds,
                    "a bridge: it says a formal statement models a claim of another field, and what rests on it \
                     holds only as far as that modelling is faithful",
                )
                .through_bridge(id),
            ),
            // Taken up for the sake of argument, it holds under itself.
            Some("hypothesis") => {
                let assumed_in = self.assuming(id)?;
                let why = if assumed_in.is_empty() {
                    "a hypothesis: a supposition no step takes up yet, so it holds only under itself and is never a \
                     stated foundation"
                        .to_string()
                } else {
                    format!(
                        "a hypothesis: a supposition taken up in {} for the sake of argument, so it holds only \
                         under itself, and what rests on it holds only under it until a step discharges it",
                        assumed_in.join(", ")
                    )
                };
                Some(Read::one(Truth::Holds, why, Condition::assuming(id)))
            }
            _ => None,
        })
    }

    /// What a record of any other type reads by its status or by what is recorded of it.
    fn by_its_type(&self, of: &Record) -> Result<Read, ChecksError> {
        let (truth, why) = match of.record_type.as_str() {
            record::DECISION => match text(&of.properties, "status") {
                Some("accepted") => (Truth::Holds, "the decision is accepted".to_string()),
                Some(s @ ("rejected" | "superseded")) => {
                    (Truth::Fails, format!("the decision is {s}"))
                }
                // Kept open on purpose: what rests on it is contested, never merely unsupported.
                Some("contested") => {
                    return Ok(Read::unknown(
                        "the decision is contested, by design: both sides are kept and no verdict is owed",
                    )
                    .contested([of.id.clone()].into()));
                }
                other => (
                    Truth::Unknown,
                    format!(
                        "the decision is {}, not settled",
                        other.unwrap_or("proposed")
                    ),
                ),
            },
            record::CONSTRAINT => {
                let (truth, why) = self.constraint(of)?;
                if says::is_taken_as_given(&of.properties) {
                    (truth, format!("taken as given, a stated foundation; {why}"))
                } else {
                    (truth, why)
                }
            }
            record::CAPABILITY if self.outside.is_built_and_checked(&of.id)? => (
                Truth::Holds,
                "the capability is realized and checked".to_string(),
            ),
            record::CAPABILITY => (
                Truth::Unknown,
                "the capability is not both realized and checked".to_string(),
            ),
            record::TEMPORAL_FACT => self.finding(of)?,
            other => (
                Truth::Unknown,
                format!(
                    "flo2-core computes no truth for a {other}, so it is unknown, never guessed"
                ),
            ),
        };
        Ok(Read::plain(truth, why))
    }

    /// Of the records a link of the type runs from into `id`, those that were not withdrawn, in the links' order.
    fn standing_against(
        &self,
        id: &str,
        link_type: &'static str,
    ) -> Result<Vec<String>, ChecksError> {
        let mut out = Vec::new();
        for l in self.into(id, link_type)? {
            if !self.is_withdrawn(&l.from)? {
                out.push(l.from);
            }
        }
        Ok(out)
    }

    /// A constraint holds while nothing records it violated and its budget is not exceeded.
    fn constraint(&self, of: &Record) -> Result<(Truth, String), ChecksError> {
        let breakers = self.standing_against(&of.id, link::VIOLATES)?;
        if !breakers.is_empty() {
            return Ok((Truth::Fails, format!("violated by {}", breakers.join(", "))));
        }
        let holds = |why: &str| (Truth::Holds, why.to_string());
        if text(&of.properties, "direction") == Some("setpoint") {
            return Ok(holds(
                "a setpoint: a value the thing is held at, never a budget to exceed",
            ));
        }
        if of
            .properties
            .get("limit")
            .is_none_or(|v| matches!(v, Value::Null))
        {
            return Ok(holds("nothing records it violated"));
        }
        Ok(match self.outside.budget(of)? {
            Verdict::Exceeded => (Truth::Fails, "its budget is exceeded".to_string()),
            Verdict::Incomplete => (
                Truth::Unknown,
                "its budget cannot be judged: a contribution is unstated".to_string(),
            ),
            Verdict::Within | Verdict::Ungated => holds("its budget is within the limit"),
        })
    }

    /// A finding holds while it was measured and still stands. A stale one is unsupported, never refuted.
    fn finding(&self, of: &Record) -> Result<(Truth, String), ChecksError> {
        let unknown = |why: String| (Truth::Unknown, why);
        let holds = |why: &str| (Truth::Holds, why.to_string());
        let invalidated = self.standing_against(&of.id, link::INVALIDATES)?;
        if !invalidated.is_empty() {
            return Ok(unknown(format!(
                "invalidated by {}: a later record says this finding is stale, so it is not read as standing until \
                 it is measured again (stale is unsupported, never refuted)",
                invalidated.join(", ")
            )));
        }
        let ended_at = match text(&of.properties, "valid_to").filter(|v| !v.is_empty()) {
            Some(date) => Some(format!("valid_to {date}")),
            None => self
                .out_of(&of.id, link::VALID_TO)?
                .first()
                .map(|l| format!("VALID_TO {}", l.to)),
        };
        if let Some(at) = ended_at {
            return Ok(unknown(format!(
                "superseded: it records when it stopped being true ({at}), so it no longer stands as a premise"
            )));
        }
        Ok(match text(&of.properties, "basis") {
            Some("forecast") => unknown(
                "a forecast: it projects what is expected and is evidence of nothing that happened, so it is unknown"
                    .to_string(),
            ),
            Some("measured") => holds(
                "a measured finding that still stands: nothing invalidates it and it states no end",
            ),
            None => holds(
                "a measured finding (its basis is unstated, which the schema reads as measured) that still stands: \
                 nothing invalidates it and it states no end",
            ),
            Some(other) => unknown(format!(
                "its basis `{other}` is neither measured nor forecast"
            )),
        })
    }
}
