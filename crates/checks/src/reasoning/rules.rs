//! The three values a claim reads, the rule of a step over the values of its premises, and what a premise is read as.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`Truth`, `InferenceRule`, `combine`, `ReadsAs`, `HELD_AS`,
//! `INFERENCE_DEPTH`), with its answers and its words.

/// How far a chain of steps is followed before the answer is unknown (reflow2's `INFERENCE_DEPTH`). It is unknown past it
/// whatever was asked first, which is the third named difference of this unit.
pub(crate) const DEPTH: usize = 64;

/// The rules a step may state, as `Inference.rule` spells them.
const RULES: [&str; 4] = ["all", "any", "k_of_n", "immediate"];

/// How an assumed premise is held, when its step says so (PREMISE_OF `held_as`). A principle or a model is never
/// discharged by design: what rests on it reads conditional on it.
const HELD_AS: [&str; 3] = ["supposition", "principle", "model"];

/// A premise's truth, or a step's verdict: three values, never two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Truth {
    /// Worked out to hold.
    Holds,
    /// Worked out to fail.
    Fails,
    /// Nothing worked out here says either way.
    Unknown,
}

impl Truth {
    /// The value as a reply spells it.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Truth::Holds => "holds",
            Truth::Fails => "fails",
            Truth::Unknown => "unknown",
        }
    }
}

/// A step's rule, read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Rule {
    /// Every premise must hold.
    All,
    /// One premise that holds is enough.
    Any,
    /// At least `k` premises must hold.
    KOfN(i64),
    /// Not an inference: the conclusion is grasped immediately. Its premises, when it has any, are what it is grasped
    /// in and are read as `all`; with none it holds on the grasp alone.
    Immediate,
}

impl Rule {
    /// The rule a step states, with its `k`; else why it is none.
    pub(super) fn read(rule: &str, k: Option<i64>) -> Result<Self, String> {
        match rule {
            "all" => Ok(Rule::All),
            "any" => Ok(Rule::Any),
            "immediate" => Ok(Rule::Immediate),
            "k_of_n" => match k {
                Some(k) => Ok(Rule::KOfN(k)),
                None => Err("its rule is k_of_n and it states no k".to_string()),
            },
            other => Err(format!(
                "its rule `{other}` is not one of {}",
                RULES.join(", ")
            )),
        }
    }
}

/// The rule over the values of the premises, three-valued (Kleene's). An error says why the rule cannot be applied.
pub(super) fn combine(rule: Rule, values: &[Truth]) -> Result<Truth, String> {
    let count = |value: Truth| values.iter().filter(|v| **v == value).count() as i64;
    let n = values.len() as i64;
    let (holds, fails, unknown) = (
        count(Truth::Holds),
        count(Truth::Fails),
        count(Truth::Unknown),
    );
    if n == 0 {
        return match rule {
            Rule::Immediate => Ok(Truth::Holds),
            _ => Err("it has no premises, so nothing supports its conclusion".to_string()),
        };
    }
    Ok(match rule {
        Rule::All | Rule::Immediate if fails > 0 => Truth::Fails,
        Rule::All | Rule::Immediate if unknown > 0 => Truth::Unknown,
        Rule::All | Rule::Immediate => Truth::Holds,
        Rule::Any if holds > 0 => Truth::Holds,
        Rule::Any if unknown > 0 => Truth::Unknown,
        Rule::Any => Truth::Fails,
        Rule::KOfN(k) if k < 1 || k > n => {
            return Err(format!(
                "its k is {k} and it has {n} premise(s): k_of_n needs 1 ≤ k ≤ {n}"
            ));
        }
        Rule::KOfN(k) if holds >= k => Truth::Holds,
        Rule::KOfN(k) if holds + unknown < k => Truth::Fails,
        Rule::KOfN(_) => Truth::Unknown,
    })
}

