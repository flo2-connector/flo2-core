//! Whether the cause of a defect was looked for (detailed design 6, "Whether the cause of a defect was looked for"): the
//! answer a finding of a defect carries, how it is read, and what is refused without it. One copy, asked by
//! `record_finding`, by the change event that says a cause was corrected, and by the general record writes in `tools`.
//!
//! flo2-core's own, on the owner's word of 2026-12-28: reflow2 0.105.0 asks for the steps in words and checks nothing.

use graph::{Properties, Value};
use schema::names;
use serde::{Deserialize, Serialize};

/// The property of a finding that holds the answer, a JSON text. The schema, whose files are reflow2's, does not declare
/// it; both programs name an undeclared property and keep it (interface 11, section 3).
pub const ROOT_CAUSE: &str = "root_cause";

/// The `fact_type` of a finding that records a defect.
pub const DEFECT: &str = "defect";

/// The fewest candidates a walk holds: one alone cannot be compared with anything (the `root-cause` skill, step 3).
pub const FEWEST_CANDIDATES: usize = 3;

/// How a candidate came out of its measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    Refuted,
    Kept,
    NotToldApart,
}

/// One candidate cause, the measurement that could have ruled it out, and what that gave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub candidate: String,
    pub would_refute: String,
    pub came_back: String,
    pub standing: Standing,
}

/// The answer: the cause was not looked for, or the steps were walked and left these candidates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootCause {
    pub looked_for: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<Candidate>,
}

const HOW: &str = "Read `get_skill` `root-cause` and walk its steps, then send `root_cause` {\"looked_for\": true, \
     \"candidates\": [{candidate, would_refute, came_back, standing}, ...]}, three at least; or, when nobody has looked \
     yet, {\"looked_for\": false}, and it is owed until somebody does. Nothing was written.";

impl RootCause {
    /// What is wrong with the answer, if anything.
    fn wrong(&self) -> Option<String> {
        if !self.looked_for {
            return (!self.candidates.is_empty()).then(|| {
                format!(
                    "`root_cause` says the cause was not looked for and lists candidates. {HOW}"
                )
            });
        }
        let n = self.candidates.len();
        if n < FEWEST_CANDIDATES {
            return Some(format!(
                "`root_cause` says the cause was looked for and names {n} candidate(s): a cause compared with fewer than \
                 two others wins by default. {HOW}"
            ));
        }
        for (i, c) in self.candidates.iter().enumerate() {
            for (field, text) in [
                ("candidate", &c.candidate),
                ("would_refute", &c.would_refute),
                ("came_back", &c.came_back),
            ] {
                if text.trim().is_empty() {
                    return Some(format!(
                        "`root_cause`: candidates[{i}] has an empty `{field}`. {HOW}"
                    ));
                }
            }
        }
        None
    }

    /// The answer as the finding keeps it.
    pub fn kept(&self) -> Result<Value, String> {
        match self.wrong() {
            Some(words) => Err(words),
            None => serde_json::to_string(self)
                .map(Value::String)
                .map_err(|e| e.to_string()),
        }
    }

    /// The answer a finding holds: `None` for one that holds none, or one that cannot be read.
    pub fn of(properties: &Properties) -> Option<Self> {
        serde_json::from_str(properties.get(ROOT_CAUSE)?.as_str()?).ok()
    }
}

/// The refusal of `caused_by` beside an answer that says nobody looked for the cause.
pub(crate) fn cause_named_and_not_looked_for() -> String {
    format!(
        "`caused_by` names a cause, and `root_cause` says that none was looked for: one of the two is not so. {HOW}"
    )
}

/// The refusal of a change said to have corrected a cause nobody looked for.
pub(crate) fn corrected_and_not_looked_for(finding: &str) -> String {
    format!(
        "`repair: corrected_cause` is said of {finding:?}, whose `root_cause` says that its cause was not looked for: what \
         nobody looked for cannot be said to be corrected. Read `get_skill` `root-cause`, walk its steps and record them \
         on the finding with `record_finding` first; or say `repair: contained_symptom`, with `stands_in_for`. Nothing \
         was written."
    )
}

/// Why a finding may not be written as it would stand: it becomes a defect with no answer, or its answer is no answer.
/// `before` is what it holds, `after` what it would. A defect that was one already, with no answer, may be revised: nobody
/// was asked when it was written.
pub fn refused(
    record_type: &str,
    before: Option<&Properties>,
    after: &Properties,
) -> Option<String> {
    if record_type != names::record::TEMPORAL_FACT {
        return None;
    }
    let kept = |p: &Properties| p.get(ROOT_CAUSE).cloned();
    let was = before.and_then(kept);
    let is = kept(after);
    if let Some(is) = &is
        && was.as_ref() != Some(is)
    {
        let read = is
            .as_str()
            .and_then(|text| serde_json::from_str::<RootCause>(text).ok());
        return match read {
            Some(answer) => answer.wrong(),
            None => Some(format!(
                "`root_cause` is not an answer this program reads. {HOW}"
            )),
        };
    }
    let is_defect = |p: &Properties| p.get("fact_type").and_then(Value::as_str) == Some(DEFECT);
    let stood = before.is_some_and(is_defect);
    (is.is_none() && is_defect(after) && (!stood || was.is_some())).then(|| {
        format!("A finding of a defect says whether its cause was looked for, and this one does not. {HOW}")
    })
}
