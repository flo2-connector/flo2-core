//! What stands against a claim or a step, and how far it counts.
//!
//! An objection counts as far as it holds, and only inside its scope. One that holds under no more than its target
//! does refutes it; one that holds only under something its target does not, that rests on evidence, or that nobody
//! has sourced, contests it; so does one that is neither established nor answered; one that fails is answered. A reply
//! that holds may grant an objection against what it attacks, and so may its owner's ruling on a result
//! ([`super::rulings`]).
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`objections_to`, `objections_within`, `concession_of`, `standing_of`,
//! `attack_standing`, and the part of `node_reading` that counts objections), with its
//! words. What differs is the second named difference of this unit: an objection, a reply or a ruling an accepted
//! decision has withdrawn counts nowhere and is not listed, where reflow2 lists it as answered.

use std::collections::BTreeSet;

use std::rc::Rc;

use graph::Link;
use schema::names::{link, record};

use super::lines::{Condition, joined};
use super::links::Reasoning;
use super::memo::Stack;
use super::reading::{ObjectionReading, Read, RulingReading};
use super::rules::{DEPTH, Truth};
use super::rulings::Ruled;
use super::says::text;
use super::truth::Evaluation;
use crate::check::ChecksError;

/// Whether a CONTRADICTS link attacks its target: one that supports it is corroboration, and one that concedes grants
/// an objection.
pub(super) fn is_an_attack(l: &Link) -> bool {
    !matches!(
        text(&l.properties, "alignment"),
        Some("supporting" | "conceding")
    )
}

/// Whether a CONTRADICTS link grants what it points at.
pub(super) fn concedes(l: &Link) -> bool {
    text(&l.properties, "alignment") == Some("conceding")
}

/// Whether a CONTRADICTS link corroborates what it points at.
pub(super) fn supports(l: &Link) -> bool {
    text(&l.properties, "alignment") == Some("supporting")
}

/// How an objection of this truth stands, nothing else counted.
fn standing_of(truth: Truth) -> &'static str {
    match truth {
        Truth::Holds => "refutes",
        Truth::Unknown => "stands",
        Truth::Fails => "answered",
    }
}

/// How an objection stands by its own reading: the word, why, and what it holds under that its target does not.
struct Stands {
    standing: &'static str,
    why: String,
    holds_only_under: Vec<String>,
}

/// Who grants an objection, and where the argument moves.
#[derive(Debug, Clone)]
pub(super) struct Granted {
    by: String,
    moves_to: Option<String>,
}

impl Evaluation<'_, '_> {
    /// The objections against `id`, in order of id, each judged against the lines its target holds under. `said` when
    /// why each reads as it does is served: else only how it stands is asked, and its words are not to be used.
    pub(super) fn objections(
        &mut self,
        id: &str,
        depth: usize,
        lines: &[Condition],
        said: bool,
    ) -> Result<Vec<ObjectionReading>, ChecksError> {
        let mut out = Vec::new();
        // What every line of the target holds under: a claim that holds under S on one line and outside it on another
        // is not inside S.
        let scope = Condition::common(lines);
        for l in self.of.attacks_on(id)?.iter() {
            out.push(self.objection(l, depth, &scope, said)?);
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }

    pub(super) fn objection(
        &mut self,
        l: &Link,
        depth: usize,
        scope: &Condition,
        said: bool,
    ) -> Result<ObjectionReading, ChecksError> {
        self.objections_deep += 1;
        let read = self.asked(&l.from, depth.saturating_sub(1), said)?;
        let truth = read.truth;
        let mut stands = self.of.stands_by_itself(&l.from, read, scope)?;
        // A result is settled by the owner's signed ruling and by nothing else: while one is in force it counts as if
        // it held, and one that is not in force leaves it contesting.
        let mut ruling = None;
        if self.of.is_result(&l.from)? {
            match self.ruling_on(&l.from, depth, said)? {
                Some(Ruled::InForce(r)) => ruling = Some(*r),
                Some(Ruled::NotInForce(why)) => stands.why = format!("{}; {why}", stands.why),
                None => {}
            }
        }
        let granted = match &ruling {
            Some(r) => Some(Granted {
                by: r.ruling.clone(),
                moves_to: None,
            }),
            None => self.concession(&l.from, depth)?,
        };
        self.objections_deep -= 1;
        self.of.as_an_objection(l, truth, stands, ruling, granted)
    }

    /// The first reply that holds and grants the objection.
    fn concession(
        &mut self,
        objection: &str,
        depth: usize,
    ) -> Result<Option<Granted>, ChecksError> {
        for reply in self.of.concessions(objection)?.iter() {
            if self.comes_to(&reply.by, depth.saturating_sub(1))?.truth == Truth::Holds {
                return Ok(Some(reply.clone()));
            }
        }
        Ok(None)
    }
}

impl Reasoning<'_> {
    /// The links of what attacks the record and was not withdrawn, in the links' order.
    pub(super) fn attacks_on(&self, id: &str) -> Result<Rc<Vec<Link>>, ChecksError> {
        if let Some(attacks) = self.attacks.borrow().get(id) {
            return Ok(Rc::clone(attacks));
        }
        let mut attacks = Vec::new();
        for l in self.into(id, link::CONTRADICTS)? {
            if is_an_attack(&l) && !self.is_withdrawn(&l.from)? {
                attacks.push(l);
            }
        }
        let attacks = Rc::new(attacks);
        self.attacks
            .borrow_mut()
            .insert(id.to_string(), Rc::clone(&attacks));
        Ok(attacks)
    }

