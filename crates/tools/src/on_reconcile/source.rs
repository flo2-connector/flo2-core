//! `reconcile_artifacts`' argument `source`: which version of its source the design describes, and what changed in it since
//! (interface 10, section 11, "`reconcile_artifacts`: the argument `source`"; detailed design 11). flo2-core's own, on the
//! owner's choice of 2026-12-27: the design keeps the version, the caller hands over the list of what changed, and
//! flo2-core opens no repository. It is worded for any source that moves on without the design.
//!
//! The version is kept by `kinds` (`common::described_source`), what the changed files stand behind is `reconcile`'s to say
//! (`compare_changed`), and the words are here, each once.

use std::marker::PhantomData;

use kinds::common::described_source::{DescribedSource, described_source_id};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Says, types};
use crate::answer::Answer;
use crate::answer::budget::{DEFAULT_REPLY_BUDGET_CHARS, bound_reply_sampling};
use crate::below::Below;
use crate::on_kinds::refused;
use crate::served::GivenOf;

/// The argument, and the member of the reply.
pub(super) const SOURCE: &str = "source";

/// The refusal of `source` beside another argument.
const ALONE: &str = "reconcile_artifacts: `source` asks which version of its source the design describes and what changed \
                     since; no other argument shapes it but `budget_chars`. Nothing was written.";

/// The refusal of a blank version.
const NO_VERSION: &str = "reconcile_artifacts: `source.version` is blank. Say the version the source is at now, as the \
                          source names it: a commit, an issue of a drawing set, the date of a document. Nothing was written.";

/// The refusal of a first version with no name.
const NO_NAME: &str = "reconcile_artifacts: this design does not say yet which source it describes. Pass `source.name`, \
                       what that source is called. Nothing was written.";

/// What to do, by what is known.
const NEVER_SAID: &str = "Nothing says which version of this source the design describes, so how far behind it is cannot be \
                          said. Once the design agrees with a version, make this call with that `version`, `name` and \
                          `describes` true.";
const SAY_WHAT_CHANGED: &str = "The design is behind this source. List what changed in it from the version the design describes \
                                to this one, and make this call again with that list in `changed`: each file added, altered \
                                or taken away, and of one that was renamed both names.";
const BRING_IT_UP: &str = "The design is behind this source. For each row of `stands_behind`, read the file and what its \
                           `records` say, and revise what no longer holds; read each file in `unknown`, and adopt from it \
                           what the design should know. Then make this call again with `changed` and `describes` true.";

/// What a design that agrees with the version now is told of files it is handed all the same.
const AT_THIS_VERSION: &str = "The design describes this version of the source.";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Asked {
    version: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    changed: Option<Vec<String>>,
    #[serde(default)]
    describes: bool,
}

