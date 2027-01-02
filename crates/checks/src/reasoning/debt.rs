//! What the reasoning of a whole design still owes, as a value: the counts, the first ids of each, whether any of it is
//! owed, and the lines `loop_status` says for it. How each is worked out is in [`super::owed`].
//!
//! It is what waits on somebody, and it is no fault: confirming a step is its owner's word. Three kinds are told apart:
//! what nobody has confirmed or cited, where the reasoning is not as it says it is, and what has lost its reason. What is
//! held on its owner's word, what is held on purpose and the rulings in force are listed beside them and are not owed.
//!
//! Drawn from reflow2 0.105.0's `reasoning.rs` (`ReasoningDebt`, `REASONING_DEBT_LIST_CAP`, `REASONING_DEBT_NOTE`) and the
//! lines `report.rs` (`loop_status`) puts in `next` for it, with its fields, their order, when each is left out, and its
//! words but where [`super::words`] says otherwise. The bridges, listed beside them too, are flo2-core's own.

use std::collections::BTreeSet;

use super::reading::RulingReading;

/// How many ids each list names; the counts are whole.
pub(crate) const LIST_CAP: usize = 20;

/// What the debt means, carried with it.
const NOTE: &str = "What the reasoning still owes. An UNCONFIRMED step is one no person or checker has confirmed \
     (`confirmed_how`); an UNCITED premise is one the reasoning rests on that cites no source and is not marked taken as \
     given; a claim SHOWN BUT NOT PROVEN holds through steps not all of which are confirmed. And where the reasoning is \
     NOT AS STATED: an ASSUMPTION NO STEP DISCHARGES (what rests on it holds only under it), a GENERALIZATION over a \
     variable something beneath it fixes (the step does not hold), and a STATED INDEPENDENCE the lines do not bear out \
     (they share a step no named lemma accounts for), a CASE SPLIT whose cases nothing declares exhaustive (the step does \
     not hold), and an INCONSISTENCY (a falsum derived under no open assumption: the foundations contradict each other). \
     An UNVERIFIED CITATION is a result cited from elsewhere that no pinned source documents: what rests on it reads \
     conditional until its source is checked. And what has LOST ITS REASON NOW: a REQUIREMENT whose reason to exist reads \
     lost or stands on its Decision's acceptance alone, an ACCEPTED DECISION no line of whose chain holds, and a STALE \
     CHECK whose conditions no longer hold. Confirming a step is the owner's word, never an agent's. \
     reasoning_report reads each one in full.";

/// What a bridge is and is not owed, carried with the count of them.
const BRIDGES_MEAN: &str = "A BRIDGE says that a formal statement models a claim of another field. It is listed apart and is \
     no uncited premise: what rests on it reads conditional on it, whatever source it cites, and whether it models what \
     it is taken to is for its owner to judge.";

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// What the reasoning of a design still owes. Each list holds the first [`LIST_CAP`] in order of id.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct ReasoningDebt {
    /// How many steps the design holds.
    pub steps: usize,
    pub unconfirmed_steps: usize,
    /// Premises no step concludes that cite no source and are not taken as given.
    pub uncited_premises: usize,
    /// Claims that hold, with a step beneath them on every line that nobody has confirmed.
    pub shown_not_proven: usize,
    /// Premises taken as given, a cited result and a piece of evidence among them.
    pub stated_foundations: usize,
    /// Premises no step concludes that say a formal statement models a claim of another field. They are not owed.
    #[serde(skip_serializing_if = "is_zero")]
    pub bridges: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bridge_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bridges_mean: Option<&'static str>,
    /// Premises read as their owner's intent, which the owner accepted.
    #[serde(skip_serializing_if = "is_zero")]
    pub held_on_the_owners_word: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub held_on_the_owners_word_ids: Vec<String>,
    /// Premises read as their owner's intent, which nobody has accepted.
    #[serde(skip_serializing_if = "is_zero")]
    pub awaiting_the_owners_word: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub awaiting_the_owners_word_ids: Vec<String>,
    pub unconfirmed_step_ids: Vec<String>,
    pub uncited_premise_ids: Vec<String>,
    pub shown_not_proven_ids: Vec<String>,
    pub undischarged_assumptions: usize,
    pub undischarged_assumption_ids: Vec<String>,
    /// Assumptions held as a principle or a model, which nothing is meant to discharge.
    #[serde(skip_serializing_if = "is_zero")]
    pub assumptions_held_on_purpose: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assumptions_held_on_purpose_ids: Vec<String>,
    pub generalizations_not_holding: usize,
    pub generalization_not_holding_ids: Vec<String>,
    pub independence_not_borne_out: usize,
    pub independence_not_borne_out_ids: Vec<String>,
    /// Results and evidence cited from elsewhere that no pinned source documents.
    pub unverified_citations: usize,
    pub unverified_citation_ids: Vec<String>,
    pub cases_not_declared_exhaustive: usize,
    pub cases_not_declared_exhaustive_ids: Vec<String>,
    /// Contradictions derived under no open assumption.
    pub inconsistencies: usize,
    pub inconsistency_ids: Vec<String>,
    /// Requirements whose reason to exist is lost or stands on acceptance alone, and claims that rest on what the design
    /// it was copied from withdrew.
    pub reasons_lost: usize,
    pub reason_lost_ids: Vec<String>,
    /// What those claims rest on.
    pub premises_withdrawn: usize,
    pub premises_withdrawn_ids: Vec<String>,
    /// Accepted decisions that steps conclude and no line of the steps holds.
    pub decisions_without_a_holding_chain: usize,
    pub decision_without_a_holding_chain_ids: Vec<String>,
    /// Checks that were run against something that no longer holds.
    pub stale_checks: usize,
    pub stale_check_ids: Vec<String>,
    /// The owner's rulings in force: settled, and named so that a reader knows on whose word.
    #[serde(skip_serializing_if = "is_zero")]
    pub rulings: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rulings_in_force: Vec<RulingReading>,
    pub list_cap: usize,
    pub note: &'static str,
}