/// What a step reads one of its premises as. A requirement that is a need, a capability and an interface each say two
/// things: that it is wanted, which is true once its owner accepts it, and that it is there, which is true once it is
/// delivered. A choice rests on the first, an assurance on the second. Every other premise reads as itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ReadsAs {
    /// By its owner's acceptance.
    Intent,
    /// By whether it is delivered; `marked` when the premise's link says so.
    Delivery { marked: bool },
}

impl ReadsAs {
    /// What the link of a premise says it is read as: intent when it says nothing and the step concludes a decision.
    pub(super) fn of(mark: Option<&str>, concludes_a_decision: bool) -> Self {
        match mark {
            Some("intent") => ReadsAs::Intent,
            Some("delivery") => ReadsAs::Delivery { marked: true },
            _ if concludes_a_decision => ReadsAs::Intent,
            _ => ReadsAs::Delivery { marked: false },
        }
    }

    /// What a reading of the premise shows: nothing for a premise read as every one was before the marker.
    pub(super) fn served(self) -> Option<&'static str> {
        match self {
            ReadsAs::Intent => Some("intent"),
            ReadsAs::Delivery { marked: true } => Some("delivery"),
            ReadsAs::Delivery { marked: false } => None,
        }
    }
}

/// The way of holding an assumed premise that a link's `held_as` names, when it names one.
pub(super) fn held_as(said: Option<&str>) -> Option<&'static str> {
    HELD_AS.into_iter().find(|h| Some(*h) == said)
}

#[cfg(test)]
mod tests {
    use super::Truth::{Fails, Holds, Unknown};
    use super::*;

    #[test]
    fn each_rule_gives_its_three_values() {
        for (rule, values, reads) in [
            (Rule::All, vec![Holds, Holds], Holds),
            (Rule::All, vec![Holds, Unknown], Unknown),
            (Rule::All, vec![Unknown, Fails], Fails),
            (Rule::Any, vec![Fails, Holds], Holds),
            (Rule::Any, vec![Fails, Unknown], Unknown),
            (Rule::Any, vec![Fails, Fails], Fails),
            (Rule::KOfN(2), vec![Holds, Holds, Fails], Holds),
            (Rule::KOfN(2), vec![Holds, Unknown, Fails], Unknown),
            (Rule::KOfN(2), vec![Holds, Fails, Fails], Fails),
            (Rule::Immediate, vec![], Holds),
            (Rule::Immediate, vec![Unknown], Unknown),
            (Rule::Immediate, vec![Fails], Fails),
        ] {
            assert_eq!(
                combine(rule, &values),
                Ok(reads),
                "{rule:?} over {values:?}"
            );
        }
    }

    #[test]
    fn a_rule_that_cannot_be_applied_says_why_and_gives_no_value() {
        assert!(combine(Rule::All, &[]).unwrap_err().contains("no premises"));
        for k in [0, 3] {
            let why = combine(Rule::KOfN(k), &[Holds, Holds]).unwrap_err();
            assert_eq!(
                why,
                format!("its k is {k} and it has 2 premise(s): k_of_n needs 1 ≤ k ≤ 2")
            );
        }
        assert_eq!(
            Rule::read("k_of_n", None).unwrap_err(),
            "its rule is k_of_n and it states no k"
        );
        assert_eq!(
            Rule::read("most", None).unwrap_err(),
            "its rule `most` is not one of all, any, k_of_n, immediate"
        );
    }

    #[test]
    fn an_unmarked_premise_reads_as_intent_only_for_a_decision() {
        assert_eq!(ReadsAs::of(None, true).served(), Some("intent"));
        assert_eq!(ReadsAs::of(None, false).served(), None);
        assert_eq!(ReadsAs::of(Some("intent"), false).served(), Some("intent"));
        assert_eq!(
            ReadsAs::of(Some("delivery"), true).served(),
            Some("delivery")
        );
        assert_eq!(held_as(Some("model")), Some("model"));
        assert_eq!(held_as(Some("hope")), None);
    }
}