/// `reconcile_artifacts` with `source`, whose value is `asked`.
pub(super) fn source<B: Below>(
    given: &GivenOf<'_, B>,
    asked: &Value,
    batch: &mut B::Batch,
) -> Answer {
    let of_its_own = |value: &Value| match value {
        Value::Null | Value::Bool(false) => false,
        Value::Array(items) => !items.is_empty(),
        _ => true,
    };
    let mut others = given.args.iter().filter(|(name, _)| *name != SOURCE);
    if others.any(|(_, value)| of_its_own(value)) {
        return Answer::BadArguments(ALONE.into());
    }
    let asked: Asked = match serde_json::from_value(asked.clone()) {
        Ok(asked) => asked,
        Err(e) => return Answer::BadArguments(format!("reconcile_artifacts: `source`: {e}")),
    };
    let now = asked.version.trim();
    if now.is_empty() {
        return Answer::BadArguments(NO_VERSION.into());
    }
    let held = match B::described_sources(&*batch) {
        Ok(held) => held,
        Err(e) => return Answer::Failure(e.to_string()),
    };
    let name = asked
        .name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty());
    let before = match (name, held.as_slice()) {
        (Some(name), _) => {
            let id = described_source_id(name);
            held.iter().find(|s| s.id == id)
        }
        (None, [one]) => Some(one),
        (None, []) => None,
        (None, several) => {
            let names: Vec<String> = several.iter().map(|s| format!("'{}'", s.name)).collect();
            return Answer::BadArguments(format!(
                "reconcile_artifacts: this design describes {} sources ({}). Say which with `source.name`. Nothing was \
                 written.",
                several.len(),
                names.join(", ")
            ));
        }
    };
    let was = before.map(|s| s.version.as_str());
    let moves = was.is_some_and(|was| was != now);
    if asked.describes {
        let Some(name) = before.map(|s| s.name.as_str()).or(name) else {
            return Answer::BadArguments(NO_NAME.into());
        };
        // A version left behind with nobody having said what changed is how a design comes to claim what it does not hold.
        if moves && asked.changed.is_none() {
            return Answer::BadArguments(format!(
                "reconcile_artifacts: the design describes {} of '{name}'. Say in `source.changed` what changed from there to \
                 {now} (an empty list where nothing did), so that what stands behind it is named before the design says it \
                 describes {now}. Nothing was written.",
                was.unwrap_or_default()
            ));
        }
        if before.is_none() || moves {
            let source = DescribedSource {
                id: before.map_or_else(|| described_source_id(name), |s| s.id.clone()),
                name: name.into(),
                version: now.into(),
            };
            if let Err(r) = B::describe_source(batch, &source) {
                return refused(r);
            }
        }
    }
    let is_behind = moves && !asked.describes;
    let mut said = json!({
        "name": before.map(|s| s.name.as_str()).or(name),
        "describes": if asked.describes { Some(now) } else { was },
        "now": now,
        "is_behind": if was.is_none() && !asked.describes { Value::Null } else { json!(is_behind) },
    });
    if asked.describes && moves {
        said["described_before"] = json!(was);
    }
    if let Some(changed) = &asked.changed {
        let compared = {
            let says = Says {
                views: given.views,
                view: B::before(batch),
                below: PhantomData::<B>,
            };
            match B::compare_changed(batch, &says, &types(), changed) {
                Ok(compared) => compared,
                Err(e) => return Answer::Failure(e.to_string()),
            }
        };
        said["stands_behind_count"] = json!(compared.stands_behind.len());
        said["stands_behind"] = json!(compared.stands_behind);
        said["unknown_count"] = json!(compared.unknown.len());
        said["unknown"] = json!(compared.unknown);
        said["propagation_seeds"] = json!(compared.propagation_seeds);
    }
    let next = match (was, asked.describes) {
        (None, false) => NEVER_SAID,
        _ if !is_behind => AT_THIS_VERSION,
        _ if asked.changed.is_none() => SAY_WHAT_CHANGED,
        _ => BRING_IT_UP,
    };
    said["next"] = json!(next);
    let budget = given.budget_chars.map_or(DEFAULT_REPLY_BUDGET_CHARS, |b| {
        usize::try_from(b).unwrap_or(usize::MAX)
    });
    Answer::data(bound_reply_sampling(json!({ SOURCE: said }), budget, CUT))
}

/// What a reply cut to size says.
const CUT: &str = "the counts are whole; pass fewer files in `source.changed`, or raise `budget_chars`, to read every row.";

#[cfg(test)]
mod tests {
    use super::*;

    /// The sentences are the ones interface 10 gives, word for word.
    #[test]
    fn the_interface_gives_every_sentence() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/interfaces/10-the-tools-as-a-client-sees-them.md"
        );
        let document = std::fs::read_to_string(path).expect("interface 10");
        for says in [NEVER_SAID, SAY_WHAT_CHANGED, BRING_IT_UP, AT_THIS_VERSION] {
            assert!(
                document.contains(&format!("```text\n{says}\n```")),
                "{says}"
            );
        }
    }
}
