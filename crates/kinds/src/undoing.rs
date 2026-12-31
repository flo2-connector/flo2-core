//! What a person said, before a decision that much rests on was settled, of undoing it (detailed design 6, "What undoing a
//! decision would cost"): what it would cost, whether that cost is capped, and how far the decision goes if it is right; or
//! that they would rather not say. It is kept with the decision.
//!
//! When it is asked for is `tools`' to say, from what `checks` counts. flo2-core's own, carried from a need of reflow2's
//! design that it never built.

use graph::{Properties, Value};
use serde::{Deserialize, Serialize};

/// The property of a decision that holds the answer, a JSON text. The schema, whose files are reflow2's, does not declare it;
/// both programs name an undeclared property and keep it (interface 11, section 3), as [`crate::root_cause::ROOT_CAUSE`].
pub const IF_UNDONE: &str = "if_undone";

/// The answer, in the person's words.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IfUndone {
    /// If the decision is wrong, what undoing it costs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undoing_costs: Option<String>,
    /// Whether that cost has a ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capped: Option<bool>,
    /// If it is right, how far it goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_right: Option<String>,
    /// They were asked, and would rather not say.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rather_not_say: bool,
}

impl IfUndone {
    /// What is wrong with the answer, if anything.
    fn wrong(&self) -> Option<&'static str> {
        let said = |words: &Option<String>| words.as_deref().is_some_and(|w| !w.trim().is_empty());
        let says_something = said(&self.undoing_costs) || said(&self.if_right);
        if self.rather_not_say {
            let and_says = says_something || self.capped.is_some();
            return and_says.then_some(
                "`if_undone` says that the person would rather not say, and says something: one of the two is not so. \
                 Nothing was written",
            );
        }
        (!says_something).then_some(
            "`if_undone` holds no answer: send what the person said of `undoing_costs`, `capped` and `if_right`, or \
             `rather_not_say`: true when they would rather not. Nothing was written",
        )
    }

    /// The answer as the decision keeps it.
    pub fn kept(&self) -> Result<Value, String> {
        match self.wrong() {
            Some(words) => Err(words.into()),
            None => serde_json::to_string(self)
                .map(Value::String)
                .map_err(|e| e.to_string()),
        }
    }

    /// The answer a decision holds: `None` for one that holds none, or one that says nothing or cannot be read.
    pub fn of(properties: &Properties) -> Option<Self> {
        let kept: Self = serde_json::from_str(properties.get(IF_UNDONE)?.as_str()?).ok()?;
        kept.wrong().is_none().then_some(kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(answer: &str) -> IfUndone {
        serde_json::from_str(answer).unwrap()
    }

    #[test]
    fn an_answer_is_kept_and_read_again() {
        for answer in [
            r#"{"undoing_costs":"A month of rework","capped":true,"if_right":"Every later house"}"#,
            r#"{"undoing_costs":"The deck again"}"#,
            r#"{"rather_not_say":true}"#,
        ] {
            let kept = read(answer).kept().unwrap();
            assert_eq!(kept, Value::String(answer.into()));
            let on = Properties::from_iter([(IF_UNDONE.to_string(), kept)]);
            assert_eq!(IfUndone::of(&on), Some(read(answer)));
        }
    }

    #[test]
    fn what_says_nothing_or_two_things_is_no_answer() {
        for answer in [
            "{}",
            r#"{"capped":true}"#,
            r#"{"undoing_costs":"  "}"#,
            r#"{"rather_not_say":true,"if_right":"Far"}"#,
        ] {
            assert!(read(answer).kept().is_err(), "{answer}");
            let on = Properties::from_iter([(IF_UNDONE.to_string(), Value::String(answer.into()))]);
            assert_eq!(IfUndone::of(&on), None, "{answer}");
        }
        assert_eq!(IfUndone::of(&Properties::new()), None);
    }
}
