//! What a failed run takes back, and which functions are shown by a check that can be run again, as `loop_status` and
//! `graph_report` say it (interface 10, section 11, "What a failed run takes back").
//!
//! `checks` reads both (`checks::reports::what_checks_show`), and the words are here, once. What is no longer shown keeps the design
//! from reading clean: it says of itself that something works and the last run said it does not. What is only claimed breaks nothing
//! and is counted, with a few named. reflow2 0.105.0 has none of this, and where neither is there the reply is reflow2's.

use checks::{ChecksError, Until};
use graph::Reader;
use serde_json::{Value, json};
use views::Kept;

use crate::below::Below;

/// The field of what is no longer shown.
pub(crate) const FAILED: &str = "no_longer_shown";

/// The field of what is shown and what is only claimed.
pub(crate) const CLAIMED: &str = "shown_or_claimed";

/// How many checks, how many of what each took back and how many claims are listed; the counts are whole.
const SHOWN: usize = 5;

/// What to do with what is no longer shown.
const MEND: &str = "Each check here failed when it last ran, and nothing else shows that what it names works. No status was changed. \
                    Tell the person which, and since when. Find out why before anything is changed (`get_skill` with \
                    `root-cause`), mend it, run the check again and send what came of it with `reconcile_verification`: a run that \
                    passes gives the claim back, and marking the check `passing` by hand does not.";

/// What to do with what is only claimed.
const SAY: &str = "`claimed` functions are covered by a check that says it passes and that nobody can run again from what the design \
                   holds. Name the file that is the check with `create_edge`, `IMPLEMENTS` from the file to the check, or send \
                   what a run of it came to with `reconcile_verification`. Where it was looked at by hand, leave it: this is a count \
                   and no defect.";

/// What a field says when its reading was stopped.
const NOT_COMPUTED: &str = "What the checks show was not read: the call was stopped. Ask again.";

/// Both fields, each with its name and nothing where there is nothing to say.
pub(crate) fn on_a_report<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    until: Until,
) -> Result<[(&'static str, Option<Value>); 2], ChecksError> {
    Ok([
        (
            FAILED,
            or_stopped(no_longer_shown::<B>(view, views, until))?,
        ),
        (
            CLAIMED,
            or_stopped(shown_or_claimed::<B>(view, views, until))?,
        ),
    ])
}

/// What a failed run took back, as a section of the report a person reads; empty where nothing is.
pub(crate) fn in_a_document<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
) -> Result<String, ChecksError> {
    let found = B::no_longer_shown(view, views, Until::none())?;
    if found.is_empty() {
        return Ok(String::new());
    }
    let mut words = String::from("\n## No longer shown to work\n\n");
    for one in found.iter().take(SHOWN) {
        let named: Vec<&str> = one
            .no_longer_shown
            .iter()
            .take(SHOWN)
            .map(|r| r.name.as_str())
            .collect();
        words.push_str(&format!(
            "- **{}** failed when it last ran{}. Nothing else shows: {}{}.\n",
            one.name,
            one.failed_on
                .as_ref()
                .map_or(String::new(), |day| format!(", on {day}")),
            named.join("; "),
            more(one.no_longer_shown.len()),
        ));
    }
    if found.len() > SHOWN {
        words.push_str(&format!("- and {} more checks\n", found.len() - SHOWN));
    }
    Ok(words)
}

fn more(of: usize) -> String {
    match of.checked_sub(SHOWN) {
        None | Some(0) => String::new(),
        Some(left) => format!("; and {left} more"),
    }
}

fn or_stopped(read: Result<Option<Value>, ChecksError>) -> Result<Option<Value>, ChecksError> {
    match read {
        Err(ChecksError::Stopped) => Ok(Some(json!({ "not_computed": NOT_COMPUTED }))),
        other => other,
    }
}

fn no_longer_shown<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    let found = B::no_longer_shown(view, views, until)?;
    if found.is_empty() {
        return Ok(None);
    }
    let first: Vec<Value> = found
        .iter()
        .take(SHOWN)
        .map(|one| {
            let mut row = json!({
                "check": one.check,
                "name": one.name,
                "takes_back": one.no_longer_shown.len(),
                "first": one.no_longer_shown.iter().take(SHOWN).collect::<Vec<_>>(),
            });
            if let Some(day) = &one.failed_on {
                row["failed_on"] = json!(day);
            }
            row
        })
        .collect();
    Ok(Some(
        json!({ "checks": found.len(), "first": first, "how": MEND }),
    ))
}

fn shown_or_claimed<B: Below>(
    view: &dyn Reader,
    views: &dyn Kept,
    until: Until,
) -> Result<Option<Value>, ChecksError> {
    let found = B::shown_or_claimed(view, views, until)?;
    Ok((!found.claimed.is_empty()).then(|| {
        json!({
            "functions_checked": found.checked,
            "shown": found.shown,
            "claimed": found.claimed.len(),
            "first_claimed": found.claimed.iter().take(SHOWN).collect::<Vec<_>>(),
            "how": SAY,
        })
    }))
}