    /// The replies that grant the objection, in order. A decision that concedes a result is a ruling and is read as
    /// one only: unsigned or not accepted, it grants nothing.
    fn concessions(&self, objection: &str) -> Result<Rc<Vec<Granted>>, ChecksError> {
        if let Some(granted) = self.concessions.borrow().get(objection) {
            return Ok(Rc::clone(granted));
        }
        let mut replies = Vec::new();
        for l in self.into(objection, link::CONTRADICTS)? {
            if concedes(&l) && !self.is_withdrawn(&l.from)? {
                replies.push((
                    l.from.clone(),
                    text(&l.properties, "moves_to").map(str::to_string),
                ));
            }
        }
        replies.sort();
        let is_result = !replies.is_empty() && self.is_result(objection)?;
        let mut granted = Vec::new();
        for (by, moves_to) in replies {
            if !(is_result && self.get(record::DECISION, &by)?.is_some()) {
                granted.push(Granted { by, moves_to });
            }
        }
        let granted = Rc::new(granted);
        self.concessions
            .borrow_mut()
            .insert(objection.to_string(), Rc::clone(&granted));
        Ok(granted)
    }

    /// How an objection stands by its own reading, judged against what its target holds under.
    fn stands_by_itself(
        &self,
        id: &str,
        read: Read,
        scope: &Condition,
    ) -> Result<Stands, ChecksError> {
        let holds = read.truth == Truth::Holds;
        // Its line that needs least beyond the scope: it refutes when one of its lines lies wholly inside.
        let (outside, evidence) = read
            .lines
            .iter()
            .map(|line| beyond(line, scope))
            .min_by_key(|(outside, evidence)| (outside.len(), evidence.len()))
            .unwrap_or_default();
        let (standing, why) = if !holds && !read.refuted_under.is_empty() {
            (
                "answered",
                format!(
                    "it rests on the refuted supposition(s) {}, so it no longer counts: {}",
                    joined(&read.refuted_under),
                    read.why
                ),
            )
        } else if holds && self.is_unsourced_objection(id)? {
            (
                "stands",
                format!(
                    "contested by an objection nobody has sourced: {id} is taken as given and no pinned source \
                     documents it, so it contests what it attacks and never defeats or refutes it — register the \
                     source that was read (an Artifact with its checksum, DOCUMENTS to it) and it holds as stated; {}",
                    read.why
                ),
            )
        } else if holds && !evidence.is_empty() {
            (
                "stands",
                format!(
                    "{}; it rests on the evidence {} (a statistical test or a report), so it is evidence against the \
                     claim, not a refutation: it contests the claim and never refutes it",
                    read.why,
                    evidence.join(", ")
                ),
            )
        } else if holds && !outside.is_empty() {
            (
                "stands",
                format!(
                    "{}; it holds only under {}, which the claim it opposes does not hold under, so it contests that \
                     claim and does not refute it (only \"if {}, then not this\" is established)",
                    read.why,
                    outside.join(", "),
                    outside.join(" and ")
                ),
            )
        } else {
            (standing_of(read.truth), read.why)
        };
        Ok(Stands {
            standing,
            why,
            holds_only_under: if holds { outside } else { Vec::new() },
        })
    }

