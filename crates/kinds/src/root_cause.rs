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

/// The words that make a clause one that says a cause is not known, or that asks for it.
const NOT_KNOWN: [&str; 16] = [
    "not",
    "no",
    "never",
    "nobody",
    "none",
    "nothing",
    "unproven",
    "unknown",
    "unaddressed",
    "without",
    "whether",
    "before",
    "until",
    "if",
    "cannot",
    "unclear",
];

/// How many words after a heading ("root cause: ...") are read for one of [`NOT_KNOWN`].
const AFTER_A_HEADING: usize = 5;

/// The clause in which a finding that is no defect says what the cause of something is, when it does and its `root_cause`
/// does not say whether the cause was looked for. A question for whoever writes it and never a refusal: the words are
/// matched, and a finding may only mention a cause. `before` is what the record held, `after` what it holds: a clause that
/// stood there already is not asked about again.
pub fn cause_said(
    record_type: &str,
    before: Option<&Properties>,
    after: &Properties,
) -> Option<String> {
    let text = |p: &Properties, field: &str| {
        let text = p.get(field).and_then(Value::as_str);
        text.unwrap_or_default().to_string()
    };
    if record_type != names::record::TEMPORAL_FACT
        || after.contains_key(ROOT_CAUSE)
        || text(after, "fact_type") == DEFECT
    {
        return None;
    }
    ["name", "statement"].into_iter().find_map(|field| {
        let stood = before.map(|p| text(p, field)).unwrap_or_default();
        let stood: Vec<&str> = clauses(&stood);
        let now = text(after, field);
        let now = clauses(&now);
        (0..now.len())
            .find(|i| !stood.contains(&now[*i]) && says_the_cause(&now, *i))
            .map(|i| {
                let next = now.get(i + 1).filter(|_| now[i].ends_with(':'));
                next.map_or(now[i].to_string(), |next| format!("{} {next}", now[i]))
            })
    })
}

/// A text cut after each `.`, `!`, `?`, `;` or `:` that a space or a mark of emphasis follows, and at each line's end; those marks off.
fn clauses(text: &str) -> Vec<&str> {
    let (mut out, mut from) = (Vec::new(), 0);
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let ends = c == '\n'
            || matches!(c, '.' | '!' | '?' | ';' | ':')
                && chars
                    .peek()
                    .is_none_or(|(_, next)| next.is_whitespace() || *next == '*');
        if ends {
            out.push(&text[from..at + c.len_utf8()]);
            from = at + c.len_utf8();
        }
    }
    out.push(&text[from..]);
    out.into_iter()
        .map(|clause| clause.trim_matches(|c: char| c.is_whitespace() || c == '*'))
        .filter(|clause| !clause.is_empty())
        .collect()
}

/// The words of a clause, in lower case.
fn words(clause: &str) -> Vec<String> {
    clause
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Whether the clause at `at` says what a cause is: "the cause is", "root cause was", "caused by", or a heading "root cause:",
/// with words in brackets before the colon or none; and nothing in it says that the cause is not known.
fn says_the_cause(clauses: &[&str], at: usize) -> bool {
    let clause = clauses[at];
    let mut said = words(clause);
    let holds = |phrase: &[&str]| said.windows(phrase.len()).any(|run| run == phrase);
    let heading = clause.strip_suffix(':').is_some_and(|clause| {
        let label = match clause.strip_suffix(')') {
            Some(open) => open.rsplit_once('(').map_or(open, |(label, _)| label),
            None => clause,
        };
        words(label).ends_with(&["root".to_string(), "cause".to_string()])
    });
    let says = heading
        || [
            ["the", "cause", "is"],
            ["the", "cause", "was"],
            ["root", "cause", "is"],
            ["root", "cause", "was"],
        ]
        .iter()
        .any(|phrase| holds(phrase))
        || holds(&["caused", "by"]);
    if !says {
        return false;
    }
    if clause.ends_with(':')
        && let Some(next) = clauses.get(at + 1)
    {
        said.extend(words(next).into_iter().take(AFTER_A_HEADING));
    }
    !said
        .iter()
        .any(|word| NOT_KNOWN.contains(&word.as_str()) || word.ends_with("n't"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(statement: &str) -> Properties {
        Properties::from_iter([("statement".to_string(), Value::String(statement.into()))])
    }

    fn said(statement: &str) -> Option<String> {
        cause_said(names::record::TEMPORAL_FACT, None, &finding(statement))
    }

    #[test]
    fn a_finding_that_says_what_the_cause_is_is_asked_in_its_own_words() {
        for (statement, asked) in [
            (
                "The deck sags. The cause is a missing brace.",
                "The cause is a missing brace.",
            ),
            (
                "ROOT CAUSE (walked, measured): the beam was cut short. It was replaced.",
                "ROOT CAUSE (walked, measured): the beam was cut short.",
            ),
            (
                "Cracks in the wall caused by frost; nothing else was seen",
                "Cracks in the wall caused by frost;",
            ),
            (
                "**Root cause:** the seal had dried",
                "Root cause: the seal had dried",
            ),
        ] {
            assert_eq!(said(statement).as_deref(), Some(asked), "{statement}");
        }
    }

    #[test]
    fn one_that_only_speaks_of_a_cause_is_not_asked() {
        for statement in [
            "The deck sags by 12 mm at midspan.",
            "The cause is not known.",
            "Nobody has said whether the cause was frost.",
            "Root cause: not established.",
            "It wasn't caused by the wind.",
            "The root-cause steps were walked.",
            "See fact:the-root-cause-of-the-sag.",
            "We chose oak because it is at hand.",
        ] {
            assert_eq!(said(statement), None, "{statement}");
        }
    }

    #[test]
    fn it_is_asked_once_and_not_of_a_defect_or_of_what_says_it() {
        let fact = names::record::TEMPORAL_FACT;
        let before = finding("The cause was frost.");
        let mut after = finding("The cause was frost. The wall was mended.");
        assert_eq!(cause_said(fact, Some(&before), &after), None);
        assert!(cause_said(fact, None, &after).is_some());
        assert_eq!(cause_said(names::record::DECISION, None, &after), None);
        after.insert("fact_type".into(), Value::String(DEFECT.into()));
        assert_eq!(cause_said(fact, None, &after), None);
        let mut answered = before.clone();
        answered.insert(
            ROOT_CAUSE.into(),
            Value::String("{\"looked_for\":false}".into()),
        );
        assert_eq!(cause_said(fact, None, &answered), None);
    }
}