/// How many there are, and the first of them.
pub(super) fn capped<T>(mut all: Vec<T>) -> (usize, Vec<T>) {
    let n = all.len();
    all.truncate(LIST_CAP);
    (n, all)
}

/// Every list the debt is made of, whole and in order of id.
#[derive(Debug, Default)]
pub(super) struct Lists {
    pub(super) steps: usize,
    pub(super) stated_foundations: usize,
    pub(super) unconfirmed: Vec<String>,
    pub(super) uncited: Vec<String>,
    pub(super) bridges: BTreeSet<String>,
    pub(super) shown: Vec<String>,
    pub(super) held_on_word: Vec<String>,
    pub(super) awaiting_word: Vec<String>,
    pub(super) undischarged: Vec<String>,
    pub(super) held_on_purpose: Vec<String>,
    pub(super) generalizations: Vec<String>,
    pub(super) independence: Vec<String>,
    pub(super) unverified: Vec<String>,
    pub(super) cases: Vec<String>,
    pub(super) inconsistent: Vec<String>,
    pub(super) reasons_lost: Vec<String>,
    pub(super) premises_withdrawn: Vec<String>,
    pub(super) chainless: Vec<String>,
    pub(super) stale: Vec<String>,
    pub(super) rulings: Vec<RulingReading>,
}

impl From<Lists> for ReasoningDebt {
    fn from(lists: Lists) -> Self {
        let (unconfirmed_steps, unconfirmed_step_ids) = capped(lists.unconfirmed);
        let (uncited_premises, uncited_premise_ids) = capped(lists.uncited);
        let (shown_not_proven, shown_not_proven_ids) = capped(lists.shown);
        let (bridges, bridge_ids) = capped(lists.bridges.into_iter().collect());
        let (held_on_the_owners_word, held_on_the_owners_word_ids) = capped(lists.held_on_word);
        let (awaiting_the_owners_word, awaiting_the_owners_word_ids) = capped(lists.awaiting_word);
        let (undischarged_assumptions, undischarged_assumption_ids) = capped(lists.undischarged);
        let (assumptions_held_on_purpose, assumptions_held_on_purpose_ids) =
            capped(lists.held_on_purpose);
        let (generalizations_not_holding, generalization_not_holding_ids) =
            capped(lists.generalizations);
        let (independence_not_borne_out, independence_not_borne_out_ids) =
            capped(lists.independence);
        let (unverified_citations, unverified_citation_ids) = capped(lists.unverified);
        let (cases_not_declared_exhaustive, cases_not_declared_exhaustive_ids) =
            capped(lists.cases);
        let (inconsistencies, inconsistency_ids) = capped(lists.inconsistent);
        let (reasons_lost, reason_lost_ids) = capped(lists.reasons_lost);
        let (premises_withdrawn, premises_withdrawn_ids) = capped(lists.premises_withdrawn);
        let (decisions_without_a_holding_chain, decision_without_a_holding_chain_ids) =
            capped(lists.chainless);
        let (stale_checks, stale_check_ids) = capped(lists.stale);
        let (rulings, rulings_in_force) = capped(lists.rulings);
        Self {
            steps: lists.steps,
            unconfirmed_steps,
            uncited_premises,
            shown_not_proven,
            stated_foundations: lists.stated_foundations,
            bridges,
            bridge_ids,
            bridges_mean: (bridges > 0).then_some(BRIDGES_MEAN),
            held_on_the_owners_word,
            held_on_the_owners_word_ids,
            awaiting_the_owners_word,
            awaiting_the_owners_word_ids,
            unconfirmed_step_ids,
            uncited_premise_ids,
            shown_not_proven_ids,
            undischarged_assumptions,
            undischarged_assumption_ids,
            assumptions_held_on_purpose,
            assumptions_held_on_purpose_ids,
            generalizations_not_holding,
            generalization_not_holding_ids,
            independence_not_borne_out,
            independence_not_borne_out_ids,
            unverified_citations,
            unverified_citation_ids,
            cases_not_declared_exhaustive,
            cases_not_declared_exhaustive_ids,
            inconsistencies,
            inconsistency_ids,
            reasons_lost,
            reason_lost_ids,
            premises_withdrawn,
            premises_withdrawn_ids,
            decisions_without_a_holding_chain,
            decision_without_a_holding_chain_ids,
            stale_checks,
            stale_check_ids,
            rulings,
            rulings_in_force,
            list_cap: LIST_CAP,
            note: NOTE,
        }
    }
}