    fn as_an_objection(
        &self,
        l: &Link,
        truth: Truth,
        stands: Stands,
        ruling: Option<RulingReading>,
        granted: Option<Granted>,
    ) -> Result<ObjectionReading, ChecksError> {
        let own = stands.why;
        let (standing, why) = match (&granted, &ruling) {
            (Some(g), Some(r)) => (
                "conceded",
                format!(
                    "granted by the owner's ruling {}, so what it goes against is {}; on its own, {own}",
                    g.by, r.why
                ),
            ),
            (Some(g), None) => (
                "conceded",
                format!(
                    "conceded: the reply {} grants it against this{}; on its own, {own}",
                    g.by,
                    g.moves_to
                        .as_deref()
                        .map(|m| format!(", and moves the argument to {m}"))
                        .unwrap_or_default()
                ),
            ),
            (None, _) => (stands.standing, own),
        };
        let (conceded_by, moves_to) = granted.map_or((None, None), |g| (Some(g.by), g.moves_to));
        Ok(ObjectionReading {
            node_type: self.type_of(&l.from)?,
            truth,
            why,
            standing,
            evidence: l
                .properties
                .get("evidence")
                .and_then(graph::Value::as_str)
                .map(str::to_string),
            holds_only_under: stands.holds_only_under,
            conceded_by,
            moves_to,
            ruling,
            id: l.from.clone(),
        })
    }

    /// Every objection against the record, each with its own reading and how it stands.
    pub(crate) fn objections_to(&self, id: &str) -> Result<Vec<ObjectionReading>, ChecksError> {
        let mut evaluation = Evaluation::new(self);
        // The record is being read, so an objection that comes back to it reads as its truth reads it: unknown.
        let key = evaluation.key(id, Stack::Claim);
        evaluation.track.begin_at(key);
        // Its own reading is the scope an objection is judged against.
        let own = match self.held(id)? {
            Some(record) => evaluation.own(&record, DEPTH)?,
            None => Read::unknown(""),
        };
        evaluation.objections(id, DEPTH, &own.lines, true)
    }

    /// How `objection` stands against `target`, which it attacks.
    pub(super) fn standing_among_attacks(
        &self,
        objection: &str,
        target: &str,
    ) -> Result<&'static str, ChecksError> {
        Ok(self
            .standing_if_against(objection, target)?
            .unwrap_or("stands"))
    }

    /// How `objection` stands against `target`; none when it is not among what stands against it. What does is worked out
    /// once, for all that attack it.
    fn standing_if_against(
        &self,
        objection: &str,
        target: &str,
    ) -> Result<Option<&'static str>, ChecksError> {
        if let Some(all) = self.against.borrow().get(target) {
            return Ok(standing_among(objection, all));
        }
        let all: Vec<(String, &'static str)> = self
            .objections_to(target)?
            .into_iter()
            .map(|o| (o.id, o.standing))
            .collect();
        let standing = standing_among(objection, &all);
        self.against.borrow_mut().insert(target.to_string(), all);
        Ok(standing)
    }

    /// How the attack of `objection` on `target` stands in a line of reasoning: `refutes`, `conceded`, `stands` or
    /// `answered`. None when neither side is in one, where it is a plain contradiction.
    pub(crate) fn attack_standing(
        &self,
        objection: &str,
        target: &str,
    ) -> Result<Option<&'static str>, ChecksError> {
        if !self.is_in_a_line_of_reasoning(objection)? && !self.is_in_a_line_of_reasoning(target)? {
            return Ok(None);
        }
        Ok(Some(match self.standing_if_against(objection, target)? {
            Some(standing) => standing,
            // A withdrawn one is not among them, and counts for nothing.
            None if self.is_withdrawn(objection)? => "answered",
            None => standing_of(self.truth(objection)?.truth),
        }))
    }

    /// Whether a contradiction that nobody has resolved or holds open is no defect all the same, `argued` when its link
    /// states its reason. In a line of reasoning it is an attack. One that refutes its target, or that somebody grants, is
    /// the record at work; one that is answered is settled; and one that stands with its reason stated is an objection
    /// somebody made on purpose. One that stands and gives no reason is a conflict nobody has argued, and is a defect, as
    /// every contradiction outside a line of reasoning is (reflow2's `heal.rs`, its contradiction rule).
    pub(crate) fn is_no_defect(
        &self,
        objection: &str,
        target: &str,
        argued: bool,
    ) -> Result<bool, ChecksError> {
        let standing = self.attack_standing(objection, target)?;
        Ok(standing.is_some_and(|standing| argued || standing != "stands"))
    }
}

/// How the objection stands among all that stand against one target, which are in order of id.
fn standing_among(objection: &str, all: &[(String, &'static str)]) -> Option<&'static str> {
    let at = all.binary_search_by(|(id, _)| id.as_str().cmp(objection));
    at.ok().map(|at| all[at].1)
}

/// What a line of an objection holds under beyond the scope: what keeps it from refuting, and the evidence it rests on.
fn beyond(line: &Condition, scope: &Condition) -> (Vec<String>, Vec<String>) {
    let more = |of: &BTreeSet<String>, than: &BTreeSet<String>| -> Vec<String> {
        of.difference(than).cloned().collect()
    };
    let mut outside = more(&line.assumes, &scope.assumes);
    outside.extend(more(&line.unverified, &scope.unverified));
    outside.extend(more(&line.bridges, &scope.bridges));
    (outside, more(&line.evidential, &scope.evidential))
}

/// A claim's own reading with the objections against it counted.
pub(super) fn counted(own: Read, objections: &[ObjectionReading]) -> Read {
    let holding: Vec<&ObjectionReading> = objections
        .iter()
        .filter(|o| o.counts_as_holding())
        .collect();
    if !holding.is_empty() {
        // Refuted by rulings alone, it says so in their words, with the conditions they hold under.
        let ruled: Vec<&str> = holding
            .iter()
            .filter_map(|o| o.ruling.as_ref().map(|r| r.why.as_str()))
            .collect();
        if ruled.len() == holding.len() {
            return Read::plain(Truth::Fails, ruled.join("; and "));
        }
        let refuting: Vec<String> = holding
            .iter()
            .map(|o| match &o.conceded_by {
                Some(reply) => format!("{} (conceded by {reply})", o.id),
                None => o.id.clone(),
            })
            .collect();
        return Read::plain(
            Truth::Fails,
            format!("refuted by {}, which holds", refuting.join(", ")),
        );
    }
    let standing: Vec<&ObjectionReading> = objections
        .iter()
        .filter(|o| o.standing == "stands")
        .collect();
    if standing.is_empty() || own.truth == Truth::Fails {
        return own;
    }
    let conditional: Vec<String> = standing
        .iter()
        .filter(|o| !o.holds_only_under.is_empty())
        .map(|o| {
            format!(
                "{} holds only under {}, outside which it contests and never refutes",
                o.id,
                o.holds_only_under.join(", ")
            )
        })
        .collect();
    let conditional = if conditional.is_empty() {
        String::new()
    } else {
        format!(" ({})", conditional.join("; "))
    };
    let ids: Vec<&str> = standing.iter().map(|o| o.id.as_str()).collect();
    let why = format!(
        "contested: {} stand(s) against it, neither established nor answered{conditional}; on its own, {}",
        ids.join(", "),
        own.why
    );
    // Contested only when its own support holds, or is itself held up only by a dispute: a claim nothing supports
    // stays unsupported whatever objects to it.
    let contested_by = if own.truth == Truth::Holds || !own.contested_by.is_empty() {
        let ids = ids.iter().map(|id| id.to_string());
        ids.chain(own.contested_by).collect()
    } else {
        BTreeSet::new()
    };
    Read {
        truth: Truth::Unknown,
        why,
        contested_by,
        ..own
    }
}