impl ReasoningDebt {
    /// Whether anything is owed.
    pub(crate) fn is_owed(&self) -> bool {
        self.confirmation_owed() || self.not_as_stated() || self.reasons_lost_now()
    }

    /// Whether confirming or citing is.
    pub(crate) fn confirmation_owed(&self) -> bool {
        self.unconfirmed_steps
            + self.uncited_premises
            + self.shown_not_proven
            + self.unverified_citations
            > 0
    }

    /// Whether the reasoning is somewhere not as it says it is.
    pub(crate) fn not_as_stated(&self) -> bool {
        self.undischarged_assumptions
            + self.generalizations_not_holding
            + self.independence_not_borne_out
            + self.cases_not_declared_exhaustive
            + self.inconsistencies
            > 0
    }

    /// Whether something has lost its reason.
    pub(crate) fn reasons_lost_now(&self) -> bool {
        self.reasons_lost + self.decisions_without_a_holding_chain + self.stale_checks > 0
    }

    /// The lines `loop_status` says for it among what to do next, when it is asked of a whole design. What awaits its
    /// owner's word is said only beside something owed, as in reflow2.
    pub(crate) fn next(&self) -> Vec<String> {
        let mut next = Vec::new();
        if !self.is_owed() {
            return next;
        }
        if self.confirmation_owed() {
            next.push(format!(
                "THE REASONING OWES: {} unconfirmed step(s) of {}, {} uncited premise(s), {} claim(s) shown but not \
                 proven, {} unverified citation(s). Not counted against `clean` — confirming a step is the owner's \
                 word — but say it when reporting status; reasoning_report reads each one.",
                self.unconfirmed_steps,
                self.steps,
                self.uncited_premises,
                self.shown_not_proven,
                self.unverified_citations
            ));
        }
        if self.not_as_stated() {
            next.push(format!(
                "THE REASONING IS NOT AS STATED: {} assumption(s) never discharged, {} generalization(s) that do not \
                 hold (a variable something beneath fixes, or an assumption still open names), {} stated \
                 independence(s) the lines do not bear out, {} case split(s) nothing declares exhaustive, {} \
                 inconsistenc(ies). Each is a `reasoning_not_as_stated` gap; reasoning_report reads them.",
                self.undischarged_assumptions,
                self.generalizations_not_holding,
                self.independence_not_borne_out,
                self.cases_not_declared_exhaustive,
                self.inconsistencies
            ));
        }
        if self.reasons_lost_now() {
            next.push(format!(
                "WHAT HAS LOST ITS REASON NOW: {} requirement(s) whose reason to exist is lost or stands on its \
                 Decision's acceptance alone ({}), {} accepted decision(s) no line of whose chain holds ({}), {} stale \
                 check(s) whose conditions no longer hold ({}). reasoning_report reads each one.",
                self.reasons_lost,
                self.reason_lost_ids.join(", "),
                self.decisions_without_a_holding_chain,
                self.decision_without_a_holding_chain_ids.join(", "),
                self.stale_checks,
                self.stale_check_ids.join(", ")
            ));
        }
        if self.awaiting_the_owners_word > 0 {
            next.push(format!(
                "WHAT AWAITS THE OWNER'S WORD: {} requirement(s), capabilit(ies) or interface(s) a \
                 design choice rests on as its owner's intent, which nobody has accepted ({}). What \
                 rests on them does not hold until the owner accepts them; reasoning_report reads each choice.",
                self.awaiting_the_owners_word,
                self.awaiting_the_owners_word_ids.join(", ")
            ));
        }
        next
    }
}
